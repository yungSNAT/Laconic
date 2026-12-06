"""Deterministic comparison driver: runs laconic-check 0.8.0 on the fixed cases in ROW.md.

Usage: python3 -I run.py BIN BRIEFS HELDOUT STYLE_TSV BEFORE_AFTER WORKDIR
Writes WORKDIR/results.tsv, WORKDIR/summary.json and WORKDIR/raw.log.
"""
import collections
import csv
import json
import os
import re
import subprocess
import sys

BIN, BRIEFS, HELD, STYLE, BA, WORK = sys.argv[1:7]
FAILING = {
    "us-spelling", "word-choice", "double-quotes", "symbol-space", "serial-comma", "em-dash",
    "hyphen", "number-word", "date", "weekday", "time", "latin", "closer", "stock-phrase",
    "staged-contrast", "reveal-question", "residue", "broken-anchor", "broken-link",
}
BEFORE_SPANS = {
    "P3": ["navigate the complexities", "ever-changing market landscape"],
    "P1": ["delve into", "unpack"],
    "P2": ["This underscores"],
    "P4": ["leveraging our learnings", "synergies", "holistic approach"],
    "P6": ["Moreover", "Additionally"],
    "P8": ["powerful opportunity to lean into our strengths"],
    "P13": ["fundamentally reshape"],
    "P9": ["Ultimately, the goal is to build a more resilient"],
}
FIND = re.compile(r"^(.*?):(\d+):(\d+): ([a-z0-9-]+): ")
os.makedirs(WORK, exist_ok=True)
log = open(os.path.join(WORK, "raw.log"), "w", encoding="utf-8")
rows = []


def parse(path):
    recs, cur = [], {}
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("#"):
            continue
        if not line.strip():
            if cur:
                recs.append(cur)
            cur = {}
            continue
        key, _, val = line.partition(": ")
        cur[key] = val
    if cur:
        recs.append(cur)
    return recs


def write(name, text):
    path = os.path.join(WORK, name + ".md")
    with open(path, "w", encoding="utf-8") as f:
        f.write(text + "\n")
    return path


def run(args, tag):
    p = subprocess.run([BIN] + args, capture_output=True, text=True)
    log.write(f"### {tag} exit {p.returncode}\n{p.stdout}{p.stderr}\n")
    return p.returncode, p.stdout + p.stderr


def lint(name, text):
    rc, out = run(["lint", write(name, text)], "lint " + name)
    found = []
    for line in out.splitlines():
        m = FIND.match(line)
        if m:
            found.append((int(m.group(2)), int(m.group(3)), m.group(4)))
    fails = any(r in FAILING for _, _, r in found)
    if (rc == 1) != fails:
        rows.append(["consistency", name, "", f"rc={rc} failing_findings={fails}", ""])
    return rc, found


def rules(found):
    return collections.Counter(r for _, _, r in found)


briefs = parse(BRIEFS) + parse(HELD)
assert len(briefs) == 60, len(briefs)
byid = {b["id"]: b for b in briefs}
summary = collections.defaultdict(lambda: collections.Counter())

# Classes 1 and 2.
for b in briefs:
    o = write(f"o-{b['id']}", b["original"])
    for kind, key in (("meaning", "meaning"), ("paraphrase", "paraphrase")):
        e = write(f"{kind[0]}-{b['id']}", b[key])
        res = []
        for cmd in ("preserve", "diff"):
            rc, _ = run([cmd, o, e], f"{cmd} {kind} {b['id']}")
            flag = rc != 0
            res.append("flag" if rc == 1 else ("pass" if rc == 0 else f"err{rc}"))
            cls = "1-changed-fact" if kind == "meaning" else "2-faithful"
            summary[f"{cls}|{cmd}"]["cases"] += 1
            summary[f"{cls}|{cmd}"]["flagged"] += 1 if rc == 1 else 0
            summary[f"{cls}|{cmd}|{b['class']}"]["cases"] += 1
            summary[f"{cls}|{cmd}|{b['class']}"]["flagged"] += 1 if rc == 1 else 0
            if rc not in (0, 1):
                summary[f"{cls}|{cmd}"]["errors"] += 1
        rows.append([kind, b["id"], b["class"], " ".join(res), b["expect"]])

