//! Type checker dasar untuk subset Fase 1 (F1-06).
//!
//! Aturan yang diberlakukan:
//! - **D-04**: tipe literal numerik diambil dari expected type; `Int32`/`Float64`
//!   hanya fallback tanpa konteks. Expected type merambat ke operand aritmetika,
//!   RHS assignment/compound, argumen panggilan, nilai `return`, dan operand
//!   pembanding (tipe operand lain). Rentang diperiksa terhadap tipe akhir,
//!   termasuk hasil unary minus pada literal (literal negatif). Literal integer
//!   dengan expected `Float64` diterima sebagai `Float64`. Tanpa konversi
//!   implisit antar variabel.
//! - **D-06**: assignment adalah statement; sisi kiri harus variabel `var`
//!   (UL0206 bila `let` atau bukan place).
//! - **D-25**: operator `&`/`&mut` di ekspresi → UL0301; parameter referensi
//!   berada di luar subset F1 → UL9001.
//! - **Mutability**: UL0206. **Return path**: badan fungsi bertipe balikan
//!   non-`Unit` wajib diakhiri statement `return` atau tail expression bertipe
//!   balikan (UL0205) — analisis jalur penuh menyusul di F3 (MIR).
//! - Entry point `main` wajib ada, tanpa parameter, tanpa tipe balikan.
//! - Fitur di luar subset (string, struct literal, method, field, index, `??`)
//!   → UL9001; `break`/`continue` di F1 belum punya konteks loop → UL9001.

use std::collections::HashMap;

use unilang_diagnostics::{Diagnostic, DiagnosticEngine, SourceMap, Span, codes};
use unilang_syntax::ast::{
    self, AssignOp, BinOp, Expr, Item, Lit, ParamRef, Program, Stmt, TypeRef, UnOp,
};

use crate::resolve::{Resolved, Sym};

/// Tipe subset Fase 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    /// `Int32` (dan alias `Int`).
    I32,
    /// `Int64`.
    I64,
    /// `Float64`.
    F64,
    /// `Bool`.
    Bool,
    /// `Unit`.
    Unit,
    /// Tipe hasil error (mencegah reruntuhan diagnostic).
    Error,
}

impl Ty {
    /// Nama tipe untuk pesan diagnostic.
    pub fn name(self) -> &'static str {
        match self {
            Ty::I32 => "Int32",
            Ty::I64 => "Int64",
            Ty::F64 => "Float64",
            Ty::Bool => "Bool",
            Ty::Unit => "Unit",
            Ty::Error => "<error>",
        }
    }

    /// `true` untuk tipe integer (I32/I64).
    pub fn is_int(self) -> bool {
        matches!(self, Ty::I32 | Ty::I64)
    }

    /// `true` untuk tipe numerik (I32/I64/F64).
    pub fn is_num(self) -> bool {
        matches!(self, Ty::I32 | Ty::I64 | Ty::F64)
    }
}

/// Signature fungsi yang bisa dipanggil di Fase 1.
#[derive(Clone, Debug)]
pub struct FnSig {
    /// Nama fungsi.
    pub name: String,
    /// Tipe parameter berurutan.
    pub params: Vec<Ty>,
    /// Tipe balikan.
    pub ret: Ty,
}

/// Fungsi yang sudah diperiksa tipe-nya (selaras item unik program).
#[derive(Clone, Debug)]
pub struct FnChecked {
    /// Nama fungsi.
    pub name: String,
    /// Tipe parameter berurutan.
    pub params: Vec<Ty>,
    /// Tipe balikan.
    pub ret: Ty,
    /// Tipe tiap lokal berdasarkan id resolusi (indeks = id).
    pub local_tys: Vec<Ty>,
    /// Tipe akhir tiap literal numerik berdasarkan offset-awal span (D-04;
    /// termasuk literal negatif yang dilipat).
    pub lit_tys: HashMap<u32, Ty>,
}

/// Hasil pemeriksaan tipe.
#[derive(Clone, Debug)]
pub struct Checked {
    /// Signature semua fungsi unik (untuk codegen dan pemanggilan).
    pub sigs: Vec<FnSig>,
    /// Fungsi terperiksa, selaras item unik program.
    pub fns: Vec<FnChecked>,
    /// Diagnostic pemeriksaan tipe.
    pub diags: DiagnosticEngine,
}

