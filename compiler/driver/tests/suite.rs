//! Test runner suite konformance (F1-09), sesuai CONFORMANCE_TESTS.md:
//!
//! - `tests/parse/*.ul` — snapshot dump AST dibandingkan dengan `*.ast`.
//! - `tests/compile-fail/*.ul` — header `// error: KODE @ baris`; program
//!   **wajib ditolak** dengan kode dan baris span yang cocok.
//! - `tests/run-pass/*.ul` — header `// expect:` per baris stdout; analisis
//!   wajib bersih; eksekusi hanya bila clang tersedia (lewati dengan
//!   pemberitahuan bila tidak — tidak mengklaim lulus).
//!
//! Header dibaca dari komentar sebelum deklarasi pertama.

#![allow(clippy::panic)]

use std::path::{Path, PathBuf};

use unilang_codegen_ll::emit;
use unilang_diagnostics::{DiagnosticEngine, SourceMap, codes};
use unilang_semantic::{check, resolve};
use unilang_syntax::{dump_program, parse};

fn akar() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests")
}

fn baca(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Header `// expect: X` (run-pass) dan `// error: KODE @ N` (compile-fail).
fn headers(src: &str) -> (Vec<String>, Vec<(String, u32)>) {
    let mut expects = Vec::new();
    let mut errors = Vec::new();
    for line in src.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("// expect:") {
            expects.push(rest.trim().to_string());
        } else if let Some(rest) = t.strip_prefix("// error:") {
            let rest = rest.trim();
            let Some((kode, baris)) = rest.split_once('@') else {
                panic!("header compile-fail salah format: `{line}`");
            };
            errors.push((
                kode.trim().to_string(),
                baris.trim().parse::<u32>().unwrap_or(0),
            ));
        } else if !t.starts_with("//") && !t.is_empty() {
            break; // deklarasi pertama: header selesai
        }
    }
    (expects, errors)
}

/// Jalankan semua fase; kembalikan engine diagnostic gabungan + ada error.
fn analisis(path: &str, src: &str) -> (DiagnosticEngine, bool) {
    let parsed = parse(path, src);
    let res = resolve(&parsed.program, SourceMap::new(path, src));
    let c = check(&parsed.program, &res, SourceMap::new(path, src));
    let mut eng = DiagnosticEngine::new(SourceMap::new(path, src));
    for d in parsed.diags.diagnostics() {
        eng.emit(d.clone());
    }
    for d in res.diags.diagnostics() {
        eng.emit(d.clone());
    }
    for d in c.diags.diagnostics() {
        eng.emit(d.clone());
    }
    let has_err = eng.has_errors();
    (eng, has_err)
}

#[test]
fn suite_parse_snapshot() {
    let dir = akar().join("parse");
    let mut ditemukan = 0;
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let Ok(entry) = entry else { continue };
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("ul") {
            ditemukan += 1;
            let src = baca(&p);
            let nama = p.to_string_lossy().to_string();
            let parsed = parse(&nama, &src);
            assert!(
                !parsed.diags.has_errors(),
                "{}:\n{}",
                p.display(),
                parsed.diags.render_all()
            );
            let sm = SourceMap::new(&nama, &src);
            let actual = dump_program(&parsed.program, &sm);
            let ast_path = p.with_extension("ast");
            assert!(ast_path.exists(), "snapshot hilang: {}", ast_path.display());
            let expected = baca(&ast_path);
            assert_eq!(
                actual,
                expected,
                "snapshot AST {} berbeda; perbarui dengan contoh dumpgen",
                p.display()
            );
        }
    }
    assert!(ditemukan > 0, "korpus parse kosong");
}

