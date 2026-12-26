# STANDARD_LIBRARY v0.1 (draft)

| Layer | Isi | Butuh |
|---|---|---|
| core | primitif, `Option`, `Result`, iterator, interface memori, math dasar | tanpa OS dan heap (D-17) |
| alloc | `String`, `List`, `Map`, `Set` | allocator |
| system | fs, process, network, thread, sync, env | OS |
| application | HTTP, JSON, database, serialization, crypto, compression | system |
| specialized | graphics, audio, video, image, tensor, GPU, physics, embedded | per target |

Dependency hanya boleh mengarah ke layer di bawahnya.

## Domain
- **Graphics/game:** vector, matrix, quaternion, transform, texture, shader, render graph, ECS, physics, audio, asset pipeline. Abstraksi di atas Vulkan, Direct3D, Metal, WebGPU.
- **AI/scientific:** tensor, autodiff, GPU compute, inference, quantization, SIMD, kontrol presisi, interface BLAS. Sebagian besar berupa paket, bukan bagian compiler.
- **Embedded:** interrupt, MMIO, volatile, static allocation, HAL, linker script, cross-compile, RTOS opsional.

Kriptografi memakai binding library yang sudah teraudit, bukan implementasi sendiri.