/// Periksa tipe program; tidak pernah panic.
pub fn check(program: &Program, res: &Resolved, sm: SourceMap) -> Checked {
    let mut c = Checker {
        diags: DiagnosticEngine::new(sm),
        sig_table: HashMap::new(),
        sigs: Vec::new(),
        slots: res.slots.clone(),
        fns: Vec::new(),
        current_ret: Ty::Unit,
    };
    // Pass 1: tabel signature.
    for item in &program.items {
        let Item::Fn(f) = item;
        if f.name.name.is_empty() || c.sig_table.contains_key(&f.name.name) {
            continue;
        }
        let params = f
            .params
            .iter()
            .map(|p| ty_of(&p.ty, &mut c.diags))
            .collect::<Vec<_>>();
        let ret = f.ret.as_ref().map_or(Ty::Unit, |t| ty_of(t, &mut c.diags));
        let idx = c.sigs.len();
        c.sig_table.insert(f.name.name.clone(), idx);
        c.sigs.push(FnSig {
            name: f.name.name.clone(),
            params,
            ret,
        });
        if f.params
            .iter()
            .any(|p| p.by_ref != ParamRef::None || matches!(p.ty, TypeRef::Ref { .. }))
        {
            c.unsupported("parameter referensi (&/&mut)", f.span);
        }
    }
    // Pass 2: periksa badan tiap fungsi unik.
    for (i, item) in program.items.iter().enumerate() {
        let Item::Fn(f) = item;
        if let Some(slot) = c.slots[i] {
            c.check_fn(f, slot, res);
        }
    }
    c.check_main();
    Checked {
        sigs: c.sigs,
        fns: c.fns,
        diags: c.diags,
    }
}

fn ty_of(t: &TypeRef, diags: &mut DiagnosticEngine) -> Ty {
    match t {
        TypeRef::Named(id) => match id.name.as_str() {
            "Int32" | "Int" => Ty::I32,
            "Int64" => Ty::I64,
            "Float64" => Ty::F64,
            "Bool" => Ty::Bool,
            "Unit" => Ty::Unit,
            other => {
                diags.emit(Diagnostic::error(
                    codes::cap::UNSUPPORTED_FEATURE,
                    id.span,
                    format!("fitur belum didukung pada Fase 1: tipe `{other}`"),
                ));
                Ty::Error
            }
        },
        TypeRef::Ref { span, .. } => {
            diags.emit(Diagnostic::error(
                codes::cap::UNSUPPORTED_FEATURE,
                *span,
                "fitur belum didukung pada Fase 1: parameter referensi (&/&mut)",
            ));
            Ty::Error
        }
        TypeRef::Unsupported { .. } => Ty::Error,
    }
}

/// Lingkungan lokal satu fungsi.
struct Env<'a> {
    locals: Vec<Ty>,
    refs: &'a HashMap<u32, Sym>,
}

impl Env<'_> {
    fn local_ty(&self, id: u32) -> Ty {
        self.locals.get(id as usize).copied().unwrap_or(Ty::Error)
    }
}

struct Checker {
    diags: DiagnosticEngine,
    sig_table: HashMap<String, usize>,
    sigs: Vec<FnSig>,
    slots: Vec<Option<usize>>,
    fns: Vec<FnChecked>,
    /// Tipe balikan fungsi yang sedang diperiksa.
    current_ret: Ty,
}

impl Checker {
    fn unsupported(&mut self, what: &str, span: Span) {
        self.diags.emit(Diagnostic::error(
            codes::cap::UNSUPPORTED_FEATURE,
            span,
            format!("fitur belum didukung pada Fase 1: {what}"),
        ));
    }

    fn mismatch(&mut self, span: Span, expected: Ty, found: Ty) {
        self.diags.emit(
            Diagnostic::error(
                codes::ty::MISMATCH,
                span,
                format!(
                    "tipe tidak cocok: diharapkan `{}`, ditemukan `{}`",
                    expected.name(),
                    found.name()
                ),
            )
            .with_note("tidak ada konversi implisit antar variabel (D-04)"),
        );
    }

