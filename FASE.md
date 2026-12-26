# FASE: Daftar Pekerjaan

File ini hanya **definisi** task. Status ada di [PROGRESS.md](PROGRESS.md) (otomatis).
Format baris dibaca `tools/ulctx.py`: `| ID | Task | Butuh |`. `semua` = semua task lain di fase itu.
Fase berikutnya baru terbuka setelah semua task fase sebelumnya selesai.

## Fase 0: Kontrak spesifikasi
| ID | Task | Butuh |
|---|---|---|
| F0-01 | Putuskan D-01 s.d. D-09 (oleh pemilik) | |
| F0-02 | Terapkan keputusan ke `docs/spec/`, hapus tanda usulan | F0-01 |
| F0-03 | Review grammar terhadap semua contoh subset Fase 1 | F0-02 |
| F0-04 | Inisialisasi Cargo workspace dan CI (build, test, fmt, clippy) | |
| F0-05 | Tetapkan kode diagnostic awal dan format header test | |
| F0-99 | Verifikasi exit criteria Fase 0 | semua |

**Exit:** tidak ada keputusan pemblokir Fase 1 yang belum Diterima; CI hijau pada workspace kosong.

## Fase 1: Fondasi + irisan vertikal
Subset: `fn`, `let`, `var`, assignment, `if`, `while`, `return`; `Bool`, `Int32`, `Int64`, `Float64`; intrinsic `print` (Int32, Int64, Bool).

| ID | Task | Butuh |
|---|---|---|
| F1-01 | Source map, span, diagnostic engine | F0-04 |
| F1-02 | Lexer, termasuk aturan newline | F1-01 |
| F1-03 | Parser recursive descent + Pratt, error recovery | F1-02 |
| F1-04 | AST + dump untuk snapshot test | F1-03 |
| F1-05 | Name resolution dan scope | F1-04 |
| F1-06 | Type checker dasar (mutability, return path) | F1-05 |
| F1-07 | Emit LLVM IR teks (`.ll`), kompilasi dengan clang (D-08) | F1-06 |
| F1-08 | CLI `ulc check` / `ulc build` | F1-07 |
| F1-09 | Test runner dan fuzz lexer/parser | F1-03 |
| F1-99 | Verifikasi exit criteria Fase 1 | semua |

**Blocker:** D-01 s.d. D-09.
**Exit:** `examples/fase1/*.ul` menghasilkan output sesuai `// expect:`; program invalid di `tests/compile-fail` ditolak dengan kode dan span benar; fuzzing tanpa crash pada sesi CI; overflow dan bagi nol sesuai D-05.

## Fase 2: Type system
| ID | Task | Butuh |
|---|---|---|
| F2-01 | Struct dan enum (+ struct literal) | |
| F2-02 | Generic dan constraint | F2-01 |
| F2-03 | Trait, impl, coherence, object safety | F2-02 |
| F2-04 | Pattern matching + exhaustiveness | F2-01 |
| F2-05 | Bidirectional type inference | F2-02 |
| F2-06 | Modul, `import`, visibilitas | |
| F2-07 | `Option`, `Result`, `?`, konversi error | F2-03, F2-04 |
| F2-08 | Closure dan function type | F2-05 |
| F2-09 | `const` evaluation sederhana | |
| F2-99 | Verifikasi exit criteria Fase 2 | semua |

**Blocker:** D-10 s.d. D-14.
**Exit:** `ulc check` menerima semua program valid dan menolak semua operasi tipe invalid di test suite.

## Fase 3: IR dan native compiler
| ID | Task | Butuh |
|---|---|---|
| F3-01 | HIR dan lowering dari AST bertipe | |
| F3-02 | MIR: CFG, move, drop | F3-01 |
| F3-03 | Move checking dasar (use-after-move ditolak) | F3-02 |
| F3-04 | TIR, format teks, verifier | F3-02 |
| F3-05 | Monomorphization | F3-04 |
| F3-06 | Backend LLVM, pengganti jalur F1-07 | F3-05 |
| F3-07 | `core` + `alloc` minimal (String, List) | F3-03, F3-06 |
| F3-08 | `extern "C"` minimal | F3-06 |
| F3-09 | Debug symbol dan optimisasi dasar | F3-06 |
| F3-99 | Verifikasi exit criteria Fase 3 | semua |

**Blocker:** D-15 s.d. D-17, D-25.
**Exit:** verifier lolos di semua test; output `-O0` dan `-O2` identik; test alokasi bersih di AddressSanitizer/LeakSanitizer.

## Fase 4: Memory safety
Fase 4–9 dirinci ulang sebelum dimulai.

| ID | Task | Butuh |
|---|---|---|
| F4-01 | Borrow checker dan lifetime | |
| F4-02 | RAII dan allocator interface | |
| F4-03 | `unsafe` dan operasi manual | F4-01 |
| F4-99 | Verifikasi exit criteria Fase 4 | semua |

**Exit:** compile-fail mencakup use-after-move, dangling reference, aliasing mutable, double free; tidak ada kebocoran safe subset yang diketahui.

## Fase 5: Runtime dan concurrency
| ID | Task | Butuh |
|---|---|---|
| F5-01 | `Shared<T>`, `Weak<T>`, GC opsional, `class` | |
| F5-02 | Runtime profiles, panic handler | |
| F5-03 | Async lowering, executor, scheduler | F5-02 |
| F5-04 | Structured concurrency dan actor | F5-03 |
| F5-99 | Verifikasi exit criteria Fase 5 | semua |

**Blocker:** D-18 s.d. D-21.
**Exit:** test data race dan cancellation lolos; build tanpa runtime opsional tetap berhasil.

## Fase 6: Multi-target
| ID | Task | Butuh |
|---|---|---|
| F6-01 | x86-64 dan ARM64 | |
| F6-02 | WebAssembly | |
| F6-03 | VM bytecode + verifier | |
| F6-04 | Cross-compilation, platform API, conditional compilation | F6-01 |
| F6-99 | Verifikasi exit criteria Fase 6 | semua |

**Blocker:** D-22.
**Exit:** differential test native, Wasm, VM sama untuk subset portabel.

## Fase 7: Ekosistem aplikasi
| ID | Task | Butuh |
|---|---|---|
| F7-01 | `uni` package manager, lockfile | |
| F7-02 | Incremental compilation | |
| F7-03 | Network, database interface, serialization, crypto binding | |
| F7-04 | FFI lengkap + generator binding | |
| F7-99 | Verifikasi exit criteria Fase 7 | semua |

**Exit:** satu aplikasi contoh dibangun reproducible dari lockfile.

## Fase 8: Komputasi khusus
Kerjakan satu domain per siklus.

| ID | Task | Butuh |
|---|---|---|
| F8-01 | GPU (SPIR-V), graphics | |
| F8-02 | Game: ECS, job system, audio | F8-01 |
| F8-03 | Tensor / AI | |
| F8-04 | Embedded freestanding, realtime | |
| F8-99 | Verifikasi exit criteria Fase 8 | semua |

**Exit:** tiap domain punya contoh berjalan di hardware/emulator target dan benchmark tercatat.

## Fase 9: Ekosistem developer
| ID | Task | Butuh |
|---|---|---|
| F9-01 | LSP dan dukungan IDE | |
| F9-02 | Debugger, profiler | |
| F9-03 | Formatter, linter, doc generator | |
| F9-04 | Package registry | |
| F9-99 | Verifikasi exit criteria Fase 9 | semua |

**Exit:** alur buat, edit, debug, publish paket teruji ujung ke ujung.
