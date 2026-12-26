//! Test engine diagnostic terhadap DIAGNOSTICS.md: konversi posisi, rendering,
//! dan perilaku aman pada input batas (tidak boleh panic).

use unilang_diagnostics::{Diagnostic, DiagnosticEngine, Severity, SourceMap, Span, codes};

fn sm() -> SourceMap {
    SourceMap::new("main.ul", "let x: Int32 = 3000000000\nlet y = 2\n")
}

#[test]
fn line_col_dasar() {
    let s = sm();
    // "let x: Int32 = 3000000000\nlet y = 2\n": baris 1 = byte 0..25, '\n' di 25.
    assert_eq!(
        s.line_col(0),
        unilang_diagnostics::LineCol { line: 1, col: 1 }
    );
    // Offset 5 = karakter ':'.
    assert_eq!(
        s.line_col(5),
        unilang_diagnostics::LineCol { line: 1, col: 6 }
    );
    // Offset 26 = awal baris 2.
    assert_eq!(
        s.line_col(26),
        unilang_diagnostics::LineCol { line: 2, col: 1 }
    );
}

#[test]
fn offset_clamp_tidak_panik() {
    let s = sm();
    // Offset jauh di luar sumber di-clamp ke akhir, bukan panic.
    let lc = s.line_col(u32::MAX);
    assert_eq!(lc.line, 3); // setelah '\n' terakhir
    assert!(s.line_text(99).is_empty());
    // Span dengan akhir di luar sumber menghasilkan string kosong.
    assert_eq!(s.span_text(Span::new(0, u32::MAX)), "");
    assert_eq!(s.span_text(Span::new(0, s.source_len())), s.source());
}

#[test]
fn crlf_dinormalkan_pada_teks_baris() {
    let s = SourceMap::new("a.ul", "a\r\n\r\nb\r\n");
    assert_eq!(s.line_text(1), "a");
    assert_eq!(s.line_text(2), "");
    assert_eq!(s.line_text(3), "b");
    assert_eq!(s.line_text(4), "");
}

#[test]
fn span_nol_lebar_jadi_satu_caret() {
    let s = sm();
    let eng = DiagnosticEngine::new(s);
    let d = Diagnostic::error(
        codes::syn::UNEXPECTED_TOKEN,
        Span::new(10, 10),
        "token kosong",
    );
    let out = eng.render(&d);
    let caret_line = out.lines().nth(4).unwrap_or_default();
    assert!(caret_line.contains('^') && !caret_line.contains("^^"));
}

#[test]
fn render_cocok_format_spesifikasi() {
    let s = SourceMap::new("main.ul", "    let x: Int32 = 3000000000\n");
    let eng = DiagnosticEngine::new(s);
    let d = Diagnostic::error(
        codes::ty::LITERAL_OUT_OF_RANGE,
        Span::new(19, 29),
        "literal integer 3000000000 di luar rentang tipe akhir `Int32`",
    )
    .with_help("beri anotasi tipe `Int64` atau kurangi nilai");
    let expected = "\
error[UL0201]: literal integer 3000000000 di luar rentang tipe akhir `Int32`
  --> main.ul:1:20
   |
 1 |     let x: Int32 = 3000000000
   |                    ^^^^^^^^^^
   |
   = bantuan: beri anotasi tipe `Int64` atau kurangi nilai
";
    assert_eq!(eng.render(&d), expected);
}

#[test]
fn span_multibaris_dipotong_ke_baris_pertama() {
    let src = "aaa\nbbb\n";
    let s = SourceMap::new("m.ul", src);
    let eng = DiagnosticEngine::new(s);
    // Span dari baris 1 kolom 2 sampai awal baris 2.
    let d = Diagnostic::error(codes::syn::UNEXPECTED_TOKEN, Span::new(1, 5), "rentang");
    let out = eng.render(&d);
    let caret_line = out.lines().nth(4).unwrap_or_default();
    // Baris pertama "aaa": caret mulai kolom 2, sampai akhir baris = 2 caret.
    assert!(caret_line.ends_with("^^"), "{caret_line}");
}

#[test]
fn has_errors_hanya_error() {
    let mut eng = DiagnosticEngine::new(sm());
    eng.emit(Diagnostic::warning(1, Span::new(0, 1), "peringatan"));
    eng.emit(Diagnostic::lint(1, Span::new(0, 1), "lint"));
    assert!(!eng.has_errors());
    eng.emit(Diagnostic::error(1, Span::new(0, 1), "galat"));
    assert!(eng.has_errors());
}

#[test]
fn render_all_mengurutkan_menurut_posisi() {
    let mut eng = DiagnosticEngine::new(sm());
    eng.emit(Diagnostic::error(1, Span::new(27, 28), "kedua"));
    eng.emit(Diagnostic::error(1, Span::new(0, 1), "pertama"));
    let out = eng.render_all();
    let pos_pertama = out.find("pertama").unwrap_or(0);
    let pos_kedua = out.find("kedua").unwrap_or(usize::MAX);
    assert!(pos_pertama < pos_kedua);
}

#[test]
fn severity_teks_dan_format_kode() {
    assert_eq!(Severity::Error.as_str(), "error");
    assert_eq!(Severity::Warning.as_str(), "warning");
    assert_eq!(Severity::Lint.as_str(), "lint");
    assert_eq!(codes::format_code(201), "UL0201");
    assert_eq!(codes::format_code(1), "UL0001");
    assert_eq!(codes::format_code(9001), "UL9001");
}

#[test]
fn span_baru_menormalkan_batas_terbalik() {
    let s = Span::new(9, 4);
    assert_eq!(s, Span::new(4, 9));
    let m = Span::new(0, 3).merge(Span::new(8, 10));
    assert_eq!(m, Span::new(0, 10));
}