    fn check_fn(&mut self, f: &ast::FnDecl, slot: usize, res: &Resolved) {
        let params = self.sigs[slot].params.clone();
        let ret = self.sigs[slot].ret;
        self.current_ret = ret;
        let fr = &res.fns[slot];
        let mut env = Env {
            locals: params.clone(),
            refs: &fr.refs,
        };
        let mut lit = HashMap::new();
        let body_ty = self.block(&f.body, ret, &mut env, &mut lit, true);
        // Return path dasar: non-Unit wajib diakhiri `return` atau tail bertipe.
        if ret != Ty::Unit && ret != Ty::Error {
            let ends_with_return = f
                .body
                .stmts
                .last()
                .is_some_and(|s| matches!(s, Stmt::Return { .. }));
            let tail_ok = body_ty == ret && f.body.tail.is_some();
            if !ends_with_return && !tail_ok {
                self.diags.emit(Diagnostic::error(
                    codes::ty::RETURN_PATH,
                    f.name.span,
                    format!(
                        "jalur `return` tidak lengkap: badan `{}` tidak selalu mengembalikan `{}`",
                        f.name.name,
                        ret.name()
                    ),
                )
                .with_help("akhiri badan dengan `return <nilai>` atau tail expression"));
            }
        }
        self.fns.push(FnChecked {
            name: self.sigs[slot].name.clone(),
            params,
            ret,
            local_tys: env.locals,
            lit_tys: lit,
        });
        self.current_ret = Ty::Unit;
    }

    fn check_main(&mut self) {
        let Some(&idx) = self.sig_table.get("main") else {
            self.diags.emit(
                Diagnostic::error(
                    codes::name::NOT_FOUND,
                    Span::new(0, 0),
                    "fungsi `main` tidak ditemukan (entry point)",
                )
                .with_help("tambahkan `fn main() { ... }`"),
            );
            return;
        };
        let sig = &self.sigs[idx];
        if !sig.params.is_empty() {
            self.diags.emit(Diagnostic::error(
                codes::ty::BAD_CALL,
                Span::new(0, 0),
                "`main` tidak boleh punya parameter",
            ));
        }
        if sig.ret != Ty::Unit {
            self.diags.emit(Diagnostic::error(
                codes::ty::MISMATCH,
                Span::new(0, 0),
                format!(
                    "`main` harus mengembalikan `Unit`, ditemukan `{}`",
                    sig.ret.name()
                ),
            ));
        }
    }

    /// Block: kembalikan tipe block (tail atau Unit). `is_body` menandai badan
    /// fungsi (mismatch tail-tipe balikan diperiksa lewat return path).
    fn block(
        &mut self,
        b: &ast::Block,
        expected: Ty,
        env: &mut Env,
        lit: &mut HashMap<u32, Ty>,
        is_body: bool,
    ) -> Ty {
        let saved = env.locals.len();
        for s in &b.stmts {
            self.stmt(s, env, lit);
        }
        let ty = match &b.tail {
            Some(t) => {
                let exp = if is_body { None } else { Some(expected) };
                let tail_span = t.span();
                let tt = self.expr(t, exp, env, lit);
                if !is_body && tt != expected && tt != Ty::Error && expected != Ty::Unit {
                    self.mismatch(tail_span, expected, tt);
                    Ty::Error
                } else {
                    tt
                }
            }
            None => Ty::Unit,
        };
        // Badan fungsi: jangan truncate (local_tys untuk codegen); block nested
        // kembali ke batas scopenya.
        if !is_body {
            env.locals.truncate(saved);
        }
        ty
    }

