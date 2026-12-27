//! Name resolution dan scope untuk subset Fase 1 (F1-05).
//!
//! Aturan:
//! - Dua pass: kumpulkan semua nama fungsi tingkat atas dulu (rekursi dan
//!   panggilan maju legal), lalu jalan per fungsi dengan tumpukan scope.
//! - `print` adalah intrinsic prelude (FASE.md subset Fase 1).
//! - Binding duplikat dalam scope yang sama → UL0101; nama tidak ditemukan →
//!   UL0100; fungsi tingkat atas duplikat → UL0101 (badannya dilewati).
//! - Shadowing scope luar diizinkan; RHS binding diresolusi sebelum nama baru
//!   masuk scope, jadi `let x = x + 1` memakai `x` luar.
//! - UL0102 (pemakaian sebelum inisialisasi) tidak dapat terpicu di F1 karena
//!   grammar mewajibkan inisialisasi; konstanta tetap tersedia untuk fase lain.

use std::collections::HashMap;

use unilang_diagnostics::{Diagnostic, DiagnosticEngine, SourceMap, codes};
use unilang_syntax::ast::{Block, Expr, FnDecl, Ident, Item, Lit, ParamRef, Program, Stmt};

/// Simbol hasil resolusi sebuah ident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sym {
    /// Variabel lokal/parameter dengan id unik per fungsi.
    Local {
        /// Id lokal (0 = parameter pertama, dst per fungsi).
        id: u32,
        /// `true` bila binding adalah `var`.
        mutable: bool,
    },
    /// Fungsi tingkat atas (indeks di [`Resolved::fns`]).
    Fn {
        /// Indeks entri di [`Resolved::fns`].
        index: usize,
    },
    /// Intrinsic `print` prelude (Int32, Int64, Bool).
    IntrinsicPrint,
}

/// Simbol parameter.
#[derive(Clone, Debug)]
pub struct ParamSym {
    /// Nama parameter (kosong bila recovery).
    pub name: String,
    /// `true` untuk `&mut`, `false` untuk `&`.
    pub by_mut_ref: bool,
    /// `true` bila parameter adalah referensi (`&`/`&mut`, D-25).
    pub by_ref: bool,
}

/// Hasil resolusi satu fungsi.
#[derive(Clone, Debug, Default)]
pub struct FnResolved {
    /// Nama fungsi (kosong bila hasil recovery parse).
    pub name: String,
    /// Simbol parameter berurutan.
    pub params: Vec<ParamSym>,
    /// Peta offset-awal-span ident → simbol yang diresolusi.
    pub refs: HashMap<u32, Sym>,
}

/// Hasil resolusi program: satu entri per item `fn` yang unik (urut sama dengan
/// AST; fungsi duplikat tidak punya entri — sudah ditandai UL0101).
#[derive(Clone, Debug)]
pub struct Resolved {
    /// Fungsi terresolusi berurutan.
    pub fns: Vec<FnResolved>,
    /// Untuk setiap item AST `fn`: entri [`Resolved::fns`] yang sesuai
    /// (`None` bila tanpa nama / duplikat — sudah ditandai diagnostic).
    pub slots: Vec<Option<usize>>,
    /// Diagnostic resolusi.
    pub diags: DiagnosticEngine,
}

