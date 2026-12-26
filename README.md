# UniLang (nama sementara)

Bahasa pemrograman general-purpose, statically typed, multi-paradigma.

**Status:** Fase 1 (irisan vertikal) selesai: `ulc check` / `ulc build` menghasilkan binary native dari subset Fase 1 (`fn`, `let`/`var`, assignment, `if`, `while`, `return`; `Bool`, `Int32`, `Int64`, `Float64`; intrinsic `print`) via LLVM IR teks + clang (D-08).

## Prinsip
- **Universal capability**: satu bahasa, banyak domain dan platform.
- **Selectable abstraction**: tingkat abstraksi bisa dipilih, dari high-level sampai low-level.
- **Predictable performance**: keamanan memori tidak boleh menghapus kontrol performa secara tidak terukur.
- Bahasa, compiler, dan runtime punya spesifikasi serta siklus yang **terpisah**.
- Fitur yang tidak didukung target **harus** menghasilkan error, tidak boleh gagal diam-diam.

## Peta dokumen
| Dokumen | Isi | Dibaca saat |
|---|---|---|
| [AGENT.md](AGENT.md) | Aturan kerja developer dan AI agent | Selalu, pertama |
| [PROGRESS.md](PROGRESS.md) | Status terkini | Awal setiap sesi |
| [FASE.md](FASE.md) | Task dan exit criteria per fase | Saat memilih task |
| [ROADMAP.md](ROADMAP.md) | Milestone, scope, risiko | Saat merencanakan |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Pipeline, modul, dependency | Saat menyentuh struktur |
| [DISCUSSION.md](DISCUSSION.md) | Keputusan dan pertanyaan terbuka | Saat spesifikasi ambigu |
| [docs/AGENT_TOOLS.md](docs/AGENT_TOOLS.md) | Script git + database serah-terima | Saat memakai `tools/ulctx.py` |
| `CHANGELOG.md` | Catatan perubahan (otomatis) | Saat menelusuri riwayat |

## Spesifikasi (`docs/spec/`)
| Dokumen | Topik |
|---|---|
| [LANGUAGE_SPEC](docs/spec/LANGUAGE_SPEC.md) | Semantik bahasa |
| [SYNTAX](docs/spec/SYNTAX.md) | Leksikal dan grammar |
| [TYPE_SYSTEM](docs/spec/TYPE_SYSTEM.md) | Tipe, generic, trait, inference |
| [MEMORY_MODEL](docs/spec/MEMORY_MODEL.md) | Ownership, borrowing, RC, GC, manual |
| [DIAGNOSTICS](docs/spec/DIAGNOSTICS.md) | Kode diagnostic dan format pesan |
| [IR_SPEC](docs/spec/IR_SPEC.md) | HIR, MIR, TIR |
| [RUNTIME_SPEC](docs/spec/RUNTIME_SPEC.md) | Runtime dan concurrency |
| [STANDARD_LIBRARY](docs/spec/STANDARD_LIBRARY.md) | Lapisan library |
| [TARGETS](docs/spec/TARGETS.md) | Platform dan backend |
| [FFI_SPEC](docs/spec/FFI_SPEC.md) | Interoperabilitas |
| [PACKAGE_SYSTEM](docs/spec/PACKAGE_SYSTEM.md) | CLI `uni` dan paket |
| [SECURITY](docs/spec/SECURITY.md) | Model keamanan |
| [CONFORMANCE_TESTS](docs/spec/CONFORMANCE_TESTS.md) | Pengujian |

## Mulai
1. Ekstrak ke folder sendiri, lalu `python3 tools/ulctx.py init`.
2. Putuskan D-01 s.d. D-09 di [DISCUSSION.md](DISCUSSION.md) (ubah status di judulnya menjadi `Diterima`).
3. `python3 tools/ulctx.py resume`, lalu ambil task yang siap.
