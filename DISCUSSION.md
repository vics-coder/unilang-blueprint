# DISCUSSION: Keputusan dan Pertanyaan Terbuka

Status: **Usulan** (ada rekomendasi, menunggu persetujuan) · **Terbuka** (belum ada rekomendasi) · **Diterima** · **Ditolak**.

## Diterima (dari spesifikasi awal)
Static strong typing · ownership-first hybrid memory · HIR → MIR → typed SSA · compiler ditulis dalam Rust · LLVM untuk native · C ABI sebagai fondasi FFI · runtime tidak wajib.

## Pemblokir Fase 1

### D-01 Urutan roadmap — Diterima
Spesifikasi awal menaruh ownership (Fase 4) setelah native compiler (Fase 3), sehingga tipe heap di Fase 3 tidak punya aturan pembebasan. Actor, closure, dan `comptime` juga tidak masuk fase mana pun.
**Keputusan (2026-12-26):** Diterima dengan tambahan. Tambah Fase 0; irisan vertikal end-to-end di Fase 1; move/drop dan `extern "C"` minimal maju ke Fase 3; closure di Fase 2; actor di Fase 5. Aturan capture closure: sampai Fase 4 closure hanya menangkap nilai Copy non-reference by value; capture by-move mulai Fase 3 (bersama move/drop); capture by-borrow mulai Fase 4 (bersama borrow checker). *Interpretasi zai: larangan "sampai Fase 4" menyangkut capture berbasis reference; baseline Copy-by-value berlaku Fase 1–2 — koreksi bila salah.*

### D-02 Akhir statement — Diterima
Spesifikasi tidak menyebutkannya.
**Keputusan (2026-12-26):** newline atau `;` mengakhiri statement; aturan rinci di SYNTAX.md.

### D-03 `use` vs `import` — Diterima
Keduanya dipakai.
**Keputusan (2026-12-26):** `import` saja; `use` dihapus dari spesifikasi dan contoh.

### D-04 `Int` dan default literal — Diterima
`Int` dipakai di contoh tetapi tidak ada di daftar primitif.
**Keputusan (2026-12-26):** revisi dari rekomendasi. `Int` = alias `Int32`. Tipe literal numerik diambil dari **expected type**; `Int32`/`Float64` hanya fallback tanpa konteks. Rentang diperiksa type checker terhadap tipe akhir literal, termasuk literal negatif. Berlaku sejak Fase 1. Tidak ada konversi implisit antar variabel.

### D-05 Semantik runtime — Diterima
Belum didefinisikan, padahal semua backend harus sama.
**Keputusan (2026-12-26):** overflow dan bagi nol → panic di semua mode; operasi wrapping lewat method eksplisit; evaluasi kiri ke kanan; panic = abort di v0.x.

### D-06 Assignment — Diterima
Grammar awal menjadikannya expression dan tidak punya `+=`/`-=` yang dipakai contoh.
**Keputusan (2026-12-26):** assignment adalah statement, dengan compound assignment (`+=`, `-=`, dan sejenisnya untuk operator aritmetika).

### D-07 Struct literal dan pattern nama polos — Diterima
**Keputusan (2026-12-26):** `Player { name: n, health: 100 }`; dilarang tanpa kurung di kepala `if`/`while`/`for`/`match`. Nama polos di pattern = variant bila cocok dengan tipe yang dicocokkan, selain itu binding (lint bila berhuruf kapital).

### D-08 Backend irisan vertikal — Diterima
**Keputusan (2026-12-26):** hasilkan LLVM IR teks lalu panggil clang; versi mayor clang dipin di CI dan didokumentasikan (risiko kupling versi teks LLVM IR); jalur ini diganti backend LLVM asli di Fase 3.

### D-09 Host pengembangan — Diterima
Desktop saja, atau Android/Termux juga harus bisa membangun compiler? Ini memengaruhi pilihan dependency (terutama binding LLVM).
**Keputusan (2026-12-26):** host utama dan CI = desktop dan GitHub Actions. Membangun compiler di Android/Termux selama Fase 0–2: best-effort, tidak wajib, tidak dijadikan gerbang CI; implikasinya dependency native berat (binding LLVM) dihindari selama Fase 0–2 (konsisten D-08). Ditinjau ulang sebelum Fase 3. *Interpretasi zai: "github workspace" dibaca sebagai GitHub Actions; koreksi bila maksudnya lain (mis. Codespaces).*

## Sebelum Fase 2

### D-10 Generic call ambigu — Usulan
`json.parse<List<Player>>(data)` bentrok dengan operator `<`.
**Rekomendasi:** tanpa type argument eksplisit di call; pakai expected type: `let p: List<Player> = json.parse(data)?`. Tambah `::<T>` hanya bila terbukti perlu.

### D-11 Union type `A | B` — Usulan
Tumpang tindih dengan enum dan memperumit inference. **Rekomendasi:** tunda; pakai enum.

### D-12 Inference — Usulan
**Rekomendasi:** bidirectional, lokal per fungsi; parameter dan return type fungsi wajib eksplisit (`-> Unit` boleh dihilangkan).

### D-13 Konversi error pada `?` — Usulan
`IOError` ke `Error` belum punya mekanisme. **Rekomendasi:** trait `From<E>`.

