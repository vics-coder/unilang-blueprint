# CHANGELOG

<!-- Dibuat oleh tools/ulctx.py. Jangan diedit. 50 perubahan terbaru; sisanya: ulctx.py log -->

## README: status Fase 1 selesai
- Waktu: 2026-12-26 16:18 Z
- Task: F1-99 · Agent: zai
- Deskripsi: README diperbarui: Fase 1 (irisan vertikal) selesai, ulc check/build menghasilkan binary native dari subset Fase 1 via LLVM IR teks + clang (D-08). Bagian dari verifikasi exit criteria F1-99.
- File:
  - M `README.md` (+1 −1)

## Test runner konformance dan fuzz lexer/parser (F1-09)
- Waktu: 2026-12-26 16:17 Z
- Task: F1-09 · Agent: zai
- Deskripsi: Korpus tests/ per CONFORMANCE_TESTS.md: tests/parse (simple.ul + simple.ast snapshot), tests/run-pass 4 file dengan header // expect: (arith, bool, int64, while), tests/compile-fail 5 file dengan header // error: KODE @ baris (UL0206, UL0100, UL0204, UL0201, UL0013). Runner driver/tests/suite.rs: parse snapshot persis; compile-fail wajib ditolak dengan kode DAN baris span cocok; run-pass analisis wajib bersih dan eksekusi via clang dibandingkan expect per baris (eksekusi dilewati dengan pemberitahuan bila clang absen - analisis tetap divalidasi). Fuzz syntax/tests/fuzz.rs tanpa dependensi: xorshift64 deterministik; 3000 iterasi string acak dari alfabet kaya (semua tanda baca, unicode, escape) + 2000 iterasi token soup + kasus regressi (string tak tertutup, komentar terbuka, kurung tak seimbang, unicode); invarian: token berakhir Eof, parser tidak panik, dump AST bisa dibuat bila parser mengaku bersih. Suite menemukan bug nyata saat penulisan: header expect int64 saya salah hitung aritmetika (runtime benar) dan kasus 0 - x (literal kiri) mengungkap celah propagasi D-04 arah terbalik yang diperbaiki di typeck (literal integer kiri mengikuti tipe operand kanan untuk operator numerik/bit/shift/pembanding).
- File:
  - A `compiler/driver/tests/suite.rs` (+233 −0)
  - M `compiler/semantic/src/typeck.rs` (+23 −8)
  - A `compiler/syntax/tests/fuzz.rs` (+237 −0)
  - A `tests/compile-fail/bad-cond.ul` (+4 −0)
  - A `tests/compile-fail/immutable.ul` (+5 −0)
  - A `tests/compile-fail/not-found.ul` (+4 −0)
  - A `tests/compile-fail/overflow-literal.ul` (+4 −0)
  - A `tests/compile-fail/struct-lit-head.ul` (+4 −0)
  - A `tests/parse/simple.ast` (+16 −0)
  - A `tests/parse/simple.ul` (+9 −0)
  - A `tests/run-pass/arith.ul` (+8 −0)
  - A `tests/run-pass/bool.ul` (+6 −0)
  - A `tests/run-pass/int64.ul` (+7 −0)
  - A `tests/run-pass/while.ul` (+10 −0)

## Bersihkan artifact fib.ll dari commit
- Waktu: 2026-12-26 16:13 Z
- Task: F1-08 · Agent: zai
- Deskripsi: fib.ll adalah hasil uji manual build (artifact, bukan source); dihapus dari repo, pattern *.ll di compiler/driver/ masuk .gitignore agar tidak terulang. Artifact .ll yang benar tetap dihasilkan di sebelah output build.
- File:
  - M `.gitignore` (+1 −0)
  - D `compiler/driver/fib.ll` (+0 −71)