    fn stmt(&mut self, s: &Stmt, env: &mut Env, lit: &mut HashMap<u32, Ty>) {
        match s {
            Stmt::Binding {
                name: _, ty, value, ..
            } => {
                let ann = ty.as_ref().map(|t| ty_of(t, &mut self.diags));
                let vt = self.expr(value, ann, env, lit);
                let local_ty = match ann {
                    Some(a) => {
                        if vt != a && vt != Ty::Error {
                            self.mismatch(value.span(), a, vt);
                        }
                        a
                    }
                    None => vt,
                };
                env.locals.push(local_ty);
            }
            Stmt::Return { value, span } => {
                let ret = self.current_ret;
                match value {
                    Some(v) => {
                        let vt = self.expr(v, Some(ret), env, lit);
                        if vt != ret && vt != Ty::Error {
                            self.mismatch(v.span(), ret, vt);
                        }
                    }
                    None => {
                        if ret != Ty::Unit && ret != Ty::Error {
                            self.mismatch(*span, ret, Ty::Unit);
                        }
                    }
                }
            }
            Stmt::Jump { span, .. } => {
                self.unsupported("`break`/`continue` (konteks loop menyusul)", *span);
            }
            Stmt::While { cond, body, .. } => {
                let ct = self.expr(cond, None, env, lit);
                if ct != Ty::Bool && ct != Ty::Error {
                    self.diags.emit(Diagnostic::error(
                        codes::ty::NON_BOOL_CONDITION,
                        cond.span(),
                        format!("kondisi `while` harus `Bool`, ditemukan `{}`", ct.name()),
                    ));
                }
                let bt = self.block(body, Ty::Unit, env, lit, false);
                if bt != Ty::Unit && bt != Ty::Error {
                    self.mismatch(body.span, Ty::Unit, bt);
                }
            }
            Stmt::Expr {
                expr,
                op: Some(op),
                rhs: Some(rhs),
                ..
            } => {
                // Assignment (D-06). LHS harus variabel mutable (place F1).
                let (lhs_ty, mutable) = match expr {
                    Expr::Ident(i) => match env.refs.get(&i.span.start) {
                        Some(Sym::Local { id, mutable }) => (env.local_ty(*id), *mutable),
                        _ => (Ty::Error, false),
                    },
                    other => {
                        self.diags.emit(Diagnostic::error(
                            codes::ty::ASSIGN_IMMUTABLE,
                            other.span(),
                            "sisi kiri assignment harus variabel yang mutable",
                        ));
                        (Ty::Error, false)
                    }
                };
                if !mutable && lhs_ty != Ty::Error {
                    self.diags.emit(
                        Diagnostic::error(
                            codes::ty::ASSIGN_IMMUTABLE,
                            expr.span(),
                            "assignment ke binding immutable (`let`)",
                        )
                        .with_help("ubah deklarasi menjadi `var` bila memang perlu diubah"),
                    );
                }
                let vt = self.expr(rhs, Some(lhs_ty), env, lit);
                if let Some(bin) = match op {
                    AssignOp::Assign => None,
                    AssignOp::Add => Some(BinOp::Add),
                    AssignOp::Sub => Some(BinOp::Sub),
                    AssignOp::Mul => Some(BinOp::Mul),
                    AssignOp::Div => Some(BinOp::Div),
                    AssignOp::Rem => Some(BinOp::Rem),
                } {
                    self.bin_rules(bin, lhs_ty, vt, rhs.span());
                }
            }
            Stmt::Expr { expr, .. } => {
                self.expr(expr, None, env, lit);
            }
        }
    }

    /// Aturan tipe operator biner (dipakai ekspresi biner dan compound assign).
    fn bin_rules(&mut self, op: BinOp, l: Ty, r: Ty, span: Span) {
        use BinOp::*;
        let ok = match op {
            Add | Sub | Mul | Div => l.is_num() && l == r,
            Rem => l.is_int() && l == r,
            Eq | Ne => (l.is_num() || l == Ty::Bool) && l == r,
            Lt | Gt | Le | Ge => l.is_num() && l == r,
            And | Or => l == Ty::Bool && r == Ty::Bool,
            BitAnd | BitOr | BitXor | Shl | Shr => l.is_int() && l == r,
            Coalesce => false,
        };
        if !ok && l != Ty::Error && r != Ty::Error {
            self.diags.emit(
                Diagnostic::error(
                    codes::ty::INVALID_OPERAND,
                    span,
                    format!(
                        "operand tidak valid untuk `{}`: `{}` dan `{}`",
                        bin_op_str(op),
                        l.name(),
                        r.name()
                    ),
                )
                .with_note("tidak ada konversi implisit antar variabel (D-04)"),
            );
        }
    }

