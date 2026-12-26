# ROADMAP

Versi `0.N` dirilis saat exit criteria Fase N terpenuhi. Tidak ada tanggal: progres diukur dari exit criteria.

| Fase | Nama | Deliverable | Butuh |
|---|---|---|---|
| 0 | Kontrak spesifikasi | Keputusan pemblokir + repo siap | — |
| 1 | Fondasi + irisan vertikal | Subset kecil jadi executable | 0 |
| 2 | Type system | Bahasa statically typed cukup lengkap (check) | 1 |
| 3 | IR dan native compiler | Compiler native pertama | 2 |
| 4 | Memory safety | Native memory-safe subset | 3 |
| 5 | Runtime dan concurrency | Runtime modular | 4 |
| 6 | Multi-target | Satu source, beberapa target | 5 |
| 7 | Ekosistem aplikasi | Aplikasi nyata bisa dibuat | 6 |
| 8 | Komputasi khusus | GPU, game, AI, embedded, realtime | 7 |
| 9 | Ekosistem developer | LSP, debugger, registry | 7 |

Perubahan urutan terhadap spesifikasi awal **Diterima** (D-01, 2026-12-26): tambah Fase 0; irisan vertikal end-to-end di Fase 1; move/drop dan `extern "C"` minimal maju ke Fase 3; closure di Fase 2; actor di Fase 5.

## MVP (v0.3)
**Masuk:** fungsi, struct, enum, generic, trait, pattern matching, `Result`/`Option`, modul, binary native pada satu target host, `extern "C"` minimal, move + drop dasar.

**Tidak masuk:** borrow checker penuh (v0.4), `class`, GC, async, actor, Wasm, VM, GPU, package manager.

## Non-goals v0.x
- Menggantikan seluruh ekosistem Rust, C++, Kotlin, atau Python.
- Klaim lebih cepat dari bahasa lain tanpa benchmark.
- JIT, macro, dan `comptime` penuh (belum dijadwalkan, D-23).

## Risiko
| Risiko | Penanganan |
|---|---|
| Scope terlalu luas (7 keluaran backend, banyak domain) | Satu target dulu; fase berikutnya dirinci hanya saat mendekat |
| Ownership terlambat lalu memaksa desain ulang | Model memori diputuskan di Fase 0; move/drop di Fase 3 |
| Hybrid memory tidak konsisten | Batas ownership eksplisit, tanpa konversi implisit |
| Backend berbeda perilaku | Semantik terdefinisi + differential test |
| Kompilasi lambat | Incremental compilation (Fase 7) |
| Binary besar | DCE dan LTO |
| FFI tidak aman | Batas `unsafe` eksplisit |
| GC mengganggu realtime | Profil realtime tanpa GC |