## CLI ulc check dan build (F1-08)
- Waktu: 2026-12-26 16:13 Z
- Task: F1-08 · Agent: zai
- Deskripsi: driver kini menjalankan pipeline penuh:  menjalankan lexer/parser/resolusi/type check lalu merender semua diagnostic berkode-ber-span ke stderr (exit 0/1);  melanjutkan ke emit .ll, menyimpan .ll pendamping output (artifact per ARCHITECTURE), memanggil clang (D-08: pencarian env UL_CLANG_BIN lalu clang-19/clang) dan menghasilkan binary. Kode UL90xx baru dicatat dulu di DIAGNOSTICS.md sebelum dipakai: UL9002 tool eksternal tidak ditemukan, UL9003 tool eksternal gagal, UL9004 file tidak bisa dibaca. Pemakaian salah tetap exit 2. CI: langkah instalasi clang-19 opsional (continue-on-error) dengan env UL_CLANG_BIN; test eksekusi melewati dirinya bila clang absen. 10 test CLI: check valid/invalid (UL0206 ber-span), file hilang UL9004, build invalid sebelum clang, build tanpa clang UL9002, build fib lalu eksekusi 55 + artifact .ll.
- File:
  - M `.github/workflows/ci.yml` (+8 −0)
  - M `Cargo.lock` (+6 −0)
  - M `compiler/diagnostics/src/codes.rs` (+6 −0)
  - M `compiler/driver/Cargo.toml` (+7 −0)
  - A `compiler/driver/fib.ll` (+71 −0)
  - M `compiler/driver/src/main.rs` (+44 −22)
  - A `compiler/driver/src/pipeline.rs` (+177 −0)
  - M `compiler/driver/tests/cli.rs` (+120 −19)
  - M `docs/spec/DIAGNOSTICS.md` (+3 −0)

## Emit LLVM IR teks dengan cek D-05 dan short-circuit (F1-07)
- Waktu: 2026-12-26 16:11 Z
- Task: F1-07 · Agent: zai
- Deskripsi: codegen-ll kini menghasilkan .ll utuh dari AST bertipe: alloca semua lokal di entry, load/store nilai, block eksplisit untuk if/while, phi untuk nilai if-else dan &&/|| short-circuit (LANGUAGE_SPEC). D-05 di semua mode: add/sub/mul/neg lewat llvm.s*.with.overflow + cabang panic; div/rem cek nol dan MIN/-1; shift cek lebar; semua panic -> printf pesan lalu abort() (panic=abort v0.x). print intrinsic: %d, %ld, %s (select true/false). Literal negatif dilipat jadi konstanta; tipe literal dari lit_tys checker (D-04). Wrapper @main memanggil @ul_main. Perbaikan desain saat test: tipe operand kiri kini menjadi expected operand kanan untuk semua operator numerik/bit/shift (D-04) sehingga a:Int64 << 2 sah; test temp file pakai nomor atomik (race paralel); Ty::is_int/is_num dipublikasikan. Test integrasi: struktur IR, phi short-circuit, fib=55, sum=2500, overflow/bagi-nol/shift-lebar panik abort, print bool/int64/negatif, if-else phi, rekursi; test eksekusi menskip dirinya dengan pemberitahuan bila clang tidak ada (UL_CLANG_BIN/PATH) - tidak mengklaim lulus tanpa clang. clang 19.1.7 (pin mayor D-08) dipasang di sandbox via apt-get download + dpkg -x tanpa root; contoh llgen untuk dump .ll.
- File:
  - M `Cargo.lock` (+5 −0)
  - M `compiler/codegen-ll/Cargo.toml` (+6 −0)
  - A `compiler/codegen-ll/examples/llgen.rs` (+27 −0)
  - M `compiler/codegen-ll/src/lib.rs` (+877 −6)
  - A `compiler/codegen-ll/tests/emit.rs` (+198 −0)
  - M `compiler/semantic/src/typeck.rs` (+11 −12)