    fn expr(
        &mut self,
        e: &Expr,
        expected: Option<Ty>,
        env: &mut Env,
        lit: &mut HashMap<u32, Ty>,
    ) -> Ty {
        match e {
            Expr::Lit(l) => self.literal(l, expected, lit),
            Expr::Ident(i) => match env.refs.get(&i.span.start) {
                Some(Sym::Local { id, .. }) => env.local_ty(*id),
                Some(Sym::Fn { .. } | Sym::IntrinsicPrint) => {
                    self.diags.emit(Diagnostic::error(
                        codes::ty::BAD_CALL,
                        i.span,
                        "fungsi dipakai sebagai nilai; panggil dengan `(...)`",
                    ));
                    Ty::Error
                }
                None => Ty::Error, // sudah UL0100 di resolusi
            },
            Expr::Unary { op, expr, span } => self.unary(*op, expr, *span, expected, env, lit),
            Expr::Binary { op, lhs, rhs, span } => {
                use BinOp::*;
                let propagates = matches!(
                    op,
                    Add | Sub | Mul | Div | Rem | BitAnd | BitOr | BitXor | Shl | Shr
                );
                let is_cmp = matches!(op, Eq | Ne | Lt | Gt | Le | Ge);
                // D-04: literal mengikuti expected type dari kedua arah.
                // - lhs → rhs (default): `a: Int64 << 2` memberi `2` tipe Int64.
                // - rhs → lhs saat lhs literal integer: `0 - x` memberi `0`
                //   tipe x (tanpa suffix literal di bahasa).
                let (lt, rt) = if matches!(lhs.as_ref(), Expr::Lit(Lit::Int { .. }))
                    && (propagates || is_cmp)
                {
                    let rt = self.expr(rhs, if propagates { expected } else { None }, env, lit);
                    let lt = if rt.is_num() {
                        self.expr(lhs, Some(rt), env, lit)
                    } else {
                        self.expr(lhs, None, env, lit)
                    };
                    (lt, rt)
                } else {
                    let lt = self.expr(lhs, if propagates { expected } else { None }, env, lit);
                    let rt_exp = if lt.is_num() || lt == Ty::Bool {
                        Some(lt)
                    } else {
                        None
                    };
                    let rt = self.expr(rhs, rt_exp, env, lit);
                    (lt, rt)
                };
                self.bin_rules(*op, lt, rt, *span);
                match op {
                    Eq | Ne | Lt | Gt | Le | Ge | And | Or => Ty::Bool,
                    Coalesce => {
                        self.unsupported("`??` (masuk Fase 2)", *span);
                        Ty::Error
                    }
                    _ => {
                        if lt == Ty::Error || rt == Ty::Error {
                            Ty::Error
                        } else {
                            lt
                        }
                    }
                }
            }
            Expr::Call { callee, args, span } => self.call(callee, args, *span, env, lit),
            Expr::If {
                cond,
                then,
                els,
                span,
            } => {
                let ct = self.expr(cond, None, env, lit);
                if ct != Ty::Bool && ct != Ty::Error {
                    self.diags.emit(Diagnostic::error(
                        codes::ty::NON_BOOL_CONDITION,
                        cond.span(),
                        format!("kondisi `if` harus `Bool`, ditemukan `{}`", ct.name()),
                    ));
                }
                let exp = match expected {
                    Some(t) if t != Ty::Unit => Some(t),
                    _ => None,
                };
                let tt = self.block(then, exp.unwrap_or(Ty::Unit), env, lit, false);
                let et = els.as_ref().map(|e| self.expr(e, exp, env, lit));
                match (els, et) {
                    (Some(_), Some(et)) => {
                        if tt == et || tt == Ty::Error || et == Ty::Error {
                            if tt == Ty::Error { Ty::Error } else { tt }
                        } else {
                            self.mismatch(*span, tt, et);
                            Ty::Error
                        }
                    }
                    _ => Ty::Unit,
                }
            }
            Expr::Block { block, .. } => {
                self.block(block, expected.unwrap_or(Ty::Unit), env, lit, false)
            }
            Expr::StructLit { span, .. } => {
                self.unsupported("struct literal (masuk Fase 2)", *span);
                Ty::Error
            }
            Expr::Method { span, .. } => {
                self.unsupported("panggilan metode (masuk Fase 2)", *span);
                Ty::Error
            }
            Expr::Field { span, .. } => {
                self.unsupported("akses field (masuk Fase 2)", *span);
                Ty::Error
            }
            Expr::Index { span, .. } => {
                self.unsupported("indeks (masuk Fase 2)", *span);
                Ty::Error
            }
            Expr::Unsupported { .. } => Ty::Error, // UL9001 sudah dari parser
        }
    }