/// Resolusi nama untuk program; tidak pernah panic.
pub fn resolve(program: &Program, sm: SourceMap) -> Resolved {
    let mut r = Resolver {
        diags: DiagnosticEngine::new(sm),
        fn_table: HashMap::new(),
        fns: Vec::new(),
        slots: Vec::new(),
        next_local: 0,
    };
    // Pass 1: tabel fungsi tingkat atas; slot per item agar pass 2 selaras.
    for item in &program.items {
        let Item::Fn(f) = item;
        if f.name.name.is_empty() {
            r.slots.push(None);
            continue;
        }
        if r.fn_table.contains_key(&f.name.name) {
            r.diags.emit(
                Diagnostic::error(
                    codes::name::DUPLICATE,
                    f.name.span,
                    format!("fungsi `{}` sudah dideklarasikan sebelumnya", f.name.name),
                )
                .with_help("gunakan nama lain atau hapus deklarasi ganda"),
            );
            r.slots.push(None);
            continue;
        }
        let idx = r.fns.len();
        r.fn_table.insert(f.name.name.clone(), idx);
        r.fns.push(FnResolved {
            name: f.name.name.clone(),
            ..FnResolved::default()
        });
        r.slots.push(Some(idx));
    }
    // Pass 2: resolusi badan per fungsi unik.
    for (i, item) in program.items.iter().enumerate() {
        let Item::Fn(f) = item;
        if let Some(slot) = r.slots[i] {
            r.resolve_fn(f, slot);
        }
    }
    Resolved {
        fns: r.fns,
        slots: r.slots,
        diags: r.diags,
    }
}

struct Resolver {
    diags: DiagnosticEngine,
    fn_table: HashMap<String, usize>,
    fns: Vec<FnResolved>,
    slots: Vec<Option<usize>>,
    next_local: u32,
}

/// Scope: nama → (id lokal, mutable).
struct Scopes {
    stack: Vec<HashMap<String, (u32, bool)>>,
}

impl Scopes {
    fn new() -> Self {
        Self {
            stack: vec![HashMap::new()],
        }
    }

    fn push(&mut self) {
        self.stack.push(HashMap::new());
    }

    fn pop(&mut self) {
        self.stack.pop();
    }

    fn get(&self, name: &str) -> Option<(u32, bool)> {
        for scope in self.stack.iter().rev() {
            if let Some(id) = scope.get(name) {
                return Some(*id);
            }
        }
        None
    }

    fn insert(&mut self, name: &str, id: u32, mutable: bool) -> bool {
        let Some(top) = self.stack.last_mut() else {
            return false;
        };
        if top.contains_key(name) {
            return false;
        }
        top.insert(name.to_string(), (id, mutable));
        true
    }
}

struct Body {
    refs: HashMap<u32, Sym>,
    scopes: Scopes,
}

impl Resolver {
    fn resolve_fn(&mut self, f: &FnDecl, slot: usize) {
        let mut params = Vec::new();
        let mut scopes = Scopes::new();
        self.next_local = 0;
        for p in &f.params {
            if p.name.name.is_empty() {
                continue; // hasil recovery parse
            }
            let id = self.next_local;
            self.next_local += 1;
            params.push(ParamSym {
                name: p.name.name.clone(),
                by_mut_ref: p.by_ref == ParamRef::Mut,
                by_ref: p.by_ref != ParamRef::None,
            });
            if !scopes.insert(&p.name.name, id, false) {
                self.dup_binding_diag(&p.name);
            }
        }
        let mut body = Body {
            refs: HashMap::new(),
            scopes,
        };
        walk_block(&f.body, self, &mut body);
        let entry = &mut self.fns[slot];
        entry.params = params;
        entry.refs = body.refs;
    }

    fn dup_binding_diag(&mut self, name: &Ident) {
        self.diags.emit(
            Diagnostic::error(
                codes::name::DUPLICATE,
                name.span,
                format!("binding `{}` sudah ada di scope ini", name.name),
            )
            .with_help("hapus binding ganda atau ganti nama"),
        );
    }
}

fn walk_block(b: &Block, r: &mut Resolver, body: &mut Body) {
    body.scopes.push();
    for s in &b.stmts {
        walk_stmt(s, r, body);
    }
    if let Some(t) = &b.tail {
        walk_expr(t, r, body);
    }
    body.scopes.pop();
}

