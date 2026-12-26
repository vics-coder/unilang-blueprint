# TARGETS

| Platform | Backend | Output |
|---|---|---|
| Windows x64 | LLVM / Cranelift | EXE, DLL |
| Linux x64 | LLVM / Cranelift | ELF, SO |
| macOS ARM64 | LLVM | Mach-O, dylib |
| Android ARM64 | LLVM | ELF, SO, integrasi APK |
| iOS ARM64 | LLVM | Mach-O, framework |
| Web | Wasm | WASM |
| Server | native / VM | executable, service |
| ARM Cortex-M | embedded | ELF/BIN firmware |
| GPU | SPIR-V | shader/kernel |

Target pertama = host pengembangan (D-09). Sisanya Fase 6 dan 8.

## Host pengembangan dan CI (D-09)
Host utama pengembangan: desktop. CI: GitHub Actions. Membangun compiler di Android/Termux selama Fase 0–2: best-effort, tidak wajib, tidak dijadikan gerbang CI; dependency native berat (binding LLVM) dihindari selama Fase 0–2. Keputusan ditinjau ulang sebelum Fase 3.

## Jalur Fase 1 (D-08)
Irisan vertikal Fase 1 menghasilkan **LLVM IR teks** (`.ll`) lalu memanggil `clang` untuk kompilasi/linking; tanpa binding LLVM. Versi **mayor** clang dipin di CI dan didokumentasikan di workflow; teks LLVM IR sensitif versi, jadi backend Fase 1 tidak boleh memakai fitur di luar versi pin. Jalur ini diganti backend LLVM native di Fase 3.

## Aturan
- Tidak semua program jalan di semua target; capability dicek saat compile.
- API khusus platform berada di modul ber-`@target(...)` (D-22).
- Kondisi target diselesaikan sebelum code generation.
- LLVM dan Cranelift adalah kandidat, bukan dua dependency wajib.

## Mode compiler
debug · release · size · fast-build · profile · realtime · freestanding · wasm
