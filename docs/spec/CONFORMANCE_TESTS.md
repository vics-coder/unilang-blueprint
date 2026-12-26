# CONFORMANCE_TESTS

## Struktur
```text
tests/
├── parse/         # snapshot AST
├── run-pass/      # jalankan, cocokkan output
├── compile-fail/  # harus ditolak dengan kode tertentu
├── ir/            # snapshot + verifier
└── fuzz/
```
## Header test
Header dibaca test runner dari komentar di bagian atas file test. Satu header
per baris, harus berada sebelum deklarasi pertama.

```rust
// expect: 55          (run-pass: satu baris stdout, cocok berurutan)
// error: UL0201 @ 4   (compile-fail: kode @ baris)
```

Aturan:
- `// expect: X` — run-pass. Setiap header cocok dengan **satu baris** stdout,
  berurutan dari atas; perbandingan menormalkan `\r\n` dan newline akhir.
- `// error: <KODE> @ <N>` — compile-fail. `<KODE>` wajib terdaftar di
  [DIAGNOSTICS](DIAGNOSTICS.md); `<N>` = baris (1-based) yang menjadi span
  utama diagnostic; file wajib ditolak oleh compiler.
- Header tanpa makna yang cocok = kesalahan konfigurasi test (runner gagal),
  bukan diabaikan.

## Jenis
Unit, integration, compile-fail, differential (O0 vs O2, antar-backend), fuzzing.

## Kriteria penerimaan
| Area | Kriteria |
|---|---|
| Lexer | semua token teruji |
| Parser | semua produksi grammar teruji, positif dan negatif |
| Type system | operasi invalid ditolak |
| Ownership | suite use-after-free / use-after-move ditolak |
| Memory | bersih di sanitizer |
| IR | semua invariant diverifikasi |
| Native | binary berjalan sesuai target |
| Wasm / VM | modul/bytecode tervalidasi dan tereksekusi |
| Concurrency | test data race |
| FFI | test ABI |
| Embedded | build freestanding tanpa runtime |
| Build | reproducible |

## Benchmark
Catat: versi compiler, hardware, OS, optimization level, dataset, memori, waktu, ukuran binary.
Pembanding: Rust/C++/Zig (native), Go (memori, waktu compile), TypeScript (web), Kotlin/Swift (mobile), Python/Julia (AI).
