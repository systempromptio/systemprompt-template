#!/usr/bin/env python3
"""Write docs/ui/web-parity.tsv: one row per web file under the parity roots.

    scripts/ui/web-parity-ledger.py <web-checkout> <web-sha> [--ref <sha>] [--check]

The web repository is private and never becomes a remote here: its objects are
fetched by path for the one sha. The template side is the index, so a staged
merge is what gets measured. --ref is the web sha the template is level with
(default: extensions/ui/WEB_PARITY_REF). --check writes nothing and exits 1
when the ledger on disk differs.

States:
  same      same path, same bytes
  adapted   same path, the template's text differs on purpose (its crate
            split, its names, nothing excluded referenced)
  moved     the code lives at template_path
  pending   web changed or added it after the ref and the template has not
            taken it; template_path is set when the file has a home already
  excluded  matches scripts/web-parity-exemptions.txt

A file web changed after the ref is pending until the tree is level, which is
when <web-sha> equals the ref. scripts/web-parity-moves.txt (web path, tab,
template path) names a home that rename detection cannot find.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOTS = ["extensions/ui", "extensions/mobile", "docs/ui", "scripts/ui", "scripts/mobile"]
LEDGER = Path("docs/ui/web-parity.tsv")
REF = Path("extensions/ui/WEB_PARITY_REF")
EXEMPT = Path("scripts/web-parity-exemptions.txt")
MOVES = Path("scripts/web-parity-moves.txt")


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout


def entries(path):
    if not path.exists():
        return []
    lines = (line.rstrip("\n") for line in path.read_text().splitlines())
    return [line for line in lines if line.strip() and not line.lstrip().startswith("#")]


def exclusions():
    out, reason = [], ""
    for line in EXEMPT.read_text().splitlines():
        if line.startswith("#"):
            reason = line.lstrip("# ").rstrip(".")
        elif line.strip():
            out.append((re.compile(line.strip()), reason))
    return out


def web_tree(sha):
    tree = {}
    for line in git("ls-tree", "-r", sha, "--", *ROOTS).splitlines():
        meta, path = line.split("\t", 1)
        tree[path] = meta.split()[2]
    return tree


def index_tree():
    tree = {}
    for line in git("ls-files", "-s", "--", *ROOTS).splitlines():
        meta, path = line.split("\t", 1)
        _, blob, stage = meta.split()
        if stage in ("0", "2"):
            tree[path] = blob
    return tree


def renames(sha):
    found = {}
    out = git("diff", "--cached", "-M40%", "-l0", "--diff-filter=R", "--name-status", sha, "--", *ROOTS)
    for line in out.splitlines():
        score, old, new = line.split("\t")
        if not new.startswith("extensions/ui/generated/"):
            found[old] = (new, score[1:].lstrip("0") or "0")
    return found


def rows(sha, ref):
    web, mine = web_tree(sha), index_tree()
    level = git("rev-parse", sha).strip() == git("rev-parse", ref).strip()
    changed = set() if level else set(git("diff", "--name-only", ref, sha, "--", *ROOTS).splitlines())
    excluded = exclusions()
    detected = renames(sha)
    named = dict(line.split("\t", 1) for line in entries(MOVES))
    for path in sorted(web):
        reason = next((why for pattern, why in excluded if pattern.search(path)), None)
        if reason is not None:
            yield path, "excluded", "", reason
        elif path in mine:
            if mine[path] == web[path]:
                yield path, "same", "", ""
            elif path in changed:
                yield path, "pending", "", "web changed it after the ref"
            else:
                yield path, "adapted", "", ""
        else:
            home, note = "", ""
            if path in named:
                home = named[path]
                if home not in mine:
                    sys.exit(f"{MOVES}: {home} is not in the tree")
            elif path in detected:
                home, score = detected[path]
                note = f"similarity {score}%"
            if home and (path not in changed or mine[home] == web[path]):
                yield path, "moved", home, note
            else:
                yield path, "pending", home, note or "not in the template"


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    flags = [a for a in sys.argv[1:] if a.startswith("--")]
    if "--ref" in flags:
        sys.exit("--ref takes its sha as the next argument: put it last")
    if len(args) not in (2, 3):
        sys.exit(__doc__)
    checkout, sha = args[0], args[1]
    ref = args[2] if len(args) == 3 else REF.read_text().strip()
    git("fetch", "--quiet", "--no-tags", checkout, sha)
    sha = git("rev-parse", "FETCH_HEAD").strip()
    body = [f"# web {sha}", f"# ref {git('rev-parse', ref).strip()}", "web_path\tstate\ttemplate_path\tnote"]
    counts = {}
    for row in rows(sha, ref):
        counts[row[1]] = counts.get(row[1], 0) + 1
        body.append("\t".join(row))
    text = "\n".join(body) + "\n"
    print(" ".join(f"{state}={n}" for state, n in sorted(counts.items())))
    if "--check" in flags:
        sys.exit(0 if LEDGER.exists() and LEDGER.read_text() == text else 1)
    LEDGER.write_text(text)


if __name__ == "__main__":
    main()