### D-14 `class` — Usulan
"Reference semantics" belum menyebut siapa pemiliknya (unik, RC, atau GC).
**Rekomendasi:** tunda `class` ke Fase 5; Fase 1–4 cukup `struct` + trait.

## Sebelum Fase 3

### D-25 Referensi sebelum borrow checker — Diterima
Ditambahkan pemilik 2026-12-26. Sampai borrow checker ada (Fase 4), `&` dan `&mut` hanya boleh di parameter fungsi; tidak boleh disimpan (variabel/field) atau dikembalikan. Dalam satu panggilan: variabel yang dipinjam `&mut` tidak boleh dipakai sebagai argumen lain, dan variabel yang dipinjam `&` tidak boleh dipindah (move) atau dipinjam `&mut`.
**Status:** Diterima. Didaftarkan sebagai pemblokir Fase 3 di FASE.md.

### D-15 Move — Usulan
Contoh awal `Renderer.new(texture)` lalu `texture.move()` adalah use-after-move bila pass-by-value memindahkan.
**Rekomendasi:** move implisit untuk tipe non-`Copy`; tidak ada `.move()`; salinan lewat `.clone()`.

### D-16 Bentuk phi di TIR — Usulan
**Rekomendasi:** block parameters, bukan `phi` tanpa label predecessor.

### D-17 `core` vs `alloc` — Usulan
`String` dan koleksi di layer Core butuh heap, padahal embedded boleh tanpa allocator.
**Rekomendasi:** `core` tanpa heap; `alloc` terpisah.

## Sebelum Fase 5

### D-18 `await` vs `?` — Usulan
`await f()?` bisa menerapkan `?` ke future. **Rekomendasi:** diparse `(await f())?`.

### D-19 Arti ganda `@memory` — Usulan
Dipakai untuk strategi tipe (`gc`) dan profil (`embedded`).
**Rekomendasi:** `@memory(...)` hanya strategi tipe; profil hanya di `uni.toml`.

### D-20 Semantik actor — Terbuka
Apakah panggilan dari luar wajib `await`? Reentrancy? Aturan kirim antar-thread (setara `Send`/`Sync`)?

### D-21 GC vs borrowing — Terbuka
Bagaimana `&mut` eksklusif dijamin pada objek GC/RC yang dibagi?

## Lain-lain

### D-22 `#if` vs `@target` — Usulan
Dua mekanisme conditional compilation. **Rekomendasi:** `@target(...)` pada deklarasi saja.

### D-23 JIT, macro, `comptime` penuh — Terbuka
Disebut di spesifikasi, belum punya fase.

### D-24 Nama final, lisensi, ekstensi `.ul` — Terbuka
Cek ketersediaan nama sebelum publikasi.

## Catatan review grammar (F0-03, zai, 2026-12-26)
Review `examples/fase1/fib.ul` dan `sum.ul` terhadap SYNTAX.md. Hasil: kedua contoh **sesuai grammar** pada semua produksi yang dipakai (fn/params/`->`, `if`, `while`, `return`, `var` + assignment, `+=`, operator aritmetika/perbandingan, call, komentar, aturan newline). Verifikasi leksikal mekanis: 84 token, 0 error (skrip review di luar repo). Temuan minor berikut **bukan keputusan** — menunggu arahan pemilik bila perlu:
1. `float_lit` menuntut bagian fraksional, jadi `1e5` bukan literal float. Subset Fase 1 memuat `Float64`; perlu diputuskan: larang `1e5` (wajib `1.0e5`) atau perluas produksi.
2. Aturan newline tidak mengabaikan newline antara kondisi dan `{`, jadi gaya K&R (`while i <= 99 {`) wajib untuk `if`/`while`/`for`/`match`. Sebaiknya ditegaskan eksplisit di SYNTAX.md.
3. Literal besar tanpa konteks (mis. `var x = 5000000000`) jatuh ke fallback `Int32` dan menjadi range error per D-04 — wajar, tapi butuh diagnostic yang menjelaskan expected type (masuk rancangan kode F0-05).
4. `print` adalah intrinsic prelude, bukan produksi grammar; penanganannya di name resolution (F1-05), bukan parser.

## Catatan verifikasi F0-99 (zai, 2026-12-26)
Exit criteria Fase 0: (1) "tidak ada keputusan pemblokir Fase 1 yang belum Diterima" — **terpenuhi** (D-01..D-09 semuanya Diterima; parser status ulctx mengonfirmasi). (2) "CI hijau pada workspace kosong" — **terpenuhi secara setara lokal, belum klaim hijau di GitHub**: workflow `.github/workflows/ci.yml` belum pernah dieksekusi karena repo belum memiliki remote/push; yang terverifikasi adalah keempat perintah yang identik dijalankan lokal (cargo 1.101.0): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (6 passed), `cargo build` — semuanya lulus, plus `ulctx verify` = docs+fmt+clippy+test OK. Klaim "CI hijau" sebenarnya menunggu push pertama ke GitHub; pemilik tinggal melihat run pertama setelah repo di-push.

## Template
```text
### D-NN Judul — Status
Konteks:
Opsi:
Rekomendasi / keputusan:
Tanggal:
```
