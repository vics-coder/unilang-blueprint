# SECURITY

Keamanan bagian dari desain. Memory safety **tidak** otomatis membuat aplikasi aman.

| Fitur | Tujuan | Fase |
|---|---|---|
| Type safety | tolak operasi tipe invalid | 2 |
| Bounds checking | cegah akses di luar batas | 3 |
| Memory safety | cegah memory corruption | 4 |
| Safe FFI boundary | batasi risiko native | 3, 7 |
| Dependency verification | kurangi risiko supply chain | 7 |
| Reproducible build | hasil bisa diaudit | 7 |
| Capability-based access, sandbox | kontrol resource | belum dirinci |
| Secure random | kebutuhan kripto | 7 |
| Diagnostic | error yang bisa ditindaklanjuti | 1 |

## Kebijakan
- `unsafe` minimal, beralasan, dan direview.
- Compiler memperlakukan source dan artifact cache sebagai input tak tepercaya.
- Sandboxed execution tidak boleh diklaim sebelum ada threat model tertulis.
