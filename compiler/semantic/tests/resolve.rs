//! Test name resolution F1: tabel fungsi dua-pass, scope bersarang, shadowing,
//! duplikat, dan intrinsic print.

#![allow(clippy::panic)]

use unilang_diagnostics::{SourceMap, codes};
use unilang_syntax::parse as _parse;
use unilang_syntax::{ast, parse};

use unilang_semantic::{Sym, resolve};

fn resolve_src(src: &str) -> unilang_semantic::Resolved {
    let out = parse("t.ul", src);
    resolve(&out.program, SourceMap::new("t.ul", src))
}

fn codes(r: &unilang_semantic::Resolved) -> Vec<u32> {
    r.diags.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn fib_dua_pass_rekursi_maju() {
    // Rekursi (fib memanggil fib) dan panggilan maju (main memanggil helper
    // yang dideklarasikan belakangan) harus terresolusi.
    let src = "fn main() {\n    helper(1)\n}\nfn helper(x: Int32) {\n    print(x)\n}";
    let r = resolve_src(src);
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
    assert_eq!(r.fns.len(), 2);
    // main: callee helper → Fn{1}
    let main = &r.fns[0];
    let helper_ref = main
        .refs
        .values()
        .find(|s| matches!(s, Sym::Fn { index: 1 }));
    assert!(helper_ref.is_some(), "panggilan maju harus terresolusi");
}

#[test]
fn param_dan_lokal_terresolusi() {
    let src = "fn f(n: Int32) {\n    let m = n + 1\n    print(m)\n}";
    let r = resolve_src(src);
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
    let f = &r.fns[0];
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.params[0].name, "n");
    // Referensi n di RHS harus menunjuk Local id 0 (param).
    let n_sym = f
        .refs
        .values()
        .find(|s| matches!(s, Sym::Local { id: 0, .. }));
    assert!(n_sym.is_some(), "n harus terresolusi ke param");
    // m harus ada sebagai Local id 1.
    let m_sym = f
        .refs
        .values()
        .find(|s| matches!(s, Sym::Local { id: 1, .. }));
    assert!(m_sym.is_some(), "m harus terresolusi");
}

#[test]
fn nama_tidak_ditemukan_ul0100() {
    let r = resolve_src("fn f() {\n    y = 1\n}");
    assert!(
        codes(&r).contains(&codes::name::NOT_FOUND),
        "{}",
        r.diags.render_all()
    );
}

#[test]
fn fungsi_duplikat_ul0101_dan_badan_dilewati() {
    let r = resolve_src("fn g() {\n    print(1)\n}\nfn g() {\n    zzz = 1\n}");
    assert!(codes(&r).contains(&codes::name::DUPLICATE));
    // Badan deklarasi kedua dilewati: `zzz` tidak menghasilkan NOT_FOUND lagi.
    assert!(
        !codes(&r).contains(&codes::name::NOT_FOUND),
        "{}",
        r.diags.render_all()
    );
    assert_eq!(r.fns.len(), 1);
}

#[test]
fn binding_duplikat_scope_sama_ul0101() {
    let r = resolve_src("fn f() {\n    let a = 1\n    let a = 2\n}");
    assert!(
        codes(&r).contains(&codes::name::DUPLICATE),
        "{}",
        r.diags.render_all()
    );
}

#[test]
fn shadowing_di_scope_dalam_diizinkan() {
    let src = "fn f(n: Int32) {\n    if n < 2 {\n        let n = 5\n        print(n)\n    }\n    print(n)\n}";
    let r = resolve_src(src);
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
}

#[test]
fn rhs_melihat_scope_luar() {
    let src = "fn f() {\n    let x = 1\n    {\n        let y = x + 1\n        print(y)\n    }\n}";
    let r = resolve_src(src);
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
}

#[test]
fn print_diresolusi_intrinsic() {
    let r = resolve_src("fn main() {\n    print(1)\n}");
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
    let main = &r.fns[0];
    assert!(main.refs.values().any(|s| *s == Sym::IntrinsicPrint));
}

#[test]
fn var_mutable_tercatat() {
    let src = "fn f() {\n    var i = 0\n    i = i + 1\n    let j = i\n}";
    let r = resolve_src(src);
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
    let f = &r.fns[0];
    let i_sym = f.refs.values().find(|s| {
        matches!(
            s,
            Sym::Local {
                id: 0,
                mutable: true
            }
        )
    });
    assert!(i_sym.is_some(), "var i harus mutable");
    let j_sym = f.refs.values().find(|s| {
        matches!(
            s,
            Sym::Local {
                id: 1,
                mutable: false
            }
        )
    });
    assert!(j_sym.is_some(), "let j harus immutable");
}

#[test]
fn while_dan_if_scope() {
    let src = "fn f() {\n    var i = 0\n    while i < 3 {\n        let g = i\n        i = g + 1\n    }\n}";
    let r = resolve_src(src);
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
}

#[test]
fn ast_fib_tetap_utuh_setelah_resolusi() {
    // Sanity: resolve tidak mengubah program (param &Program).
    let src = "fn fib(n: Int32) -> Int32 {\n    if n < 2 {\n        return n\n    }\n    return fib(n - 1) + fib(n - 2)\n}";
    let out = _parse("fib.ul", src);
    assert_eq!(out.program.items.len(), 1);
    let r = resolve(&out.program, SourceMap::new("fib.ul", src));
    assert!(!r.diags.has_errors(), "{}", r.diags.render_all());
    assert!(matches!(out.program.items[0], ast::Item::Fn(_)));
}