    fn literal(&mut self, l: &Lit, expected: Option<Ty>, lit: &mut HashMap<u32, Ty>) -> Ty {
        match l {
            Lit::Int { text, span } => {
                let mag = parse_int_mag(text);
                let ty = match expected {
                    Some(Ty::I64) => Ty::I64,
                    Some(Ty::F64) => Ty::F64,
                    _ => Ty::I32, // fallback tanpa konteks (D-04)
                };
                // Rentang diperiksa terhadap tipe akhir; int sebagai Float64
                // selalu muat (presisi boleh hilang).
                if ty == Ty::I32 && mag.is_none_or(|m| m > I32_MAX_MAG) {
                    self.range_error(*span, text, Ty::I32);
                }
                if ty == Ty::I64 && mag.is_none_or(|m| m > I64_MAX_MAG) {
                    self.range_error(*span, text, Ty::I64);
                }
                lit.insert(span.start, ty);
                ty
            }
            Lit::Float { text, span } => {
                let ty = match expected {
                    Some(Ty::F64) | None => Ty::F64,
                    Some(other) => {
                        self.mismatch(*span, other, Ty::F64);
                        Ty::Error
                    }
                };
                if ty == Ty::F64 {
                    let ok = text
                        .replace('_', "")
                        .parse::<f64>()
                        .is_ok_and(|v| v.is_finite());
                    if !ok {
                        self.range_error(*span, text, Ty::F64);
                    }
                    lit.insert(span.start, Ty::F64);
                }
                ty
            }
            Lit::Bool { span, .. } => match expected {
                None | Some(Ty::Bool) | Some(Ty::Unit) => Ty::Bool,
                Some(other) => {
                    self.mismatch(*span, other, Ty::Bool);
                    Ty::Error
                }
            },
            Lit::Str { span, .. } => {
                self.unsupported("literal string", *span);
                Ty::Error
            }
            Lit::Unit { .. } => Ty::Unit,
        }
    }

    fn range_error(&mut self, span: Span, text: &str, ty: Ty) {
        self.diags.emit(
            Diagnostic::error(
                codes::ty::LITERAL_OUT_OF_RANGE,
                span,
                format!(
                    "literal `{text}` di luar rentang tipe akhir `{}`",
                    ty.name()
                ),
            )
            .with_help("beri anotasi tipe yang lebih lebar (mis. `Int64`) atau kurangi nilai"),
        );
    }

    fn unary(
        &mut self,
        op: UnOp,
        inner: &Expr,
        span: Span,
        expected: Option<Ty>,
        env: &mut Env,
        lit: &mut HashMap<u32, Ty>,
    ) -> Ty {
        match op {
            UnOp::Ref | UnOp::RefMut => {
                self.diags.emit(
                    Diagnostic::error(
                        codes::mem::REF_OUTSIDE_PARAM,
                        span,
                        "`&`/`&mut` di ekspresi tidak boleh sebelum borrow checker (D-25)",
                    )
                    .with_help("referensi hanya boleh pada parameter fungsi sampai Fase 4"),
                );
                Ty::Error
            }
            UnOp::Not => {
                let t = self.expr(inner, None, env, lit);
                if t != Ty::Bool && t != Ty::Error {
                    self.invalid_operand("!", span, t);
                }
                Ty::Bool
            }
            UnOp::BitNot => {
                let t = self.expr(inner, expected.filter(|t| t.is_int()), env, lit);
                if !t.is_int() && t != Ty::Error {
                    self.invalid_operand("~", span, t);
                }
                t
            }
            UnOp::Neg => {
                // Lipat literal negatif: rentang diperiksa terhadap tipe akhir.
                if let Expr::Lit(Lit::Int { text, span: lsp }) = inner {
                    let ty = match expected {
                        Some(Ty::I64) => Ty::I64,
                        Some(Ty::F64) => Ty::F64,
                        _ => Ty::I32,
                    };
                    let mag = parse_int_mag(text);
                    let max_mag = match ty {
                        Ty::I32 => I32_MIN_MAG,
                        Ty::I64 => I64_MIN_MAG,
                        _ => u128::MAX,
                    };
                    if ty != Ty::F64 && mag.is_none_or(|m| m > max_mag) {
                        self.range_error(*lsp, text, ty);
                    }
                    if ty != Ty::F64 {
                        lit.insert(lsp.start, ty);
                    }
                    lit.insert(span.start, ty);
                    return ty;
                }
                let t = self.expr(inner, expected.filter(|t| t.is_num()), env, lit);
                if !t.is_num() && t != Ty::Error {
                    self.invalid_operand("-", span, t);
                }
                t
            }
        }
    }

