//! Test CLI `ulc` (F1-08): check, build (dengan skip jujur bila clang absen),
//! kode keluar, dan pesan berkode.
//!
//! Test boleh `panic!` (assertion); lint workspace diizinkan di sini saja.

#![allow(clippy::panic)]

use std::process::Command;

fn ulc() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ulc"))
}

fn contoh(nama: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/fase1")
        .join(nama)
}

fn ada_clang() -> bool {
    std::env::var("UL_CLANG_BIN")
        .map(|p| std::path::Path::new(&p).exists())
        .unwrap_or(false)
        || Command::new("clang-19")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        || Command::new("clang")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
}

#[test]
fn help_keluar_nol() -> std::io::Result<()> {
    let out = ulc().arg("--help").output()?;
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Penggunaan"));
    assert!(stdout.contains("ulc build"));
    Ok(())
}

#[test]
fn version_mencetak_versi() -> std::io::Result<()> {
    let out = ulc().arg("--version").output()?;
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("ulc 0.0.0"));
    Ok(())
}

#[test]
fn tanpa_argumen_ditolak_kode_dua() -> std::io::Result<()> {
    let out = ulc().output()?;
    assert_eq!(out.status.code(), Some(2));
    Ok(())
}

#[test]
fn perintah_tak_dikenal_ditolak_kode_dua() -> std::io::Result<()> {
    let out = ulc().arg("halo").output()?;
    assert_eq!(out.status.code(), Some(2));
    Ok(())
}

#[test]
fn check_contoh_valid_keluar_nol() -> std::io::Result<()> {
    let out = ulc().arg("check").arg(contoh("fib.ul")).output()?;
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).is_empty());
    Ok(())
}

#[test]
fn check_program_invalid_keluar_satu_dengan_kode() -> std::io::Result<()> {
    let dir = std::env::temp_dir();
    let unik = format!("ulc_bad_{}.ul", std::process::id());
    let path = dir.join(&unik);
    std::fs::write(&path, "fn main() {\n    let x = 1\n    x = 2\n}\n")?;
    let out = ulc().arg("check").arg(&path).output()?;
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[UL0206]"), "{stderr}");
    assert!(stderr.contains("-->"), "diagnostic harus ber-span");
    let _ = std::fs::remove_file(&path);
    Ok(())
}

#[test]
fn check_file_tidak_ada_ul9004() -> std::io::Result<()> {
    let out = ulc().arg("check").arg("/tidak/ada/t.ul").output()?;
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[UL9004]"), "{stderr}");
    Ok(())
}

#[test]
fn build_program_invalid_keluar_satu_tanpa_clang() -> std::io::Result<()> {
    // Program dengan error tipe: harus ditolak SEBELUM clang dipanggil.
    let dir = std::env::temp_dir();
    let path = dir.join(format!("ulc_bad2_{}.ul", std::process::id()));
    std::fs::write(&path, "fn main() {\n    let s = \"x\"\n}\n")?;
    let out = ulc()
        .env_remove("UL_CLANG_BIN")
        .arg("build")
        .arg(&path)
        .output()?;
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[UL9001]"), "{stderr}");
    let _ = std::fs::remove_file(&path);
    Ok(())
}

#[test]
fn build_tanpa_clang_ul9002() -> std::io::Result<()> {
    // Paksa pencarian clang gagal: hapus UL_CLANG_BIN, kosongkan PATH.
    let out = ulc()
        .env_remove("UL_CLANG_BIN")
        .env("PATH", "")
        .arg("build")
        .arg(contoh("fib.ul"))
        .output()?;
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[UL9002]"), "{stderr}");
    Ok(())
}

#[test]
fn build_contoh_fib_dan_jalankan() -> std::io::Result<()> {
    if !ada_clang() {
        eprintln!("SKIP: clang tidak ditemukan — test build dilewati");
        return Ok(());
    }
    let dir = std::env::temp_dir();
    let bin = dir.join(format!("ulc_fib_{}", std::process::id()));
    let out = ulc()
        .arg("build")
        .arg(contoh("fib.ul"))
        .arg("-o")
        .arg(&bin)
        .output()?;
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&bin).output()?;
    assert_eq!(run.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert_eq!(stdout.trim_end(), "55");
    let ll = bin.with_extension("ll");
    assert!(ll.exists(), ".ll harus tersimpan sebagai artifact");
    let _ = std::fs::remove_file(&bin);
    let _ = std::fs::remove_file(&ll);
    Ok(())
}
