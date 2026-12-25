#!/usr/bin/env python3
"""Runs a picture, a test or the linter of the checkout one stands in on one of GitHub's machines.

    far shot who /tmp/x%.png who=nell at=0.4,2.2,1.4,1.3 fast=1
    far cg test looks

The working tree as it is right now (saved or not, committed or not) goes onto the branch work/pictures, the
answer comes back as if it had been made here."""
import fcntl, io, os, re, shlex, subprocess, sys, time

FAR = "/home/claude/far"
BRANCH = "work/pictures"

def sh(*a, **k):
    return subprocess.run(a, check=True, capture_output=True, text=True, **k).stdout.strip()

def answers(top):
    """The tip of the branch of answers. Many ask, one looks, at most every three seconds."""
    note = "/tmp/heavy/far.tip"
    with open("/tmp/heavy/far.look", "w") as l:
        fcntl.flock(l, fcntl.LOCK_EX)
        try:
            if time.time() - os.path.getmtime(note) < 3:
                return open(note).read().strip()
        except OSError:
            pass
        r = subprocess.run(["git", "ls-remote", "origin", f"refs/heads/{BRANCH}-out"], capture_output=True, text=True, cwd=top)
        tip = r.stdout.split()[0] if r.returncode == 0 and r.stdout.strip() else ""
        open(note, "w").write(tip)
        return tip

def main():
    args = sys.argv[1:]
    top = sh("git", "rev-parse", "--show-toplevel")
    name = os.path.basename(top)
    if top == "/home/claude/breach":
        name = "main"
    # What it wants to read from here goes along, what it writes comes back to where it was wanted.
    back, files, cmd = {}, {}, []
    for i, a in enumerate(args):
        def swap(m):
            p = m.group(0)
            if os.path.isfile(p) and not (args[0] == "shot" and i == 2):
                q = ".work/io/" + re.sub(r"[^\w.%-]", "_", p.strip("/"))
                files[q] = p
                return q
            q = ".work/out/" + re.sub(r"[^\w.%-]", "_", os.path.basename(p))
            back[os.path.basename(q)] = os.path.dirname(p)
            return q
        if args[0] == "shot":
            a = re.sub(r"(?<![\w.])/(?:tmp|home)/[^\s,;:=]+", swap, a)
        cmd.append(shlex.quote(a))
    t0 = time.time()
    idx = f"/tmp/far.{os.getpid()}.idx"
    env = dict(os.environ, GIT_INDEX_FILE=idx)
    sh("git", "read-tree", "HEAD", cwd=top, env=env)
    sh("git", "add", "-A", cwd=top, env=env)
    def put(path, data):
        blob = subprocess.run(["git", "hash-object", "-w", "--stdin"], input=data, capture_output=True, check=True, cwd=top).stdout.decode().strip()
        sh("git", "update-index", "--add", "--cacheinfo", f"100644,{blob},{path}", cwd=top, env=env)
    put(".github/workflows/work.yml", open(f"{FAR}/work.yml", "rb").read())
    put(".work/run.sh", open(f"{FAR}/run.sh", "rb").read())
    put(".work/cmd", (" ".join(cmd) + "\n").encode())
    for q, p in files.items():
        put(q, open(p, "rb").read())
    sh("git", "rm", "-q", "--cached", "--ignore-unmatch", ".github/workflows/ci.yml", cwd=top, env=env)
    tree = sh("git", "write-tree", cwd=top, env=env)
    os.unlink(idx)
    # One errand after the other onto the same branch: every push starts a run of its own.
    lock = open("/tmp/heavy/far.lock", "w")
    fcntl.flock(lock, fcntl.LOCK_EX)
    for i in range(6):
        tip = subprocess.run(["git", "ls-remote", "origin", f"refs/heads/{BRANCH}"], capture_output=True, text=True, cwd=top).stdout.split()
        last = tip[0] if tip else sh("git", "rev-parse", "origin/main", cwd=top)
        if subprocess.run(["git", "cat-file", "-e", last], capture_output=True, cwd=top).returncode:
            subprocess.run(["git", "fetch", "-q", "--no-tags", "origin", last], capture_output=True, cwd=top)
        commit = sh("git", "commit-tree", tree, "-p", last, "-m", f"{name}: " + " ".join(args)[:90], cwd=top)
        r = subprocess.run(["git", "push", "-q", "origin", f"{commit}:refs/heads/{BRANCH}"], capture_output=True, text=True, cwd=top)
        if r.returncode == 0:
            break
        time.sleep(2 + 2 * i)
    else:
        raise RuntimeError("push: " + r.stderr[-300:])
    fcntl.flock(lock, fcntl.LOCK_UN)
    got, seen = {}, None
    time.sleep(25)
    while not got:
        out = answers(top)
        if out and out != seen:
            seen = out
            if subprocess.run(["git", "cat-file", "-e", out], capture_output=True, cwd=top).returncode:
                subprocess.run(["git", "fetch", "-q", "--no-tags", "origin", out], capture_output=True, cwd=top)
            for l in subprocess.run(["git", "log", "-n", "80", "--format=%H %s", out], capture_output=True, text=True, cwd=top).stdout.splitlines():
                h, s = l.split(" ", 1)
                if s == commit:
                    for n in sh("git", "ls-tree", "--name-only", h, cwd=top).splitlines():
                        got[n] = subprocess.run(["git", "cat-file", "blob", f"{h}:{n}"], capture_output=True, check=True, cwd=top).stdout
        if not got:
            if time.time() - t0 > 840:
                raise RuntimeError("no answer within fourteen minutes")
            time.sleep(2)
    code = 1
    log = ""
    secs = "?"
    for n, d in got.items():
        if n.endswith(".webp"):
            from PIL import Image
            o = io.BytesIO()
            Image.open(io.BytesIO(d)).save(o, "PNG", compress_level=1)
            n, d = n[:-5] + ".png", o.getvalue()
        if n.startswith("log."):
            log = d.decode(errors="replace")
        elif n.startswith("code."):
            code = int(d.split()[0]); secs = d.split()[1].decode()
        else:
            for pat, to in back.items():
                rx = re.escape(pat).replace("%", "[^/]*")
                stem = re.escape(os.path.splitext(pat)[0]).replace("%", "[^/]*")
                if re.fullmatch(rx, n) or re.match(stem, n):
                    break
            else:
                to = next(iter(back.values()), "/tmp")
            os.makedirs(to, exist_ok=True)
            open(os.path.join(to, n), "wb").write(d)
    for q, to in back.items():
        log = log.replace(".work/out/" + q.split("%")[0], os.path.join(to, q.split("%")[0]))
    sys.stdout.write(log)
    print(f"(on GitHub: {int(time.time() - t0)} s, of these {secs} s building and doing)", file=sys.stderr)
    with open("/tmp/heavy/far.log", "a") as f:
        f.write(f"{time.strftime('%H:%M:%S')} {int(time.time()-t0):4d} s, work {secs:>4} s, code {code} {name:12} {' '.join(args)[:140]}\n")
    return code

if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as e:
        print(f"far: {e}", file=sys.stderr)
        sys.exit(99)
