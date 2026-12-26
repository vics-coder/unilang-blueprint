# RUNTIME_SPEC v0.1 (draft)

## Komponen
| Bagian | Isi |
|---|---|
| Core | panic handler (v0.x: panic = abort, D-05), type metadata, error support |
| Memory | allocator, reference counter, GC |
| Concurrency | thread pool, scheduler, async executor, actor |
| Platform | Windows, Linux, Android, iOS, Wasm |
| Opsional | reflection, dynamic loading, JIT, profiling |

## Profil
| Profil | Komponen |
|---|---|
| minimal | core |
| native | core + memory + platform |
| managed | core + GC + reflection |
| async | native + scheduler |
| game | native + memory pool + job system |
| ai | native + tensor/GPU |
| web | runtime Wasm atau browser host |
| embedded | minimal atau freestanding |

## Syarat
Allocator thread-safe, batas memori dapat dikonfigurasi, inisialisasi eksplisit, executor dapat diganti, embedded tanpa OS dan heap wajib.

## Concurrency (Fase 5)
- **Structured:** task hidup di dalam scope; scope menunggu atau membatalkan semua anaknya. API `spawn` harus terikat scope (desain sintaks belum ada).
- **Actor:** state terisolasi, komunikasi lewat message (D-20).
- **Shared memory:** thread, atomic, sync primitive.
- **`parallel for`:** hanya diterima bila aturan akses data menjamin bebas race; tidak menjamin speedup.
- Lanjutan: work stealing, parallel iterator, SIMD, GPU dispatch, distributed task.
