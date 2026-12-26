# ARCHITECTURE

## Pipeline
```mermaid
flowchart TD
    A[Source .ul] --> B[Lexer] --> C[Parser] --> D[AST]
    D --> E[Name Resolution] --> F[Type and Trait Check]
    F --> H[HIR] --> M[MIR]
    M --> O[Ownership / Borrow Check]
    O --> T[TIR typed SSA] --> P[Optimizer]
    P --> N[Native: LLVM / Cranelift]
    P --> W[Wasm]
    P --> V[VM bytecode]
    P --> G[GPU: SPIR-V]
```
Borrow check berjalan **di atas MIR** karena membutuhkan control flow.

## Komponen
| Modul | Input → Output | Tidak boleh bergantung pada |
|---|---|---|
| diagnostics | span, kode → pesan | modul lain |
| lexer | teks → token | parser, backend |
| parser | token → AST | semantic, backend |
| resolver | AST → simbol | backend |
| typeck | AST + simbol → AST bertipe | runtime, backend |
| hir / mir | representasi → representasi | backend |
| borrowck | MIR → diagnostic | backend |
| tir | MIR → SSA terverifikasi | LLVM |
| backend-* | TIR → artifact | frontend |
| driver | orkestrasi CLI | — |

Frontend menentukan makna program. Ganti target CPU tidak boleh mengubah makna.

## Layout repo

### Awal (Fase 1): sedikit crate
```text
unilang/
├── Cargo.toml
├── compiler/
│   ├── diagnostics/
│   ├── syntax/        # lexer, parser, ast
│   ├── semantic/      # resolver, typeck
│   ├── codegen-ll/    # sementara, diganti di Fase 3
│   └── driver/        # ulc
├── tests/{run-pass,compile-fail,parse}/
├── examples/
└── docs/spec/
```

### Target (dipecah saat dibutuhkan)
```text
compiler/{lexer,parser,ast,semantic,type-system,borrow-checker,hir,mir,tir,optimizer,driver}
backends/{llvm,cranelift,wasm,vm,gpu,embedded}
runtime/{core,memory,gc,async,scheduler,platform}
std/{core,alloc,collections,io,network,math,graphics,tensor,embedded,...}
tools/{package-manager,formatter,linter,debugger,language-server}
```

## Diagnostics
Setiap error: kode stabil (`UL0001`), severity, span utama, pesan, saran bila ada.
Rentang: `UL00xx` leksikal/sintaks, `UL01xx` nama, `UL02xx` tipe, `UL03xx` ownership, `UL04xx` target/FFI, `UL90xx` kapabilitas compiler. Daftar kode awal: [DIAGNOSTICS](docs/spec/DIAGNOSTICS.md).

## Artifact
| File | Isi |
|---|---|
| `.ul` | source |
| `.ast.json` | dump debug (bukan IR utama) |
| `.hir`, `.mir`, `.tir` | dump teks IR |
| `.ll`, `.o`, `.wasm` | keluaran backend |

## Incremental compilation (Fase 7)
Cache per modul. Kunci cache mencakup versi compiler, target, flags, versi dependency, build config, dan hash source.

## Runtime
Modular dan opsional. Lihat [RUNTIME_SPEC](docs/spec/RUNTIME_SPEC.md). Embedded harus bisa dibangun tanpa OS dan heap.

## Referensi teknologi
- LLVM: https://llvm.org/docs/
- Cranelift: https://cranelift.dev/
- WebAssembly: https://webassembly.org/
- SPIR-V: https://github.khronos.org/SPIRV-Registry/
- Rust: https://doc.rust-lang.org/
