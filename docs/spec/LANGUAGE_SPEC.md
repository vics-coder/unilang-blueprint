# LANGUAGE_SPEC v0.1 (draft)

General-purpose, static strong typing, multi-paradigma, expression-oriented. Assignment adalah **statement**, bukan expression (D-06).
Label `(D-xx)` = rujukan keputusan di [DISCUSSION](../../DISCUSSION.md); keputusan D-01 s.d. D-09 dan D-25 sudah **Diterima** (2026-12-26).

## Program
- File source berekstensi `.ul`.
- Entry point: `fn main()` atau `fn main() -> Result<Unit, E>`; `async fn main` mulai Fase 5.

## Binding
| Bentuk | Arti |
|---|---|
| `let` | immutable |
| `var` | mutable |
| `const` | konstanta compile-time |
| `comptime` | dicadangkan (D-23) |

## Semantik runtime (D-05)
- Operand, argumen, dan field dievaluasi kiri ke kanan.
- `&&`, `||`, `??` short-circuit.
- Integer overflow, bagi nol, shift di luar lebar tipe, indeks di luar batas: **panic** — di semua mode, termasuk release.
- Operasi wrapping tersedia hanya sebagai method eksplisit (mis. `wrapping_add`), tidak pernah sebagai operator default.
- Float mengikuti IEEE 754; tanpa fast-math secara default.
- Panic = abort di v0.x.

## Modul dan visibilitas
- `module name { ... }`; akses dengan `import path` (D-03).
- Default private per modul; `pub` mengekspor.
- `protected` dicadangkan, tidak dipakai sampai ada keputusan inheritance.

## Error handling
- `Result<T, E>` dan `Option<T>` adalah mekanisme utama.
- `?` propagasi (konversi error: D-13); `??` fallback untuk `Option`; `match` untuk pemrosesan.
- `panic` hanya untuk kondisi yang tidak dapat dipulihkan. Tidak ada exception di bahasa inti.

## Target dan attribute
- `@target("android")` membatasi deklarasi ke target (D-22).
- Memakai API yang tidak ada di target terpilih = **compile error**.

## Undefined behavior
Safe code tidak boleh punya undefined behavior. UB hanya mungkin lewat `unsafe` atau FFI.