fn walk_stmt(s: &Stmt, r: &mut Resolver, body: &mut Body) {
    match s {
        Stmt::Binding {
            mutable,
            name,
            value,
            ..
        } => {
            // RHS dulu: `let x = x + 1` memakai `x` dari scope luar.
            walk_expr(value, r, body);
            let id = r.next_local;
            r.next_local += 1;
            if !body.scopes.insert(&name.name, id, *mutable) {
                r.dup_binding_diag(name);
            }
            body.refs.insert(
                name.span.start,
                Sym::Local {
                    id,
                    mutable: *mutable,
                },
            );
        }
        Stmt::Return { value, .. } => {
            if let Some(v) = value {
                walk_expr(v, r, body);
            }
        }
        Stmt::Jump { .. } => {}
        Stmt::While { cond, body: b, .. } => {
            walk_expr(cond, r, body);
            walk_block(b, r, body);
        }
        Stmt::Expr { expr, rhs, .. } => {
            walk_expr(expr, r, body);
            if let Some(rhs) = rhs {
                walk_expr(rhs, r, body);
            }
        }
    }
}

fn walk_expr(e: &Expr, r: &mut Resolver, body: &mut Body) {
    match e {
        Expr::Lit(
            Lit::Int { .. }
            | Lit::Float { .. }
            | Lit::Str { .. }
            | Lit::Bool { .. }
            | Lit::Unit { .. },
        ) => {}
        Expr::Ident(i) => match lookup(r, body, &i.name) {
            Some(s) => {
                body.refs.insert(i.span.start, s);
            }
            None => {
                r.diags.emit(
                    Diagnostic::error(
                        codes::name::NOT_FOUND,
                        i.span,
                        format!("nama `{}` tidak ditemukan", i.name),
                    )
                    .with_help("periksa ejaan atau deklarasikan binding sebelum pemakaian"),
                );
            }
        },
        Expr::Unary { expr, .. } => walk_expr(expr, r, body),
        Expr::Binary { lhs, rhs, .. } => {
            walk_expr(lhs, r, body);
            walk_expr(rhs, r, body);
        }
        Expr::Call { callee, args, .. } => {
            walk_callee(callee, r, body);
            for a in args {
                walk_expr(a, r, body);
            }
        }
        Expr::Method { recv, args, .. } => {
            walk_expr(recv, r, body);
            for a in args {
                walk_expr(a, r, body);
            }
        }
        Expr::Field { recv, .. } => walk_expr(recv, r, body),
        Expr::Index { base, index, .. } => {
            walk_expr(base, r, body);
            walk_expr(index, r, body);
        }
        Expr::If {
            cond, then, els, ..
        } => {
            walk_expr(cond, r, body);
            walk_block(then, r, body);
            if let Some(el) = els {
                walk_expr(el, r, body);
            }
        }
        Expr::Block { block, .. } => walk_block(block, r, body),
        Expr::StructLit { fields, .. } => {
            for (_, v) in fields {
                walk_expr(v, r, body);
            }
        }
        Expr::Unsupported { .. } => {}
    }
}

fn walk_callee(callee: &Expr, r: &mut Resolver, body: &mut Body) {
    if let Expr::Ident(i) = callee {
        match lookup(r, body, &i.name) {
            Some(s) => {
                body.refs.insert(i.span.start, s);
            }
            None => {
                r.diags.emit(
                    Diagnostic::error(
                        codes::name::NOT_FOUND,
                        i.span,
                        format!("fungsi `{}` tidak ditemukan", i.name),
                    )
                    .with_help("deklarasikan fungsi atau periksa ejaan"),
                );
            }
        }
    } else {
        walk_expr(callee, r, body);
    }
}

fn lookup(r: &Resolver, body: &Body, name: &str) -> Option<Sym> {
    if let Some((id, mutable)) = body.scopes.get(name) {
        return Some(Sym::Local { id, mutable });
    }
    if let Some(idx) = r.fn_table.get(name) {
        return Some(Sym::Fn { index: *idx });
    }
    if name == "print" {
        return Some(Sym::IntrinsicPrint);
    }
    None
}
