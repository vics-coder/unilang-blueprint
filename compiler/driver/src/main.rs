//! `ulc`: driver CLI compiler UniLang.
//!
//! F1-08: `check` dan `build` aktif (pipeline di [pipeline]). Input pengguna
//! tidak boleh membuat binary panic; tidak ada `unwrap`/`expect`.

use std::process::ExitCode;

mod pipeline;

const USAGE: &str = "\
Penggunaan:
  ulc check <file>          Periksa program tanpa menghasilkan output
  ulc build <file> [-o out] Kompilasi program (LLVM IR teks + clang, D-08)
  ulc --version             Tampilkan versi
  ulc --help                Tampilkan bantuan

Kode keluar: 0 sukses, 1 program ditolak/backend gagal, 2 salah pakai.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            eprintln!("error: tidak ada perintah\n\n{USAGE}");
            ExitCode::from(2)
        }
        Some("-h" | "--help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("-V" | "--version") => {
            println!("ulc {} (Fase 1)", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("check") => match args.get(1) {
            Some(file) => ExitCode::from(pipeline::run_check(file).clamp(0, 255) as u8),
            None => {
                eprintln!("error: `check` butuh tepat satu argumen file\n\n{USAGE}");
                ExitCode::from(2)
            }
        },
        Some("build") => {
            let mut file = None;
            let mut out = None;
            let mut rest = args[1..].iter();
            // Parsing sederhana: file posisional pertama; -o <out> opsional.
            let mut bad = false;
            while let Some(a) = rest.next() {
                if a == "-o" {
                    match rest.next() {
                        Some(o) => out = Some(o.clone()),
                        None => {
                            eprintln!("error: `-o` butuh nilai\n\n{USAGE}");
                            return ExitCode::from(2);
                        }
                    }
                } else if file.is_none() {
                    file = Some(a.clone());
                } else {
                    bad = true;
                }
            }
            if bad || file.is_none() {
                eprintln!("error: `build` butuh tepat satu file dan opsional `-o out`\n\n{USAGE}");
                return ExitCode::from(2);
            }
            ExitCode::from(
                pipeline::run_build(file.unwrap_or_default().as_str(), out.as_deref()).clamp(0, 255)
                    as u8,
            )
        }
        Some(other) => {
            eprintln!("error: perintah tidak dikenal: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
