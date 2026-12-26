# AGENT.md: Aturan Kerja

Berlaku untuk developer manusia dan AI coding agent.

## Mulai sesi (wajib)
```bash
python3 tools/ulctx.py init      # sekali per clone/folder baru
python3 tools/ulctx.py resume    # setiap sesi
```
Tidak bisa menjalankan perintah? Baca `PROGRESS.md`, lalu minta pemilik mencatat hasil kerja lewat tool.

## Selama bekerja
1. `start <ID> -a <nama>` sebelum mengubah apa pun.
2. `note "sudah X, berikutnya Y" -a <nama>` setelah tiap langkah bermakna. Sesi bisa putus kapan saja.
3. `commit -n "..." -d "apa dan mengapa" -t <ID> -a <nama>` untuk perubahan yang utuh.
4. `done <ID> -e "perintah + hasil" -a <nama>` jika Definition of Done terpenuhi.
5. `handoff --done "..." --next "..." -a <nama>` sebelum berhenti (`--wip` bila masih setengah jadi).

Detail perintah: [docs/AGENT_TOOLS.md](docs/AGENT_TOOLS.md).

## Proyek
UniLang: compiler modular untuk bahasa statically typed dengan ownership-first hybrid memory.
Implementasi: Rust. Alur: source → AST → HIR → MIR → TIR (typed SSA) → backend.

## Peta baca (hemat konteks)
Baca hanya bagian fase aktif di `FASE.md` dan dokumen yang relevan:

| Task | Baca |
|---|---|
| Lexer, parser | docs/spec/SYNTAX.md |
| Type checker | docs/spec/TYPE_SYSTEM.md, LANGUAGE_SPEC.md |
| Borrow checker | docs/spec/MEMORY_MODEL.md |
| IR, optimizer, backend | docs/spec/IR_SPEC.md, TARGETS.md |
| Runtime, async, actor | docs/spec/RUNTIME_SPEC.md |
| Stdlib | docs/spec/STANDARD_LIBRARY.md |
| FFI | docs/spec/FFI_SPEC.md, SECURITY.md |
| Package manager | docs/spec/PACKAGE_SYSTEM.md |
| Test | docs/spec/CONFORMANCE_TESTS.md |

## Otoritas
1. `docs/spec/*` menentukan **perilaku**.
2. `ARCHITECTURE.md` menentukan **struktur**.
3. `FASE.md` menentukan **urutan kerja**.

Jika dua dokumen bertentangan: berhenti pada bagian itu, catat di `DISCUSSION.md`, jangan memilih diam-diam.
Status **Usulan** atau **Terbuka** bukan keputusan. Hanya pemilik proyek yang mengubahnya menjadi **Diterima**.

## Aturan keras
- Jangan mengedit `PROGRESS.md`, `CHANGELOG.md`, atau `.agent/` dengan tangan.
- Jangan memakai `git commit --no-verify`, rebase/squash riwayat, atau force push tanpa izin pemilik.
- Lexer dan parser tidak boleh bergantung pada backend. Type checker tidak bergantung pada runtime.
- IR independen dari LLVM. Backend hanya menerima IR yang lolos verifier.
- Input pengguna apa pun tidak boleh membuat compiler panic; keluarkan diagnostic berkode dan ber-span.
- Fitur belum didukung menghasilkan error, bukan perilaku salah.
- Jangan menghapus, melemahkan, atau men-skip test agar lulus.
- Jangan mengklaim performa tanpa benchmark tercatat.
- Jangan menambah dependency tanpa alasan di deskripsi commit.
- Jangan mengerjakan fitur fase berikutnya.

## Konvensi kode (Rust)
- Tidak ada `unwrap`/`expect` pada jalur yang dipengaruhi input pengguna.
- Setiap blok `unsafe` punya komentar `// SAFETY:`.
- Satu modul satu tanggung jawab; tipe publik diberi doc comment.

## Definition of Done
- Perilaku sesuai spesifikasi.
- Ada test sukses **dan** test gagal.
- `verify` lulus (dokumen; cargo fmt, clippy, test bila sudah ada).
- Perubahan sudah di-commit.
- Spesifikasi diperbarui bila keputusan yang diterima mengubahnya.