## Type checker dasar (F1-06)
- Waktu: 2026-12-26 16:00 Z
- Task: F1-06 · Agent: zai
- Deskripsi: typeck.rs di unilang-semantic: Ty subset F1 (I32/I64/F64/Bool/Unit/Error), dua pass (tabel signature lalu badan per fungsi unik selaras slots resolusi). D-04 eksak: tipe literal dari expected type (aritmetika/bit merambatkan expected ke operand; RHS binding/compound dan argumen call dari anotasi/param; pembanding mewarisi tipe operand lain; return dari tipe balikan), fallback Int32/Float64 tanpa konteks, rentang dicek terhadap tipe akhir termasuk literal negatif hasil lipatan unary minus (batas I32/I64 min/max), literal int dengan expected Float64 diterima. D-06: assignment statement dengan LHS harus variabel var (UL0206 untuk let/bukan place) dan compound memakai aturan operator. D-25: & / &mut di ekspresi UL0301; parameter referensi (prefix atau tipe-level) di luar subset F1 UL9001. Return path dasar UL0205 (badan non-Unit wajib return terakhir atau tail bertipe). Kondisi if/while wajib Bool UL0204; print hanya Int32/Int64/Bool dan 1 argumen (UL0207); main wajib ada tanpa param/ret; fitur F2+ -> UL9001. Output Checked: sigs, fns dengan local_tys (id resolusi) dan lit_tys (offset span) untuk codegen F1-07. Bug diperbaiki saat test: env.locals ter-truncate sebelum disalin (local_tys kosong) dan deteksi ref-param prefix. 17 test typeck baru.
- File:
  - A `compiler/semantic/examples/checkgen.rs` (+21 −0)
  - M `compiler/semantic/src/lib.rs` (+5 −2)
  - M `compiler/semantic/src/resolve.rs` (+4 −0)
  - A `compiler/semantic/src/typeck.rs` (+842 −0)
  - A `compiler/semantic/tests/typeck.rs` (+243 −0)

## Name resolution dan scope (F1-05)
- Waktu: 2026-12-26 15:52 Z
- Task: F1-05 · Agent: zai
- Deskripsi: Crate unilang-semantic kini berisi resolve.rs: resolusi dua pass (pass 1 tabel fungsi tingkat atas sehingga rekursi dan panggilan maju legal; pass 2 jalan badan dengan tumpukan scope). Aturan: binding duplikat dalam scope yang sama UL0101; nama tidak ditemukan UL0100 (pesan beda untuk callee); fungsi tingkat atas duplikat UL0101 dan badannya dilewati agar tidak mendiagnosis ganda; shadowing scope luar diizinkan; RHS binding diresolusi sebelum nama masuk scope (let x = x + 1 memakai x luar). print dikenali sebagai intrinsic prelude. Output: Resolved { fns: Vec<FnResolved> selaras item unik, refs: peta offset-span ident -> Sym (Local id+mutable / Fn index / IntrinsicPrint) } untuk dipakai type checker F1-06. Mutable var/let dilampirkan pada simbol (dibutuhkan UL0206). SourceMap dan DiagnosticEngine kini Clone+Debug agar tiap fase punya engine sendiri. 11 test resolusi.
- File:
  - M `Cargo.lock` (+4 −0)
  - M `compiler/diagnostics/src/engine.rs` (+1 −0)
  - M `compiler/diagnostics/src/source_map.rs` (+1 −0)
  - M `compiler/semantic/Cargo.toml` (+5 −0)
  - M `compiler/semantic/src/lib.rs` (+6 −3)
  - A `compiler/semantic/src/resolve.rs` (+366 −0)
  - A `compiler/semantic/tests/resolve.rs` (+159 −0)

## Perbaiki doc list lib.rs syntax
- Waktu: 2026-12-26 15:49 Z
- Task: F1-04 · Agent: zai
- Deskripsi: clippy doc-lazy-continuation pada lib.rs crate syntax setelah penambahan modul dump; tambah baris kosong komentar doc. Tidak ada perubahan perilaku.
- File:
  - M `compiler/syntax/src/lib.rs` (+1 −0)

