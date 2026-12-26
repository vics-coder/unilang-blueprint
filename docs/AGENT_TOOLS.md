# Tools Serah-terima: `tools/ulctx.py`

Butuh Python 3.8+ dan git. Tanpa dependency lain.

## Data
| Sumber | Isi | Masuk git |
|---|---|---|
| git log | nama, deskripsi, waktu, file, +/− baris, task, agent | ya |
| `.agent/journal.jsonl` | start, note, handoff, done, block, verify | ya |
| `FASE.md`, `DISCUSSION.md` | task dan keputusan | ya |
| `.agent/context.db` | indeks SQLite dari semua di atas | **tidak** (dibangun ulang otomatis) |
| `PROGRESS.md`, `CHANGELOG.md` | tampilan baca, otomatis | ya |

Database biner tidak di-commit karena tidak bisa di-merge. Cukup clone, lalu `init`.

## Perintah
| Perintah | Fungsi |
|---|---|
| `init` | git, hook, commit awal, database |
| `resume` | posisi terakhir, langkah berikutnya, file belum di-commit |
| `tasks [--phase N]` | task dan penghambatnya |
| `start ID [--takeover]` | klaim task |
| `note "teks"` | checkpoint |
| `commit -n -d -t [--only file...]` | commit terstruktur |
| `verify` | cek tautan/ID dokumen dan cargo |
| `done ID -e "bukti"` | tutup task; menjalankan `verify` |
| `block ID "alasan"` / `unblock ID "alasan"` | tandai tertahan |
| `handoff --done --next [--risk] [--wip]` | akhiri sesi |
| `log [--task ID] [--file nama]` | riwayat perubahan |
| `search "kata"` | cari di commit dan journal |
| `sql "SELECT ..."` | query baca-saja |

Nama agent: `-a nama` atau env `UL_AGENT`.

## Skema database
`tasks(id, phase, title, status, agent, note)` · `deps(task, needs)` · `decisions(id, title, status)` ·
`changes(hash, time, name, description, task, agent)` · `files(hash, path, status, added, deleted)` ·
`events(id, time, type, agent, task, data)`

```bash
python3 tools/ulctx.py sql "SELECT path, count(*) n FROM files GROUP BY path ORDER BY n DESC LIMIT 10"
```

## Contoh pergantian agent
```bash
# agent A
python3 tools/ulctx.py start F0-04 -a codex
python3 tools/ulctx.py note "workspace dibuat, CI belum" -a codex
python3 tools/ulctx.py handoff --done "workspace" --next "tulis workflow CI" --wip -a codex
# agent B
python3 tools/ulctx.py resume
python3 tools/ulctx.py start F0-04 -a claude
```

## Batasan
- Klaim task antar-branch/clone baru terlihat setelah push/pull. Ini bukan lock.
- Pekerjaan yang belum di-commit hanya ada di folder itu. Pindah mesin: pakai `handoff --wip`, lalu push.
- Hook bisa dilewati dengan `--no-verify`, dan status keputusan bisa diedit siapa saja. Larangan di AGENT.md adalah aturan, bukan pengaman teknis.
- Jangan menulis secret di nama, deskripsi, atau catatan: semuanya masuk git.
- Termux: simpan repo di `$HOME`, bukan `/sdcard` (hook butuh izin eksekusi).