#[test]
fn suite_compile_fail() {
    let dir = akar().join("compile-fail");
    let mut ditemukan = 0;
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let Ok(entry) = entry else { continue };
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("ul") {
            ditemukan += 1;
            let src = baca(&p);
            let nama = p.to_string_lossy().to_string();
            let (_, errs) = headers(&src);
            assert!(!errs.is_empty(), "{nama}: tanpa header // error:");
            let (eng, ada_error) = analisis(&nama, &src);
            assert!(
                ada_error,
                "{nama}: program harus DITOLAK\n{}",
                eng.render_all()
            );
            let sm = SourceMap::new(&nama, &src);
            let didapat: Vec<(String, u32)> = eng
                .diagnostics()
                .iter()
                .map(|d| (codes::format_code(d.code), sm.line_col(d.span.start).line))
                .collect();
            for (kode, baris) in &errs {
                assert!(
                    didapat.iter().any(|(k, l)| k == kode && l == baris),
                    "{nama}: diharapkan {kode} @ {baris}, didapat {didapat:?}"
                );
            }
        }
    }
    assert!(ditemukan > 0, "korpus compile-fail kosong");
}

#[test]
fn suite_run_pass() {
    let dir = akar().join("run-pass");
    let mut ditemukan = 0;
    let mut dilewati = false;
    let clang: Option<PathBuf> = std::env::var("UL_CLANG_BIN")
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .or_else(|| {
            for cand in ["clang-19", "clang"] {
                if std::process::Command::new(cand)
                    .arg("--version")
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false)
                {
                    return Some(PathBuf::from(cand));
                }
            }
            None
        });
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let Ok(entry) = entry else { continue };
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("ul") {
            ditemukan += 1;
            let src = baca(&p);
            let nama = p.to_string_lossy().to_string();
            let (expects, _) = headers(&src);
            let (eng, ada_error) = analisis(&nama, &src);
            assert!(
                !ada_error,
                "{nama}: harus lulus analisis\n{}",
                eng.render_all()
            );
            let Some(clang) = clang.as_ref() else {
                dilewati = true;
                continue; // analisis sudah divalidasi; eksekusi butuh clang
            };
            let parsed = parse(&nama, &src);
            let res = resolve(&parsed.program, SourceMap::new(&nama, &src));
            let c = check(&parsed.program, &res, SourceMap::new(&nama, &src));
            let ll = emit(&parsed.program, &res, &c, SourceMap::new(&nama, &src));
            assert!(!ll.diags.has_errors(), "{nama}: {}", ll.diags.render_all());
            let unik = format!(
                "ul_suite_{}",
                p.file_stem().and_then(|s| s.to_str()).unwrap_or("x")
            );
            let ll_path = std::env::temp_dir().join(format!("{unik}.ll"));
            let bin_path = std::env::temp_dir().join(&unik);
            std::fs::write(&ll_path, &ll.ir).unwrap_or_else(|e| panic!("tulis: {e}"));
            let cc = std::process::Command::new(clang)
                .arg(&ll_path)
                .arg("-o")
                .arg(&bin_path)
                .output()
                .unwrap_or_else(|e| panic!("clang: {e}"));
            assert!(
                cc.status.success(),
                "{nama}: clang gagal {:?}",
                String::from_utf8_lossy(&cc.stderr)
            );
            let run = std::process::Command::new(&bin_path)
                .output()
                .unwrap_or_else(|e| panic!("jalankan: {e}"));
            let stdout = String::from_utf8_lossy(&run.stdout);
            let baris: Vec<&str> = stdout.trim_end_matches(['\n', '\r']).split('\n').collect();
            assert_eq!(
                baris.len(),
                expects.len(),
                "{nama}: jumlah baris output `{stdout}`"
            );
            for (i, exp) in expects.iter().enumerate() {
                assert_eq!(
                    baris.get(i).map(|s| s.trim_end_matches('\r')),
                    Some(exp.as_str()),
                    "{nama}: baris {} tidak cocok",
                    i + 1
                );
            }
            let _ = std::fs::remove_file(&ll_path);
            let _ = std::fs::remove_file(&bin_path);
        }
    }
    assert!(ditemukan > 0, "korpus run-pass kosong");
    if dilewati {
        eprintln!(
            "CATATAN: eksekusi run-pass dilewati (clang tidak tersedia); analisis tetap divalidasi"
        );
    }
}
