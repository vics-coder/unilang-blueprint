# IR_SPEC v0.1 (draft)

| Lapisan | Isi |
|---|---|
| HIR | dekat source: tipe, generic, hasil trait resolution, pattern, modul |
| MIR | basic block, control flow eksplisit, move/borrow/drop, error propagation, lowering async ke state machine |
| TIR | typed SSA, input optimizer dan backend |

## TIR teks (block parameters, D-16)
```text
fn pick(x: i32) -> i32 {
entry:
    v0 = gt x, 10
    branch v0, then, else
then:
    v1 = add x, 1
    jump merge(v1)
else:
    v2 = sub x, 1
    jump merge(v2)
merge(v3: i32):
    return v3
}
```

## Instruksi
| Kategori | Instruksi |
|---|---|
| Aritmetika | add sub mul div rem neg |
| Bit | and or xor not shl shr |
| Perbandingan | eq ne lt le gt ge |
| Memori | alloc load store free |
| Ownership | move borrow drop |
| Kontrol | branch jump switch return unreachable |
| Fungsi | call invoke |
| Tipe | cast bitcast typecheck |
| Atomic | atomic_load atomic_store cmpxchg |
| Vector | vector_add shuffle reduce |
| GPU | dispatch barrier workgroup |

Signedness berasal dari tipe operand. Operasi checked (overflow → panic, D-05) dan wrapping harus berbeda instruksi/flag.

Async diturunkan **di MIR**; `await/suspend/resume` tidak masuk TIR.

## Invariant (diperiksa verifier)
1. Semua operand bertipe.
2. Setiap block punya tepat satu terminator.
3. Setiap SSA value didefinisikan sekali dan mendominasi pemakaiannya.
4. Argumen jump cocok dengan block parameter.
5. Operasi memori membawa metadata aliasing.
6. Ownership sudah diverifikasi sebelum TIR.

Optimizer dan backend tidak boleh mengubah perilaku observable.

## GPU
Hanya subset TIR terbatas (tanpa alokasi heap, rekursi). SPIR-V butuh structured control flow, jadi perlu pass strukturisasi.

## Optimisasi (bertahap)
Constant folding/propagation, DCE, CSE, inlining, loop opt, vectorization, escape analysis, devirtualization, SROA, LTO, PGO.

## Serialisasi
Binary internal + teks untuk debug. JSON AST hanya untuk debugging.