    fn invalid_operand(&mut self, op: &str, span: Span, t: Ty) {
        self.diags.emit(Diagnostic::error(
            codes::ty::INVALID_OPERAND,
            span,
            format!("operand tidak valid untuk `{op}`: `{}`", t.name()),
        ));
    }

    fn call(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        span: Span,
        env: &mut Env,
        lit: &mut HashMap<u32, Ty>,
    ) -> Ty {
        let sym = match callee {
            Expr::Ident(i) => env.refs.get(&i.span.start).copied(),
            _ => None,
        };
        match sym {
            Some(Sym::Fn { index }) => {
                let sig = self.sigs[index].clone();
                if args.len() != sig.params.len() {
                    self.diags.emit(Diagnostic::error(
                        codes::ty::BAD_CALL,
                        span,
                        format!(
                            "`{}` menerima {} argumen, diberikan {}",
                            sig.name,
                            sig.params.len(),
                            args.len()
                        ),
                    ));
                    for a in args {
                        self.expr(a, None, env, lit);
                    }
                    return sig.ret;
                }
                for (a, pt) in args.iter().zip(sig.params.iter()) {
                    let at = self.expr(a, Some(*pt), env, lit);
                    if at != *pt && at != Ty::Error {
                        self.mismatch(a.span(), *pt, at);
                    }
                }
                sig.ret
            }
            Some(Sym::IntrinsicPrint) => {
                if args.len() != 1 {
                    self.diags.emit(Diagnostic::error(
                        codes::ty::BAD_CALL,
                        span,
                        format!("`print` menerima 1 argumen, diberikan {}", args.len()),
                    ));
                    for a in args {
                        self.expr(a, None, env, lit);
                    }
                    return Ty::Unit;
                }
                let at = self.expr(&args[0], None, env, lit);
                if !matches!(at, Ty::I32 | Ty::I64 | Ty::Bool) && at != Ty::Error {
                    self.diags.emit(Diagnostic::error(
                        codes::ty::BAD_CALL,
                        args[0].span(),
                        format!(
                            "`print` pada Fase 1 mendukung Int32/Int64/Bool, ditemukan `{}`",
                            at.name()
                        ),
                    ));
                }
                Ty::Unit
            }
            _ => {
                // Callee tidak terresolusi (sudah UL0100) atau bukan ident.
                for a in args {
                    self.expr(a, None, env, lit);
                }
                Ty::Error
            }
        }
    }
}

fn bin_op_str(op: BinOp) -> &'static str {
    use BinOp::*;
    match op {
        Add => "+",
        Sub => "-",
        Mul => "*",
        Div => "/",
        Rem => "%",
        Eq => "==",
        Ne => "!=",
        Lt => "<",
        Gt => ">",
        Le => "<=",
        Ge => ">=",
        And => "&&",
        Or => "||",
        BitAnd => "&",
        BitOr => "|",
        BitXor => "^",
        Shl => "<<",
        Shr => ">>",
        Coalesce => "??",
    }
}

const I32_MAX_MAG: u128 = 2_147_483_647;
const I32_MIN_MAG: u128 = 2_147_483_648;
const I64_MAX_MAG: u128 = 9_223_372_036_854_775_807;
const I64_MIN_MAG: u128 = 9_223_372_036_854_775_808;

/// Magnitude literal integer (tanpa tanda); `None` bila melebihi u128.
fn parse_int_mag(text: &str) -> Option<u128> {
    let cleaned = text.replace('_', "");
    if cleaned.is_empty() || !cleaned.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    cleaned.parse::<u128>().ok()
}
