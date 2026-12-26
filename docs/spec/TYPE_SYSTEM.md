# TYPE_SYSTEM v0.1 (draft)

## Primitif
| Kategori | Tipe |
|---|---|
| Boolean | `Bool` |
| Signed | `Int8` `Int16` `Int32` `Int64` `Int128` |
| Unsigned | `UInt8` `UInt16` `UInt32` `UInt64` `UInt128` |
| Float | `Float16` `Float32` `Float64` `Float128` (tergantung target) |
| Teks/byte | `Char` `String` `Byte` `Bytes` |
| Khusus | `Unit` `Never` |

`Int` = alias `Int32` (D-04). Tipe yang tidak didukung target = compile error.

## Literal numerik (D-04)
Tipe literal numerik diambil dari **expected type**; `Int32` (integer) dan `Float64` (float) hanya fallback tanpa konteks. Rentang diperiksa type checker terhadap tipe akhir literal — termasuk hasil unary minus pada literal (literal negatif, mis. `let x: Int64 = -3000000000` diperiksa sebagai Int64) — sejak Fase 1. Tidak ada konversi implisit antar variabel.

## Composite
Struct, enum, tuple, array, slice, function type, generic. Koleksi (`List`, `Map`, `Set`, `Vector`) adalah tipe library di `alloc`. `class` ditunda (D-14). Union tak bertag ditunda (D-11).

`type UserID = UInt64` adalah alias, **bukan** tipe baru. Untuk type safety pakai `struct UserID { value: UInt64 }`.

## Konversi
Tidak ada konversi numerik implisit. Gunakan `as` (aturan lossy):
- Integer → integer (naik/turun): truncation dua-komplemen (bit dipotong), deterministik, tidak pernah panic.
- Float → integer: dibulatkan ke arah nol; NaN atau di luar rentang target = **panic** runtime (D-05).
- Integer → float: dibulatkan ke nearest; dapat kehilangan presisi (diperbolehkan, lossy).
- Float → float lebih kecil: pembulatan IEEE 754; overflow menghasilkan `±Infinity`.

## Closure (D-01)
Aturan capture per fase:
- Fase 1–2: hanya nilai `Copy` non-reference, by value.
- Fase 3: tambah capture by-move (bersama move/drop).
- Fase 4: tambah capture by-borrow (bersama borrow checker).

## Generic
- Generic function, struct, enum, trait; constraint `T: A + B`.
- Associated type dan const generic: setelah dasar stabil.
- Implementasi: monomorphization. Type erasure hanya pada boundary eksplisit.

## Trait
- Kemampuan tipe, bukan inheritance.
- Static dispatch default; dynamic dispatch eksplisit (sintaks `dyn` belum diputuskan).
- Coherence: maksimal satu impl per (trait, tipe); impl harus berada di paket milik trait atau tipenya.
- Object safety: method yang mengembalikan `Self` atau generic tidak bisa dipanggil lewat dynamic dispatch.
- Trait bawaan minimal: `Copy`, `Clone`, `Eq`, `Ord`, `From<T>`. `Float` tidak `Ord` total karena NaN.

## Inference (D-12)
Bidirectional: literal, inisialisasi, expected type, constraint generic. Signature fungsi eksplisit. Tipe tidak pernah ditentukan saat runtime.

## Null safety
`T?` = `Option<T>`; nilai kosong `None`. Tidak ada `null` implisit; `null` hanya di boundary FFI.

## Pattern (D-07)
Nama polos di pattern = variant bila nama cocok dengan variant enum dari tipe yang dicocokkan; selain itu binding baru. Binding berhuruf kapital memicu lint.

## Exhaustiveness
`match` pada enum tertutup wajib lengkap; kasus yang hilang disebut dalam diagnostic.