## AST dump untuk snapshot test (F1-04)
- Waktu: 2026-12-26 15:49 Z
- Task: F1-04 · Agent: zai
- Deskripsi: dump.rs: dump teks AST deterministik satu node per baris dengan span line:col 1-based agar snapshot sekaligus mengunci posisi; operator diutip (op="==") agar tidak ambigu; contoh CLI compiler/syntax/examples/dumpgen.rs untuk meregenerasi snapshot manual. Snapshot test tests/dump.rs untuk examples/fase1/fib.ul dan sum.ul: dump aktual disematkan sebagai expected dan dicek persis; instruksi pembaruan eksplisit di doc test (tidak ada auto-snapshot).
- File:
  - A `compiler/syntax/examples/dumpgen.rs` (+22 −0)
  - A `compiler/syntax/src/dump.rs` (+315 −0)
  - M `compiler/syntax/src/lib.rs` (+5 −3)
  - A `compiler/syntax/tests/dump.rs` (+98 −0)

## Parser recursive descent + Pratt dan AST subset F1 (F1-03)
- Waktu: 2026-12-26 15:47 Z
- Task: F1-03 · Agent: zai
- Deskripsi: parser.rs: recursive descent dengan precedence climbing untuk biner sesuai tabel SYNTAX.md (or/and/equality/comparison/bit/bitxor/bitand/shift/term/factor/cast), equality dan comparison non-asosiatif (antai -> UL0010 dengan perataan kiri untuk recovery); unary - ! ~ & &mut; postfix call/method/field/index/?; primary literal/ident/struct_lit/if/match/block/unit. Kepala kondisi if/while memakai cond_depth: struct literal tidak diparse sehingga { selalu awal block (D-07), heuristik ident-colon menghasilkan UL0013, newline sebelum { menghasilkan UL0012 (temuan F0-03). Konstruk di luar subset F1 (struct/enum/trait/impl/const/module/import/extern/generic/self/as/await/?/match/for/loop/array) menghasilkan UL9001 + node Unsupported atau dilewati seimbang. Error recovery: sync_stmt/sync_item/skip_balanced/skip_construct dengan jaminan progres; bug infinite loop di sync_item (berhenti di keyword pemicu sendiri) ditemukan lewat SIGKILL OOM saat test dan diperbaiki dengan maju melewati keyword dulu. ast.rs: AST subset F1 lengkap dengan span di tiap node (Ident/Param/FnDecl/Block/Stmt/Expr/Lit/TypeRef/ParamRef), tail expression block, gula fn = expr. 16 test parser baru: kedua contoh fase1 utuh, recovery, D-07, K&R, UL9001, precedence, span, param &/&mut (D-25), else-if, call.
- File:
  - A `compiler/syntax/src/ast.rs` (+406 −0)
  - M `compiler/syntax/src/lib.rs` (+4 −0)
  - A `compiler/syntax/src/parser.rs` (+1284 −0)
  - M `compiler/syntax/tests/lexer.rs` (+4 −0)
  - A `compiler/syntax/tests/parser.rs` (+389 −0)

## Lexer dengan aturan newline D-02 (F1-02)
- Waktu: 2026-12-26 15:34 Z
- Task: F1-02 · Agent: zai
- Deskripsi: Crate unilang-syntax: token.rs (Kw 30 keyword, Punct 26 tanda baca termasuk compound assign D-06 dan ??/->/=>, TokKind Ident/Int/Float/Str/Nl/Eof, Token ber-span) dan lexer.rs. Aturan newline D-02 diimplementasi eksak: newline = terminator (Nl) kecuali di dalam ()/[] (depth counter saturating), baris berakhir dengan operator biner/koma/dot/=, atau baris berikutnya diawali . / else (pending_nl diputuskan saat token berikutnya diketahui). Titik koma menjadi Nl. Newline pending di akhir file tetap di-emit sebagai terminator statement terakhir. Komentar // dan /* */ bersarang (UL0003 bila tak tertutup), string dengan escape n t r 0 \ " (UL0002/UL0004), int_lit dengan underscore, float_lit wajib fraksional (1e5 lex jadi Int + Ident sesuai grammar dan catatan review F0-03), kata cadangan ditolak (UL0010 dengan pesan jelas), karakter asing UL0001 dengan recovery. Tanpa panic pada input apa pun: saturating arithmetic, char_at aman batas UTF-8, salinan byte agar bebas borrow. Dep path internal ke unilang-diagnostics untuk diagnostic berkode. 15 test integrasi mencakup kasus positif dan negatif tiap aturan.
- File:
  - M `Cargo.lock` (+3 −0)
  - M `compiler/syntax/Cargo.toml` (+4 −0)
  - A `compiler/syntax/src/lexer.rs` (+505 −0)
  - M `compiler/syntax/src/lib.rs` (+6 −0)
  - A `compiler/syntax/src/token.rs` (+187 −0)
  - A `compiler/syntax/tests/lexer.rs` (+199 −0)

## Source map, span, dan diagnostic engine (F1-01)
- Waktu: 2026-12-26 15:29 Z
- Task: F1-01 · Agent: zai
- Deskripsi: Crate unilang-diagnostics diisi sesuai ARCHITECTURE (tanpa bergantung modul lain): Span setengah-terbuka byte-offset dengan merge; LineCol 1-based ber-Ord; SourceMap dengan indeks awal baris, line_col berbasis partition_point + kolom karakter, line_text menormalkan CRLF, span_text aman batas UTF-8, caret_width dipotong ke baris pertama span; Severity error/warning/lint; Diagnostic dengan kode numerik stabil + span wajib (aturan AGENT.md: diagnostic berkode dan ber-span) + catatan/bantuan; DiagnosticEngine emit, has_errors (hanya error yang memengaruhi), render persis format DIAGNOSTICS.md (header severity[kode], --> file:baris:kolom, gutter minimal 2, caret, = catatan/= bantuan), render_all urut posisi. Modul codes.rs memuat konstanta semua kode DIAGNOSTICS.md (UL00xx..UL90xx) + format_code. Semua jalur input aman dari panic (clamp/saturating, tanpa unwrap/expect). 10 test integrasi: posisi, clamp u32::MAX, CRLF, caret nol-lebar, render cocok contoh spesifikasi, span multi-baris, has_errors, urutan render, format kode, span terbalik.
- File:
  - A `compiler/diagnostics/src/codes.rs` (+96 −0)
  - A `compiler/diagnostics/src/diagnostic.rs` (+86 −0)
  - A `compiler/diagnostics/src/engine.rs` (+95 −0)
  - M `compiler/diagnostics/src/lib.rs` (+16 −5)
  - A `compiler/diagnostics/src/source_map.rs` (+109 −0)
  - A `compiler/diagnostics/src/span.rs` (+42 −0)
  - A `compiler/diagnostics/tests/diagnostics.rs` (+137 −0)

## Catatan verifikasi exit criteria Fase 0
- Waktu: 2026-12-26 15:18 Z
- Task: F0-99 · Agent: zai
- Deskripsi: F0-99: kriteria 1 (tidak ada keputusan pemblokir Fase 1 yang belum Diterima) terpenuhi — D-01..D-09 semuanya Diterima. Kriteria 2 (CI hijau pada workspace kosong) terpenuhi secara setara lokal: keempat perintah identik dengan workflow CI dijalankan lokal dengan cargo 1.101.0 dan semuanya lulus; workflow GitHub Actions sendiri belum pernah dieksekusi karena repo belum punya remote — dicatat jujur, tidak diklaim hijau sampai push pertama.
- File:
  - M `DISCUSSION.md` (+3 −0)

## Kode diagnostic awal dan format header test ditetapkan
- Waktu: 2026-12-26 15:18 Z
- Task: F0-05 · Agent: zai
- Deskripsi: Dokumen baru docs/spec/DIAGNOSTICS.md: format tampilan diagnostic (severity[kode], span file:baris:kolom dengan caret, bantuan/catatan), rentang kode sesuai ARCHITECTURE (UL00xx leksikal/sintaks, UL01xx nama, UL02xx tipe, UL03xx ownership, UL04xx target/FFI) ditambah UL90xx untuk kapabilitas compiler; 25 kode awal termasuk UL0201 (literal di luar rentang, D-04), UL0012 (kondisi diakhiri newline - temuan F0-03), UL0013 (struct literal kepala kontrol alur, D-07), UL0301-UL0303 (aturan D-25, aktif F3), UL9001 (fitur belum didukung). Kode dipensiunkan bukan dipakai ulang. CONFORMANCE_TESTS.md: aturan header test diformalkan (// expect: per baris stdout berurutan; // error: KODE @ baris dengan kode wajib terdaftar; header tanpa makna = gagal runner). ARCHITECTURE.md dan README.md mendaftarkan DIAGNOSTICS. Driver ulc kini mengeluarkan error[UL9001] untuk fitur belum didukung; test CLI diperbarui.
- File:
  - M `ARCHITECTURE.md` (+1 −1)
  - M `README.md` (+1 −0)
  - M `compiler/driver/src/main.rs` (+1 −1)
  - M `compiler/driver/tests/cli.rs` (+1 −0)
  - M `docs/spec/CONFORMANCE_TESTS.md` (+13 −1)
  - A `docs/spec/DIAGNOSTICS.md` (+99 −0)

## Cargo workspace dan CI untuk Fase 0
- Waktu: 2026-12-26 15:16 Z
- Task: F0-04 · Agent: zai
- Deskripsi: Workspace Cargo dengan 5 crate sesuai layout 'Awal (Fase 1)' ARCHITECTURE.md: unilang-diagnostics, unilang-syntax, unilang-semantic, unilang-codegen-ll, unilang-driver (binary ulc). Tanpa dependency eksternal. Lint workspace: unwrap/expect/panic/todo/unimplemented ditolak (aturan keras AGENT.md: input pengguna tidak boleh membuat compiler panic; fitur belum didukung menghasilkan error), missing_docs diwarn-kan. ulc: kerangka CLI (check/build menghasilkan error exit 1 'belum didukung' sesuai aturan fitur-unsupported; salah pakai exit 2; help/version exit 0) plus 6 test integrasi CLI sebagai pasangan test sukses/gagal. CI GitHub Actions (ci.yml): fmt --check, clippy -D warnings, test, build pada stable + components; env CLANG_MAJOR=19 sebagai pin mayor clang (D-08) - dokumentasi pin di TARGETS.md dan komentar workflow; instalasi clang aktual ditambahkan saat F1-07 karena F0 tidak memanggil clang. rust-toolchain pin versi eksak ditunda sampai CI pertama jalan.
- File:
  - A `.github/workflows/ci.yml` (+29 −0)
  - A `Cargo.lock` (+23 −0)
  - A `Cargo.toml` (+33 −0)
  - A `compiler/codegen-ll/Cargo.toml` (+9 −0)
  - A `compiler/codegen-ll/src/lib.rs` (+7 −0)
  - A `compiler/diagnostics/Cargo.toml` (+9 −0)
  - A `compiler/diagnostics/src/lib.rs` (+8 −0)
  - A `compiler/driver/Cargo.toml` (+13 −0)
  - A `compiler/driver/src/main.rs` (+54 −0)
  - A `compiler/driver/tests/cli.rs` (+66 −0)
  - A `compiler/semantic/Cargo.toml` (+9 −0)
  - A `compiler/semantic/src/lib.rs` (+5 −0)
  - A `compiler/syntax/Cargo.toml` (+9 −0)
  - A `compiler/syntax/src/lib.rs` (+5 −0)

## Catatan review grammar F0-03 di DISCUSSION.md
- Waktu: 2026-12-26 15:12 Z
- Task: F0-03 · Agent: zai
- Deskripsi: Review examples/fase1/{fib,sum}.ul terhadap SYNTAX.md: semua produksi yang dipakai kedua contoh sesuai grammar (fn/params/tipe balikan, if, while, return, var, +=, operator, call, komentar, aturan NL). Verifikasi leksikal mekanis dengan skrip review di luar repo (84 token, 0 error). Empat temuan minor dicatat sebagai catatan (bukan keputusan): float_lit menuntut fraksional sehingga 1e5 tidak valid; gaya K&R terpaksa oleh aturan newline dan perlu ditegaskan; literal besar tanpa konteks menjadi range error fallback Int32 per D-04 sehingga butuh diagnostic yang jelas; print adalah intrinsic prelude, bukan produksi grammar.
- File:
  - M `DISCUSSION.md` (+7 −0)

## Terapkan keputusan D-01..D-09 + D-25 ke spesifikasi, hapus tanda usulan
- Waktu: 2026-12-26 15:10 Z
- Task: F0-02 · Agent: zai
- Deskripsi: Konvensi label di LANGUAGE_SPEC diubah: (D-xx) bukan lagi penanda usulan melainkan rujukan keputusan Diterima. D-04 (revisi) masuk TYPE_SYSTEM sebagai bagian 'Literal numerik': tipe literal dari expected type, fallback Int32/Float64, rentang dicek terhadap tipe akhir termasuk literal negatif. Aturan lossy 'as' dirinci (sebelumnya didelegasikan ke F0-02 oleh TYPE_SYSTEM): int-int truncation, float-int panic di luar rentang/NaN, int-float rounding, float-float IEEE overflow inf. D-01: aturan capture closure per fase masuk TYPE_SYSTEM; ROADMAP tidak lagi menyebut perubahan urutan sebagai usulan. D-05 ditambah 'di semua mode' + wrapping hanya method eksplisit; RUNTIME_SPEC Core mencatat panic=abort. D-06: assignment statement + compound assignment ditegaskan di SYNTAX. D-07: bentuk struct literal, larangan tanpa kurung di kepala kontrol alur, aturan nama polos di pattern masuk SYNTAX dan TYPE_SYSTEM. D-08: TARGETS mendapat 'Jalur Fase 1' (LLVM IR teks + clang, pin versi mayor). D-09: TARGETS mendapat 'Host pengembangan dan CI' (desktop + GitHub Actions; Termux best-effort). D-25: bagian 'Referensi sebelum borrow checker' masuk MEMORY_MODEL.
- File:
  - M `ROADMAP.md` (+1 −1)
  - M `docs/spec/LANGUAGE_SPEC.md` (+4 −3)
  - M `docs/spec/MEMORY_MODEL.md` (+7 −0)
  - M `docs/spec/RUNTIME_SPEC.md` (+1 −1)
  - M `docs/spec/SYNTAX.md` (+3 −1)
  - M `docs/spec/TARGETS.md` (+6 −0)
  - M `docs/spec/TYPE_SYSTEM.md` (+17 −1)

## Format heading D-04 dan D-25 disesuaikan parser status
- Waktu: 2026-12-26 15:07 Z
- Task: F0-01 · Agent: zai
- Deskripsi: Parser keputusan (regex ulctx.py) mengharuskan heading D-xx berakhir tepat dengan salah satu status (Usulan|Terbuka|Diterima|Ditolak). Akhiran '(revisi)' pada D-04 dan '(baru, 2026-12-26)' pada D-25 dipindah ke badan entri; isi keputusan tidak berubah. Tanpa ini, verify gagal dan D-04/D-25 dianggap belum Diterima.
- File:
  - M `DISCUSSION.md` (+2 −2)

## Format heading D-04 disesuaikan parser status
- Waktu: 2026-12-26 15:06 Z
- Task: F0-01 · Agent: zai
- Deskripsi: Parser keputusan (ulctx.py regex) mengharuskan heading D-xx berakhir tepat dengan status. Label '(revisi)' dipindah dari heading ke badan entri D-04; isi keputusan tidak berubah.
- File:
  - M `DISCUSSION.md` (+1 −1)

## Keputusan D-01..D-09 dan D-25 ditulis, status Diterima
- Waktu: 2026-12-26 15:06 Z
- Task: F0-01 · Agent: zai
- Deskripsi: Menuliskan keputusan pemilik 2026-12-26 ke DISCUSSION.md: D-01..D-09 berubah dari Usulan/Terbuka menjadi Diterima dengan teks keputusan per template (D-04 direvisi: tipe literal dari expected type dengan fallback Int32/Float64; D-08 tambah pin versi mayor clang di CI; D-09: host desktop + CI GitHub Actions, Termux best-effort tanpa gerbang CI). D-01 membawa tambahan aturan capture closure (Copy by value F1-2, by-move F3, by-borrow F4). D-25 (baru): referensi & dan &mut sebelum borrow checker hanya boleh di parameter, dengan larangan aliasing/move dalam satu panggilan. FASE.md: D-25 didaftarkan sebagai blocker Fase 3. Interpretasi zai atas frasa D-01 dan D-09 dicatat inline di DISCUSSION.md untuk dikoreksi pemilik bila salah.
- File:
  - M `DISCUSSION.md` (+24 −17)
  - M `FASE.md` (+1 −1)

## Blueprint awal UniLang
- Waktu: 2026-12-26 14:49 Z
- Task: none · Agent: owner
- Deskripsi: Dokumen blueprint, spesifikasi, contoh, dan tools serah-terima.
- File:
  - A `.gitattributes` (+4 −0)
  - A `.githooks/commit-msg` (+3 −0)
  - A `.gitignore` (+7 −0)
  - A `AGENT.md` (+70 −0)
  - A `AGENTS.md` (+1 −0)
  - A `ARCHITECTURE.md` (+83 −0)
  - A `CLAUDE.md` (+1 −0)
  - A `DISCUSSION.md` (+106 −0)
  - A `FASE.md` (+141 −0)
  - A `README.md` (+45 −0)
  - A `ROADMAP.md` (+40 −0)
  - A `docs/AGENT_TOOLS.md` (+60 −0)
  - A `docs/spec/CONFORMANCE_TESTS.md` (+39 −0)
  - A `docs/spec/FFI_SPEC.md` (+33 −0)
  - A `docs/spec/IR_SPEC.md` (+62 −0)
  - A `docs/spec/LANGUAGE_SPEC.md` (+40 −0)
  - A `docs/spec/MEMORY_MODEL.md` (+55 −0)
  - A `docs/spec/PACKAGE_SYSTEM.md` (+44 −0)
  - A `docs/spec/RUNTIME_SPEC.md` (+32 −0)
  - A `docs/spec/SECURITY.md` (+20 −0)
  - A `docs/spec/STANDARD_LIBRARY.md` (+18 −0)
  - A `docs/spec/SYNTAX.md` (+110 −0)
  - A `docs/spec/TARGETS.md` (+24 −0)
  - A `docs/spec/TYPE_SYSTEM.md` (+42 −0)
  - A `examples/fase1/fib.ul` (+11 −0)
  - A `examples/fase1/sum.ul` (+12 −0)
  - A `tools/ulctx.py` (+778 −0)
