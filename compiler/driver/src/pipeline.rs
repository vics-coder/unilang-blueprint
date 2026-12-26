//! Pipeline compiler untuk CLI `ulc` (F1-08): check dan build.
//!
//! Alur: baca file → lexer/parser → resolusi → cek tipe →
//! (build) emit LLVM IR teks → panggil clang (D-08, versi mayor dipin via
//! env `UL_CLANG_BIN` atau `clang-19`/`clang` di PATH).
//! Kode keluar: 0 sukses, 1 program ditolak / backend gagal, 2 salah pakai.

use std::path::{Path, PathBuf};
use std::process::Command;

use unilang_codegen_ll::emit;
use unilang_diagnostics::{Diagnostic, DiagnosticEngine, SourceMap, codes};
use unilang_semantic::{check, resolve};
use unilang_syntax::parse;

/// Hasil `ulc check`: daftar diagnostic sudah dirender + ada error atau tidak.
pub struct CheckOutcome {
    /// Semua diagnostic (lexer+parser+resolusi+type check) ter-render.
    pub rendered: String,
    /// `true` bila ada diagnostic ber-severity error.
    pub has_errors: bool,
}

/// Jalankan seluruh fase analisis atas satu file.
pub fn analyze(path: &str, sm: SourceMap, src: &str) -> CheckOutcome {
    let parsed = parse(path, src);
    let res = resolve(&parsed.program, sm.clone());
    let checked = check(&parsed.program, &res, sm.clone());
    let mut eng = DiagnosticEngine::new(sm);
    for d in iter_of(&parsed.diags) {
        eng.emit(d);
    }
    for d in iter_of(&res.diags) {
        eng.emit(d);
    }
    for d in iter_of(&checked.diags) {
        eng.emit(d);
    }
    CheckOutcome {
        rendered: eng.render_all(),
        has_errors: eng.has_errors(),
    }
}

/// Ambil kepemilikan diagnostic dari engine (clone + kosongkan sumber).
fn iter_of(e: &DiagnosticEngine) -> Vec<Diagnostic> {
    e.diagnostics().to_vec()
}

/// `ulc check <file>`: analisis saja; tidak menghasilkan output.
pub fn run_check(path: &str) -> i32 {
    let Some((sm, src)) = read_source(path) else {
        return 1;
    };
    let outcome = analyze(path, sm, &src);
    if !outcome.rendered.is_empty() {
        eprint!("{}", outcome.rendered);
    }
    if outcome.has_errors { 1 } else { 0 }
}

/// `ulc build <file> [-o output]`: analisis + emit .ll + panggil clang.
pub fn run_build(path: &str, out: Option<&str>) -> i32 {
    let Some((sm, src)) = read_source(path) else {
        return 1;
    };
    let outcome = analyze(path, sm.clone(), &src);
    if !outcome.rendered.is_empty() {
        eprint!("{}", outcome.rendered);
    }
    if outcome.has_errors {
        return 1;
    }
    let parsed = parse(path, &src);
    let res = resolve(&parsed.program, sm.clone());
    let checked = check(&parsed.program, &res, sm.clone());
    let ll = emit(&parsed.program, &res, &checked, sm);
    if ll.diags.has_errors() {
        eprint!("{}", ll.diags.render_all());
        return 1;
    }
    // Tulis .ll di sebelah output (mudah diperiksa; artifact per ARCHITECTURE).
    let out_path = out.map_or_else(|| default_output(path), PathBuf::from);
    let ll_path = ll_side_path(&out_path);
    if let Err(e) = std::fs::write(&ll_path, &ll.ir) {
        eprintln!(
            "error[UL{}]: tidak bisa menulis {}: {e}",
            codes::cap::UNREADABLE_INPUT,
            ll_path.display()
        );
        return 1;
    }
    let Some(clang) = find_clang() else {
        eprintln!(
            "error[UL{}]: clang tidak ditemukan; set env UL_CLANG_BIN atau pasang clang-19 (D-08: versi mayor dipin)",
            codes::cap::MISSING_TOOL
        );
        return 1;
    };
    let status = Command::new(&clang)
        .arg(&ll_path)
        .arg("-o")
        .arg(&out_path)
        .status();
    match status {
        Ok(s) if s.success() => {
            println!("{} -> {}", ll_path.display(), out_path.display());
            0
        }
        Ok(s) => {
            eprintln!(
                "error[UL{}]: clang keluar dengan kode {}",
                codes::cap::TOOL_FAILED,
                s.code().unwrap_or(-1)
            );
            1
        }
        Err(e) => {
            eprintln!(
                "error[UL{}]: tidak bisa menjalankan clang: {e}",
                codes::cap::MISSING_TOOL
            );
            1
        }
    }
}

fn read_source(path: &str) -> Option<(SourceMap, String)> {
    match std::fs::read_to_string(path) {
        Ok(src) => {
            let sm = SourceMap::new(path, src.clone());
            Some((sm, src))
        }
        Err(e) => {
            eprintln!(
                "error[UL{}]: tidak bisa membaca {path}: {e}",
                codes::cap::UNREADABLE_INPUT
            );
            None
        }
    }
}

/// Output default: nama file tanpa ekstensi.
fn default_output(input: &str) -> PathBuf {
    let p = Path::new(input);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("a");
    PathBuf::from(stem)
}

/// Path `.ll` pendamping output (artifact per ARCHITECTURE.md).
fn ll_side_path(out: &Path) -> PathBuf {
    let mut p = out.to_path_buf();
    p.set_extension("ll");
    p
}

/// Cari clang: env `UL_CLANG_BIN`, lalu `clang-19`, lalu `clang` (D-08: pin mayor).
fn find_clang() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("UL_CLANG_BIN") {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    for cand in ["clang-19", "clang"] {
        let ok = Command::new(cand)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok {
            return Some(PathBuf::from(cand));
        }
    }
    None
}
