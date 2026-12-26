#!/usr/bin/env python3
"""ulctx: serah-terima konteks antar agent. Hanya stdlib, Python 3.8+.

Sumber kebenaran:
  git                   -> perubahan (nama, deskripsi, waktu, file)
  .agent/journal.jsonl  -> progres (start, note, handoff, done, block, verify)
  FASE.md               -> daftar task
  DISCUSSION.md         -> status keputusan
.agent/context.db hanya indeks SQLite, dibangun ulang dari sumber di atas.
"""
import argparse
import json
import os
import re
import sqlite3
import subprocess
import sys
import uuid
from datetime import datetime
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
JOURNAL = ".agent/journal.jsonl"
DB = ".agent/context.db"
GENERATED = ("CHANGELOG.md", "PROGRESS.md")
CONTEXT_FILES = (JOURNAL,) + GENERATED
ACCEPTED = "Diterima"


def path(p):
    return os.path.join(ROOT, p)


def die(msg):
    sys.exit("error: " + msg)


def now():
    return datetime.now().astimezone().isoformat(timespec="seconds")


def read(p):
    try:
        with open(path(p), encoding="utf-8") as f:
            return f.read()
    except FileNotFoundError:
        return ""


def write(p, text):
    os.makedirs(os.path.dirname(path(p)), exist_ok=True)
    with open(path(p), "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def fmt_time(iso):
    return "%s %s" % (iso[:16].replace("T", " "), iso[19:])


def one_line(text):
    return " ".join(str(text).split())


# ---------- git ----------

def git(*args, check=True, text_in=None, env=None):
    p = subprocess.run(["git", "-c", "core.quotepath=false"] + list(args), cwd=ROOT,
                       input=text_in, env=env, capture_output=True, text=True,
                       encoding="utf-8", errors="replace")
    if check and p.returncode:
        die("git %s gagal: %s" % (args[0], (p.stderr or p.stdout).strip()))
    return p


def repo_ready():
    p = git("rev-parse", "--show-toplevel", check=False)
    return p.returncode == 0 and os.path.samefile(p.stdout.strip(), ROOT)


def has_head():
    return git("rev-parse", "--verify", "-q", "HEAD", check=False).returncode == 0


def split_body(body):
    meta = dict(re.findall(r"^(Task|Agent): (.*)$", body, re.M))
    desc = re.sub(r"^(Task|Agent): .*$", "", body, flags=re.M).strip()
    return desc, meta.get("Task", "").strip(), meta.get("Agent", "").strip()


def changes():
    """Perubahan dari git log, terbaru dulu. File konteks tidak dihitung."""
    if not (repo_ready() and has_head()):
        return []
    out = git("log", "--no-renames", "--raw", "--numstat",
              "--format=%x1e%H%x1f%aI%x1f%an%x1f%s%x1f%b%x1f").stdout
    result = []
    for rec in out.split("\x1e")[1:]:
        commit, when, author, name, body, diff = rec.split("\x1f", 5)
        status, counts = {}, {}
        for line in diff.splitlines():
            if line.startswith(":"):
                meta, p = line.split("\t", 1)
                status[p] = meta.split()[-1]
            elif line.count("\t") >= 2:
                added, deleted, p = line.split("\t", 2)
                counts[p] = (added, deleted)
        files = [(p, s) + counts.get(p, ("-", "-"))
                 for p, s in status.items() if p not in CONTEXT_FILES]
        desc, task, agent = split_body(body)
        result.append(dict(hash=commit, time=when, name=name, desc=desc,
                           task=task or "none", agent=agent or author, files=files))
    return result


def staged_files():
    names = git("diff", "--cached", "--no-renames", "--name-status").stdout
    nums = git("diff", "--cached", "--no-renames", "--numstat").stdout
    counts = {}
    for line in nums.splitlines():
        added, deleted, p = line.split("\t", 2)
        counts[p] = (added, deleted)
    files = []
    for line in names.splitlines():
        status, p = line.split("\t", 1)
        if p not in CONTEXT_FILES:
            files.append((p, status) + counts.get(p, ("-", "-")))
    return files


def uncommitted():
    if not repo_ready():
        return []
    out = git("status", "--porcelain", "--untracked-files=all").stdout
    return [l for l in out.splitlines() if l[3:].strip('"') not in CONTEXT_FILES]


def do_commit(name, desc, task, agent, only=None):
    message = "%s\n\n%s\n\nTask: %s\nAgent: %s\n" % (name, desc.strip(), task, agent)
    env = dict(os.environ)
    if git("config", "user.email", check=False).returncode:
        for role in ("AUTHOR", "COMMITTER"):
            env.setdefault("GIT_%s_NAME" % role, agent)
            env.setdefault("GIT_%s_EMAIL" % role, "agent@unilang.local")
    args = ["commit", "-q", "-F", "-"]
    if only:
        args += ["--"] + only
    git(*args, text_in=message, env=env)


def commit_context(name, desc, task, agent):
    """Commit hanya journal + dokumen otomatis."""
    paths = [p for p in CONTEXT_FILES if os.path.exists(path(p))]
    git("add", "--", *paths)
    if git("diff", "--cached", "--quiet", "--", *paths, check=False).returncode:
        do_commit(name, desc, task, agent, only=paths)


# ---------- sumber data ----------

def d_refs(text):
    refs = []
    for first, last in re.findall(r"\bD-(\d\d)(?:\s*s\.d\.\s*D-(\d\d))?", text):
        refs += ["D-%02d" % n for n in range(int(first), int(last or first) + 1)]
    return refs


def parse_tasks():
    tasks, gates, phase = {}, {}, None
    for line in read("FASE.md").splitlines():
        head = re.match(r"## Fase (\d+)", line)
        if head:
            phase = int(head.group(1))
            continue
        row = re.match(r"\| (F\d+-\d\d) \| (.*?) \| (.*?) ?\|\s*$", line)
        if row and phase is not None:
            tid, title, needs = row.groups()
            if tid in tasks:
                die("ID task ganda di FASE.md: " + tid)
            tasks[tid] = dict(phase=phase, title=title, needs=needs)
        elif line.startswith("**Blocker:**") and phase is not None:
            gates[phase] = d_refs(line)
    for tid, t in tasks.items():
        if t["needs"] == "semua":
            t["deps"] = [i for i, x in tasks.items() if x["phase"] == t["phase"] and i != tid]
        else:
            t["deps"] = re.findall(r"F\d+-\d\d", t["needs"])
        t["gate"] = gates.get(t["phase"], [])
    return tasks


def parse_decisions():
    found = re.findall(r"^### (D-\d\d) (.+?) — (Usulan|Terbuka|Diterima|Ditolak)\s*$",
                       read("DISCUSSION.md"), re.M)
    return {i: (title, status) for i, title, status in found}


def events():
    result, seen = [], set()
    for number, line in enumerate(read(JOURNAL).splitlines(), 1):
        if not line.strip():
            continue
        try:
            e = json.loads(line)
            key = e["id"]
        except (ValueError, KeyError):
            die("%s baris %d rusak" % (JOURNAL, number))
        if key not in seen:
            seen.add(key)
            result.append(e)
    return sorted(result, key=lambda e: datetime.fromisoformat(e["time"]))


def add_event(kind, agent, task="", **data):
    e = dict(id=uuid.uuid4().hex[:12], time=now(), type=kind, agent=agent, task=task, **data)
    os.makedirs(path(".agent"), exist_ok=True)
    with open(path(JOURNAL), "a", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(e, ensure_ascii=False) + "\n")


def state(evs):
    tasks = parse_tasks()
    for t in tasks.values():
        t.update(status="todo", agent="", note="", since="")
    for e in evs:
        kind = e["type"]
        if kind == "handoff":
            for t in tasks.values():
                if t["agent"] == e["agent"]:
                    t.update(agent="", note="Berikutnya: " + e["next"])
            continue
        t = tasks.get(e.get("task"))
        if not t:
            continue
        if kind == "start":
            t.update(status="doing", agent=e["agent"], since=e["time"])
        elif kind == "note":
            t["note"] = e["text"]
        elif kind == "block":
            t.update(status="blocked", agent="", note=e["text"])
        elif kind == "unblock":
            t.update(status="todo", note=e["text"])
        elif kind == "done":
            t.update(status="done", agent="", note=e["evidence"])
    return tasks


def active_phase(tasks):
    open_phases = [t["phase"] for t in tasks.values() if t["status"] != "done"]
    return min(open_phases) if open_phases else None


def blockers(tid, tasks, decisions):
    t = tasks[tid]
    result = []
    current = active_phase(tasks)
    if current is not None and t["phase"] > current:
        result.append("Fase %d belum selesai" % current)
    for dep in t["deps"]:
        if dep not in tasks:
            result.append(dep + " tidak ada di FASE.md")
        elif tasks[dep]["status"] != "done":
            result.append(dep + " belum selesai")
    for d in t["gate"]:
        if decisions.get(d, ("", ""))[1] != ACCEPTED:
            result.append(d + " belum Diterima")
    return result


def pending_decisions(tasks, decisions):
    """Keputusan yang belum Diterima dan dibutuhkan fase aktif."""
    current = active_phase(tasks)
    needed = set()
    for t in tasks.values():
        if t["phase"] == current:
            needed.update(t["gate"])
            if t["title"].startswith("Putuskan"):
                needed.update(d_refs(t["title"]))
    return [(d, decisions.get(d, ("?", "?"))) for d in sorted(needed)
            if decisions.get(d, ("", ""))[1] != ACCEPTED]


def build_db(tasks, decisions, chs, evs):
    os.makedirs(path(".agent"), exist_ok=True)
    tmp = path(DB) + ".tmp"
    if os.path.exists(tmp):
        os.remove(tmp)
    db = sqlite3.connect(tmp)
    db.executescript("""
        CREATE TABLE tasks(id TEXT PRIMARY KEY, phase INT, title TEXT, status TEXT, agent TEXT, note TEXT);
        CREATE TABLE deps(task TEXT, needs TEXT);
        CREATE TABLE decisions(id TEXT PRIMARY KEY, title TEXT, status TEXT);
        CREATE TABLE changes(hash TEXT PRIMARY KEY, time TEXT, name TEXT, description TEXT, task TEXT, agent TEXT);
        CREATE TABLE files(hash TEXT, path TEXT, status TEXT, added INT, deleted INT);
        CREATE TABLE events(id TEXT PRIMARY KEY, time TEXT, type TEXT, agent TEXT, task TEXT, data TEXT);
    """)
    for tid, t in tasks.items():
        db.execute("INSERT INTO tasks VALUES(?,?,?,?,?,?)",
                   (tid, t["phase"], t["title"], t["status"], t["agent"], t["note"]))
        db.executemany("INSERT INTO deps VALUES(?,?)", [(tid, d) for d in t["deps"]])
    db.executemany("INSERT INTO decisions VALUES(?,?,?)",
                   [(i, title, status) for i, (title, status) in decisions.items()])
    for c in chs:
        db.execute("INSERT INTO changes VALUES(?,?,?,?,?,?)",
                   (c["hash"], c["time"], c["name"], c["desc"], c["task"], c["agent"]))
        db.executemany("INSERT INTO files VALUES(?,?,?,?,?)",
                       [(c["hash"], p, s, None if a == "-" else int(a), None if d == "-" else int(d))
                        for p, s, a, d in c["files"]])
    db.executemany("INSERT INTO events VALUES(?,?,?,?,?,?)",
                   [(e["id"], e["time"], e["type"], e["agent"], e.get("task", ""),
                     json.dumps(e, ensure_ascii=False)) for e in evs])
    db.commit()
    db.close()
    try:
        os.replace(tmp, path(DB))
    except OSError as exc:
        print("peringatan: database tidak diperbarui (%s)" % exc)


def load():
    evs = events()
    tasks, decisions, chs = state(evs), parse_decisions(), changes()
    build_db(tasks, decisions, chs, evs)
    return tasks, decisions, chs, evs


# ---------- dokumen otomatis ----------

def changelog_text(items):
    out = ["# CHANGELOG", "",
           "<!-- Dibuat oleh tools/ulctx.py. Jangan diedit. 50 perubahan terbaru; sisanya: ulctx.py log -->"]
    for c in [c for c in items if c["files"]][:50]:
        out += ["", "## " + c["name"],
                "- Waktu: " + fmt_time(c["time"]),
                "- Task: %s · Agent: %s" % (c["task"], c["agent"]),
                "- Deskripsi: " + c["desc"].replace("\n", "\n  "),
                "- File:"]
        out += ["  - %s `%s` (+%s −%s)" % (s, p, a, d) for p, s, a, d in c["files"]]
    return "\n".join(out) + "\n"


def progress_text():
    evs = events()
    tasks, decisions = state(evs), parse_decisions()
    current = active_phase(tasks)
    out = ["# PROGRESS", "", "<!-- Dibuat oleh tools/ulctx.py. Jangan diedit. -->", "",
           "**Fase aktif:** %s" % ("selesai semua" if current is None else current),
           "**Kejadian terakhir:** %s" % (fmt_time(evs[-1]["time"]) if evs else "-")]
    last = next((e for e in reversed(evs) if e["type"] == "handoff"), None)
    if last:
        out += ["", "## Serah-terima terakhir",
                "- Agent: %s (%s)%s" % (last["agent"], fmt_time(last["time"]),
                                        " · " + last["task"] if last.get("task") else ""),
                "- Selesai: " + one_line(last["done"]),
                "- Berikutnya: " + one_line(last["next"])]
        if last.get("risk"):
            out.append("- Risiko: " + one_line(last["risk"]))
    busy = [(i, t) for i, t in tasks.items() if t["status"] in ("doing", "blocked")]
    if busy:
        out += ["", "## Berjalan / tertahan"]
        out += ["- %s %s [%s%s] %s" % (i, t["title"], t["status"],
                                        ", " + t["agent"] if t["agent"] else "",
                                        one_line(t["note"])) for i, t in busy]
    ready = [(i, t) for i, t in tasks.items()
             if t["status"] == "todo" and not blockers(i, tasks, decisions)]
    out += ["", "## Siap dikerjakan"]
    out += ["- %s %s" % (i, t["title"]) for i, t in ready] or ["- (tidak ada)"]
    waiting = pending_decisions(tasks, decisions)
    if waiting:
        out += ["", "## Menunggu keputusan pemilik (DISCUSSION.md)"]
        out += ["- %s %s (%s)" % (d, title, status) for d, (title, status) in waiting]
    if current is not None:
        out += ["", "## Fase %d" % current, "| ID | Status | Task |", "|---|---|---|"]
        out += ["| %s | %s | %s |" % (i, t["status"], t["title"])
                for i, t in tasks.items() if t["phase"] == current]
    return "\n".join(out) + "\n"


def refresh_docs(pending=None):
    write("PROGRESS.md", progress_text())
    write("CHANGELOG.md", changelog_text(([pending] if pending else []) + changes()))


# ---------- verifikasi ----------

def check_docs():
    errors = []
    tasks, decisions = parse_tasks(), parse_decisions()
    for tid, t in tasks.items():
        errors += ["FASE.md: %s butuh %s yang tidak ada" % (tid, d)
                   for d in t["deps"] if d not in tasks]
    for folder, dirs, files in os.walk(ROOT):
        dirs[:] = [d for d in dirs if d not in (".git", ".agent", "target", "node_modules")]
        for name in files:
            if not name.endswith(".md") or name in GENERATED:
                continue
            full = os.path.join(folder, name)
            rel = os.path.relpath(full, ROOT)
            text = read(rel)
            for link in re.findall(r"\]\(([^)#:]+)\)", text):
                if not os.path.exists(os.path.join(folder, link)):
                    errors.append("%s: tautan rusak %s" % (rel, link))
            errors += ["%s: %s tidak ada di DISCUSSION.md" % (rel, d)
                       for d in sorted(set(d_refs(text)) - set(decisions))]
            if len(re.findall(r"^```", text, re.M)) % 2:
                errors.append("%s: code fence tidak tertutup" % rel)
    return errors


def run_verify(agent, task=""):
    results = []
    errors = check_docs()
    for e in errors:
        print("  " + e)
    results.append(("docs", not errors))
    if os.path.exists(path("Cargo.toml")):
        for cmd in (["cargo", "fmt", "--check"],
                    ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
                    ["cargo", "test"]):
            try:
                ok = subprocess.run(cmd, cwd=ROOT).returncode == 0
            except FileNotFoundError:
                print("  cargo tidak ditemukan")
                ok = False
            results.append((" ".join(cmd[:2]), ok))
    passed = all(ok for _, ok in results)
    summary = ", ".join("%s=%s" % (n, "OK" if ok else "GAGAL") for n, ok in results)
    head = git("rev-parse", "--short", "HEAD").stdout.strip() if has_head() else ""
    add_event("verify", agent, task, ok=passed, text=summary, head=head,
              dirty=bool(uncommitted()))
    print("verifikasi: " + summary)
    return passed


# ---------- perintah ----------

def need_repo():
    if not repo_ready():
        die("repo belum siap. Jalankan: python3 tools/ulctx.py init")


def need_task(tid, tasks):
    if tid not in tasks:
        die("task tidak dikenal: %s" % tid)
    return tasks[tid]


def cmd_init(a):
    top = git("rev-parse", "--show-toplevel", check=False)
    if top.returncode:
        git("init", "-q")
    elif not os.path.samefile(top.stdout.strip(), ROOT):
        die("folder ini ada di dalam repo git lain (%s). Pindahkan ke folder sendiri."
            % top.stdout.strip())
    git("config", "core.hooksPath", ".githooks")
    hook = path(".githooks/commit-msg")
    if os.path.exists(hook):
        os.chmod(hook, 0o755)
    if not os.path.exists(path(JOURNAL)):
        write(JOURNAL, "")
    if not has_head():
        git("add", "-A")
        name, desc = "Blueprint awal UniLang", "Dokumen blueprint, spesifikasi, contoh, dan tools serah-terima."
        refresh_docs(dict(time=now(), name=name, desc=desc, task="none",
                          agent=a.agent, files=staged_files()))
        git("add", "-A")
        do_commit(name, desc, "none", a.agent)
    load()
    print("siap. Langkah berikutnya: python3 tools/ulctx.py resume")


def cmd_resume(a):
    tasks, decisions, chs, evs = load()
    print(progress_text().replace("<!-- Dibuat oleh tools/ulctx.py. Jangan diedit. -->\n\n", ""))
    claimed = [(i, t) for i, t in tasks.items() if t["agent"]]
    for i, t in claimed:
        print("[!] %s diklaim %s sejak %s, belum handoff. Jika sesi itu sudah berhenti: "
              "start %s --agent <nama> --takeover" % (i, t["agent"], fmt_time(t["since"]), i))
    if not repo_ready():
        print("[!] git belum disiapkan: jalankan init")
        return
    if git("config", "core.hooksPath", check=False).stdout.strip() != ".githooks":
        print("[!] hook belum aktif di clone ini: jalankan init")
    dirty = uncommitted()
    if dirty:
        print("\n## Belum di-commit (periksa sebelum melanjutkan)")
        print("\n".join(dirty[:30]))
        if len(dirty) > 30:
            print("... %d lagi (git status)" % (len(dirty) - 30))
    recent = [c for c in chs if c["files"]][:5]
    if recent:
        print("\n## Perubahan terakhir")
        for c in recent:
            print("- %s %s (%s, %s)" % (c["hash"][:8], c["name"], c["task"], c["agent"]))
    check = next((e for e in reversed(evs) if e["type"] == "verify"), None)
    if check:
        print("\nVerifikasi terakhir: %s (%s)" % (check["text"], fmt_time(check["time"])))


def cmd_tasks(a):
    tasks, decisions, _, _ = load()
    for i, t in tasks.items():
        if a.phase is None or t["phase"] == a.phase:
            why = blockers(i, tasks, decisions) if t["status"] == "todo" else []
            print("%s %-7s %s%s" % (i, t["status"], t["title"],
                                    "  <- " + "; ".join(why[:3]) if why else ""))


def cmd_start(a):
    need_repo()
    tasks, decisions, _, _ = load()
    t = need_task(a.task, tasks)
    if t["status"] == "done":
        die("task sudah selesai")
    if t["status"] == "blocked":
        die("task tertahan: %s (pakai unblock)" % t["note"])
    why = blockers(a.task, tasks, decisions)
    if why:
        die("belum bisa dimulai: " + "; ".join(why))
    mine = [i for i, x in tasks.items() if x["agent"] == a.agent and i != a.task]
    if mine:
        die("%s masih memegang %s. Selesaikan atau handoff dulu." % (a.agent, mine[0]))
    if t["agent"] and t["agent"] != a.agent and not a.takeover:
        die("diklaim %s. Pakai --takeover hanya jika sesi itu sudah berhenti." % t["agent"])
    add_event("start", a.agent, a.task, takeover=bool(t["agent"] and t["agent"] != a.agent))
    refresh_docs()
    load()
    print("mulai %s: %s" % (a.task, t["title"]))
    if t["note"]:
        print("catatan sebelumnya: " + t["note"])


def own_task(tasks, agent):
    return next((i for i, t in tasks.items() if t["agent"] == agent), "")


def cmd_note(a):
    tasks, _, _, _ = load()
    tid = own_task(tasks, a.agent)
    if not tid:
        die("belum ada task aktif untuk %s (pakai start)" % a.agent)
    add_event("note", a.agent, tid, text=a.text)
    refresh_docs()
    load()
    print("catatan tersimpan untuk " + tid)


def cmd_commit(a):
    need_repo()
    tasks, _, _, _ = load()
    if a.task != "none":
        need_task(a.task, tasks)
    name = a.name.strip()
    if not name or "\n" in name:
        die("nama perubahan harus satu baris dan tidak kosong")
    if not a.description.strip():
        die("deskripsi wajib diisi")
    if a.only:
        if staged_files():
            die("sudah ada file ter-stage. Commit tanpa --only, atau `git restore --staged .` dulu")
        git("add", "--", *a.only)
    else:
        git("add", "-A")
    files = staged_files()
    if not files:
        die("tidak ada perubahan untuk di-commit")
    refresh_docs(dict(time=now(), name=name, desc=a.description.strip(),
                      task=a.task, agent=a.agent, files=files))
    git("add", "--", *[p for p in CONTEXT_FILES if os.path.exists(path(p))])
    do_commit(name, a.description, a.task, a.agent)
    load()
    print("commit %s: %s" % (git("rev-parse", "--short", "HEAD").stdout.strip(), name))
    for p, s, added, deleted in files:
        print("  %s %s (+%s -%s)" % (s, p, added, deleted))


def cmd_verify(a):
    need_repo()
    ok = run_verify(a.agent)
    refresh_docs()
    load()
    if not ok:
        sys.exit(1)


def cmd_done(a):
    need_repo()
    tasks, decisions, _, _ = load()
    t = need_task(a.task, tasks)
    if t["agent"] != a.agent:
        die("task belum kamu klaim: jalankan start dulu")
    why = blockers(a.task, tasks, decisions)
    if t["title"].startswith("Putuskan"):
        why += [d + " belum Diterima" for d in d_refs(t["title"])
                if decisions.get(d, ("", ""))[1] != ACCEPTED]
    if why:
        die("belum bisa selesai: " + "; ".join(why))
    if not a.evidence.strip():
        die("bukti wajib diisi (perintah + hasil)")
    if uncommitted():
        die("masih ada perubahan belum di-commit:\n" + "\n".join(uncommitted()))
    if not run_verify(a.agent, a.task):
        die("verifikasi gagal, task tetap terbuka")
    add_event("done", a.agent, a.task, evidence=a.evidence)
    refresh_docs()
    commit_context("ctx: %s selesai" % a.task, a.evidence, a.task, a.agent)
    load()
    print("selesai: " + a.task)


def cmd_block(a):
    tasks, _, _, _ = load()
    t = need_task(a.task, tasks)
    if t["status"] == "done":
        die("task sudah selesai")
    add_event(a.command, a.agent, a.task, text=a.reason)
    refresh_docs()
    load()
    print("%s: %s" % (a.command, a.task))


def cmd_handoff(a):
    need_repo()
    tasks, _, _, _ = load()
    tid = own_task(tasks, a.agent)
    if not tid:  # handoff diulang: pakai task terakhir agent ini yang belum selesai
        tid = next((e["task"] for e in reversed(events())
                    if e["type"] == "start" and e["agent"] == a.agent
                    and tasks.get(e["task"], {}).get("status") != "done"), "")
    add_event("handoff", a.agent, tid, done=a.done, next=a.next, risk=a.risk)
    summary = "Selesai: %s\nBerikutnya: %s" % (a.done, a.next)
    if a.wip:
        git("add", "-A")
        files = staged_files()
        name = "WIP: %s" % (tid or a.agent)
        refresh_docs(dict(time=now(), name=name, desc=summary, task=tid or "none",
                          agent=a.agent, files=files))
        git("add", "-A")
        do_commit(name, summary, tid or "none", a.agent)
    else:
        refresh_docs()
        commit_context("ctx: handoff %s" % a.agent, summary, tid or "none", a.agent)
    load()
    print("handoff tersimpan")
    dirty = uncommitted()
    if dirty:
        print("[!] belum di-commit (tidak ikut ke clone lain; pakai --wip bila perlu):")
        print("\n".join(dirty))


def cmd_log(a):
    _, _, chs, _ = load()
    shown = 0
    for c in chs:
        if not c["files"] or (a.task and c["task"] != a.task):
            continue
        if a.file and not any(a.file in f[0] for f in c["files"]):
            continue
        print("%s  %s  %s [%s, %s]" % (c["hash"][:8], fmt_time(c["time"]), c["name"],
                                       c["task"], c["agent"]))
        print("    " + c["desc"].replace("\n", "\n    "))
        for p, s, added, deleted in c["files"]:
            print("    %s %s (+%s -%s)" % (s, p, added, deleted))
        shown += 1
        if shown >= a.limit:
            break


def cmd_search(a):
    load()
    db = sqlite3.connect(path(DB))
    like = "%" + a.text + "%"
    rows = db.execute("""
        SELECT time, 'commit ' || substr(hash,1,8), name || ' | ' || description FROM changes
         WHERE name LIKE :q OR description LIKE :q
            OR hash IN (SELECT hash FROM files WHERE path LIKE :q)
        UNION ALL
        SELECT time, type || ' ' || task, data FROM events WHERE data LIKE :q
        ORDER BY 1 DESC LIMIT 20""", {"q": like}).fetchall()
    for when, kind, text in rows:
        print("%s  %s  %s" % (fmt_time(when), kind, one_line(text)[:200]))
    db.close()


def cmd_sql(a):
    load()
    db = sqlite3.connect(Path(path(DB)).as_uri() + "?mode=ro", uri=True)
    try:
        cur = db.execute(a.query)
        if cur.description:
            print("\t".join(col[0] for col in cur.description))
            for row in cur:
                print("\t".join("" if v is None else str(v) for v in row))
    except sqlite3.Error as exc:
        die(str(exc))
    finally:
        db.close()


def cmd_check_msg(a):
    with open(a.file, encoding="utf-8", errors="replace") as f:
        raw = f.read().split("# ------------------------ >8")[0]
    text = "\n".join(l for l in raw.split("\n") if not l.startswith("#")).strip()
    if re.match(r"(Merge |Revert |fixup!|squash!)", text):
        return
    subject, _, body = text.partition("\n")
    desc, task, _ = split_body(body)
    errors = []
    if not subject:
        errors.append("nama perubahan (baris pertama) kosong")
    if not desc:
        errors.append("deskripsi kosong")
    if task != "none" and task not in parse_tasks():
        errors.append("trailer 'Task: <ID|none>' wajib dan ID harus ada di FASE.md")
    if errors:
        die("commit ditolak: %s\nPakai: python3 tools/ulctx.py commit -h" % "; ".join(errors))


def main():
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(prog="ulctx.py", description="Serah-terima konteks antar agent.")
    sub = ap.add_subparsers(dest="command", required=True)

    def command(name, func, help_text, agent=False):
        p = sub.add_parser(name, help=help_text)
        p.set_defaults(func=func)
        if agent:
            env = os.environ.get("UL_AGENT")
            p.add_argument("-a", "--agent", default=env, required=not env,
                           help="nama agent (atau env UL_AGENT)")
        return p

    p = command("init", cmd_init, "siapkan git, hook, database")
    p.add_argument("-a", "--agent", default=os.environ.get("UL_AGENT") or "owner")
    command("resume", cmd_resume, "ringkasan untuk melanjutkan (jalankan pertama)")
    p = command("tasks", cmd_tasks, "daftar task dan penghambatnya")
    p.add_argument("--phase", type=int)
    p = command("start", cmd_start, "klaim task", agent=True)
    p.add_argument("task")
    p.add_argument("--takeover", action="store_true")
    p = command("note", cmd_note, "checkpoint di tengah kerja", agent=True)
    p.add_argument("text")
    p = command("commit", cmd_commit, "commit dengan nama, deskripsi, task", agent=True)
    p.add_argument("-n", "--name", required=True)
    p.add_argument("-d", "--description", required=True)
    p.add_argument("-t", "--task", required=True, help="ID task atau none")
    p.add_argument("--only", nargs="+", help="hanya file ini (default: semua)")
    command("verify", cmd_verify, "cek dokumen + cargo, catat hasilnya", agent=True)
    p = command("done", cmd_done, "tutup task (menjalankan verify)", agent=True)
    p.add_argument("task")
    p.add_argument("-e", "--evidence", required=True)
    for name in ("block", "unblock"):
        p = command(name, cmd_block, name + " sebuah task", agent=True)
        p.add_argument("task")
        p.add_argument("reason")
    p = command("handoff", cmd_handoff, "akhiri sesi", agent=True)
    p.add_argument("--done", required=True)
    p.add_argument("--next", required=True)
    p.add_argument("--risk", default="")
    p.add_argument("--wip", action="store_true", help="commit juga pekerjaan setengah jadi")
    p = command("log", cmd_log, "riwayat perubahan")
    p.add_argument("-n", "--limit", type=int, default=10)
    p.add_argument("--task")
    p.add_argument("--file")
    p = command("search", cmd_search, "cari di perubahan dan journal")
    p.add_argument("text")
    p = command("sql", cmd_sql, "query baca-saja ke database")
    p.add_argument("query")
    p = command("check-msg", cmd_check_msg, "dipakai hook commit-msg")
    p.add_argument("file")

    args = ap.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