# Class 3b: clean prose alone.
for b in briefs:
    for kind in ("original", "paraphrase"):
        rc, found = lint(f"lint-{kind}-{b['id']}", b[kind])
        strict, lenient = len(found) > 0, rc != 0
        summary["3b"]["cases"] += 1
        summary["3b"]["strict_fa"] += strict
        summary["3b"]["lenient_fa"] += lenient
        if found or rc:
            rows.append(["3b", f"{kind}-{b['id']}", "", f"rc={rc}", ";".join(f"{l}:{c}:{r}" for l, c, r in found)])

# Classes 3a and 3c: seeded cases against their host.
for case in csv.DictReader(open(STYLE, encoding="utf-8"), delimiter="\t"):
    host = byid[case["host"]]["original"]
    seed = case["text"].replace("\\n", "\n")
    text = host + " " + seed if case["mode"] == "append" else host + "\n\n" + seed
    hrc, hfound = lint(f"host-{case['id']}", host)
    rc, found = lint(f"seed-{case['id']}", text)
    rise = [r for r, n in rules(found).items() if n > rules(hfound)[r]]
    fail_rise = [r for r in rise if r in FAILING]
    cls = "3a" if case["expect"] == "flag" else "3c"
    summary[cls]["cases"] += 1
    if cls == "3a":
        strict = bool(fail_rise) and rc == 1
        lenient = bool(rise)
        summary[cls]["strict_catch"] += strict
        summary[cls]["lenient_catch"] += lenient
    else:
        strict, lenient = bool(rise), bool(fail_rise)
        summary[cls]["strict_fa"] += strict
        summary[cls]["lenient_fa"] += lenient
    rows.append([cls, case["id"], case["rival_rule"], f"rc={rc} strict={int(strict)} lenient={int(lenient)}",
                 "rise=" + ",".join(rise)])

# Class 3d: the rival's before-after example.
lines = [l.rstrip("\r\n") for l in open(BA, encoding="utf-8")]
i_b = lines.index("## Before (AI slop)")
i_a = lines.index("## After (human-written)")
before = "\n".join(lines[i_b + 2:i_a]).strip("\n")
after = "\n".join(lines[i_a + 2:]).strip("\n")
after = after.split("\n## ")[0].strip("\n")
brc, bfound = lint("rival-before", before)
blines = before.split("\n")


def hits(line_no, c0, c1, strict):
    return any(l == line_no and c0 <= c <= c1 and (not strict or r in FAILING) for l, c, r in bfound)


for mode in ("strict", "lenient"):
    s = mode == "strict"
    caught = {}
    for pat, phrases in BEFORE_SPANS.items():
        ok = True
        for ph in phrases:
            ln = next(n for n, t in enumerate(blines, 1) if ph in t)
            c0 = blines[ln - 1].index(ph) + 1
            ok &= hits(ln, c0, c0 + len(ph) - 1, s)
        caught[pat] = ok
    bullets = [n for n, t in enumerate(blines, 1) if t.startswith("- **")]
    caught["P7"] = any(l in bullets and (not s or r in FAILING) for l, _, r in bfound)
    paras = [n for n, t in enumerate(blines, 1) if t.startswith(("As we navigate", "Moreover,"))]
    caught["P10"] = all(any(l == p and (not s or r in FAILING) for l, _, r in bfound) for p in paras)
    summary["3d-before"][f"{mode}_catch"] = sum(caught.values())
    summary["3d-before"]["cases"] = len(caught)
    rows.append(["3d-before", mode, "", json.dumps(caught), ""])
rows.append(["3d-before-findings", "", "", f"rc={brc}", ";".join(f"{l}:{c}:{r}" for l, c, r in bfound)])
arc, afound = lint("rival-after", after)
summary["3d-after"]["cases"] = 1
summary["3d-after"]["strict_fa"] = int(bool(afound))
summary["3d-after"]["lenient_fa"] = int(arc != 0)
rows.append(["3d-after", "", "", f"rc={arc}", ";".join(f"{l}:{c}:{r}" for l, c, r in afound)])

with open(os.path.join(WORK, "results.tsv"), "w", encoding="utf-8", newline="") as f:
    csv.writer(f, delimiter="\t").writerows(rows)
json.dump({k: dict(v) for k, v in summary.items()}, open(os.path.join(WORK, "summary.json"), "w"), indent=1, sort_keys=True)
print(json.dumps({k: dict(v) for k, v in sorted(summary.items()) if k.count("|") < 2 or True}, sort_keys=True))
