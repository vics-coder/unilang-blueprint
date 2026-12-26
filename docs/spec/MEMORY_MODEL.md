# MEMORY_MODEL v0.1 (draft)

Ownership adalah default. Strategi lain harus **terlihat di tipe**. Objek tidak pernah berpindah strategi secara implisit.

## Strategi
| Strategi | Pakai untuk | Mulai |
|---|---|---|
| Ownership + RAII | default | Fase 3 (dasar), 4 (penuh) |
| Reference counting | shared ownership | Fase 5 |
| Garbage collection | managed object graph | Fase 5 |
| Manual | low-level, embedded | Fase 4 |

## Ownership (D-15)
- Setiap nilai punya satu owner; di-drop saat keluar scope.
- Tipe `Copy` disalin; lainnya **dipindah** saat assignment, pass-by-value, atau return.
```rust
let texture = Texture.load("grass.png")
let renderer = Renderer.new(texture)   // texture dipindah
// texture di sini = compile error
```

## Borrowing (Fase 4)
- Banyak `&T` **atau** tepat satu `&mut T`.
- Reference tidak boleh hidup lebih lama dari owner.
- Safe code bebas data race, double free, use-after-free, dangling reference.

## Referensi sebelum borrow checker (D-25)
Berlaku sampai borrow checker ada (Fase 4):
- `&` dan `&mut` hanya boleh di **parameter** fungsi; tidak boleh disimpan (variabel/field) atau dikembalikan.
- Dalam satu panggilan: variabel yang dipinjam `&mut` tidak boleh dipakai sebagai argumen lain; variabel yang dipinjam `&` tidak boleh dipindah (move) atau dipinjam `&mut`.

Aturan ini adalah pemblokir Fase 3 di [FASE](../../FASE.md).

## Reference counting
`Shared<T>` eksplisit, `clone()` menambah hitungan, `Weak<T>` untuk memutus siklus.

## Garbage collection
Opt-in per tipe (`@memory(gc)`, D-19). Generational + incremental; concurrent belakangan. Heap limit dan memory pressure dapat dikonfigurasi. GC tidak mengelola tipe ownership-native. Interaksi dengan borrowing: D-21.

## Manual
Hanya dalam `unsafe` atau API low-level.
```rust
unsafe {
    let allocator = HeapAllocator.new()
    let buffer: Pointer<Byte> = allocator.allocate(4096)
    allocator.deallocate(buffer)
}
```

## Profil
| Profil | Perilaku |
|---|---|
| managed | ownership + GC + RC |
| native | ownership + RC + allocator |
| embedded | ownership + static/stack/custom allocator |
| realtime | ownership + alokasi terbatas, tanpa GC |
| sandbox | managed dengan batas resource |

Profil berbeda boleh digabung hanya lewat batas modul yang jelas; aturan tipe yang boleh melintas batas harus ditulis sebelum Fase 5.

## Verifikasi
Test tidak membuktikan soundness. Gunakan suite compile-fail, sanitizer, fuzzing, dan review aturan borrow checker.
