#!/usr/bin/env python3
"""Habits in ~/.claude/history.jsonl, the prompts typed into every Claude Code session.

Prints plain text. Run with `python3 -I analyse.py [--days N] [--project PATH]`.
Nothing leaves the machine.
"""
import argparse, collections, datetime, json, os, re, statistics

ap = argparse.ArgumentParser()
ap.add_argument("--days", type=int, default=0, help="only the last N days (0 = everything)")
ap.add_argument("--project", default="", help="only prompts typed in this project path")
ap.add_argument("--samples", type=int, default=12, help="how many prompts to quote per habit")
args = ap.parse_args()

path = os.path.expanduser("~/.claude/history.jsonl")
rows = []
for line in open(path, encoding="utf-8"):
    try:
        r = json.loads(line)
    except ValueError:
        continue
    if r.get("display"):
        rows.append(r)

if args.days:
    cutoff = (datetime.datetime.now() - datetime.timedelta(days=args.days)).timestamp() * 1000
    rows = [r for r in rows if r["timestamp"] >= cutoff]
if args.project:
    rows = [r for r in rows if r.get("project") == args.project]

slash = [r for r in rows if r["display"].startswith("/")]
real = [r for r in rows if not r["display"].startswith("/")]
texts = [r["display"] for r in real]
low = [t.lower() for t in texts]


def count(pattern):
    return sum(1 for t in low if re.search(pattern, t))


def sample(pattern, k):
    out = [t for t in texts if re.search(pattern, t.lower())]
    return out[-k:]


habits = [
    ("Starts with 'can you' (ask for the outcome instead)", r"^(can|could) you\b"),
    ("Points at 'this' / 'it' with nothing named", r"^(it|this|that|the) \b"),
    ("Vague size words (bigger, slightly, a bit, nicer)", r"\b(a (little|bit)|slightly|bigger|smaller|nicer|clearer|better looking)\b"),
    ("Several asks chained with 'also / and then'", r"\b(and also|also can you|another thing|and then (can|could|also)|as well as)\b"),
    ("Correction after the fact (no / still / didn't work)", r"^(no|nope|not)\b|still (not|doesn|isn|broken|wrong)|didn'?t work|doesn'?t work|that'?s (not|wrong)|you (broke|removed|missed)"),
    ("One-word nudges (continue / yes / ok)", r"^(continue|yes|yep|ok|okay|go|do it|proceed)\b(?!.{40})"),
    ("Names a way to verify (test, check it works, screenshot)", r"\b(test|tests|verify|check (that|it) works|make sure it works|screenshot|simulator)\b"),
    ("Points at a reference (URL, file, 'like the X page')", r"https?://|[\w/-]+\.(tsx?|swift|md|sh|json|sql|py)\b|\blike the \w+ (page|screen|one)\b|same as\b"),
    ("Asks for interview / options first", r"\b(ask me|question me|interview me|think of (multiple|different|several) ways|options? (first|before))\b"),
    ("Pastes the artifact (error, log, screenshot)", r"\[pasted text|\[image"),
]

print(f"Prompts: {len(rows)} total, {len(real)} typed, {len(slash)} slash commands")
if real:
    ts = [r["timestamp"] for r in real]
    print("From", datetime.datetime.fromtimestamp(min(ts) / 1000).date(), "to", datetime.datetime.fromtimestamp(max(ts) / 1000).date())
    words = [len(t.split()) for t in texts]
    print(f"Words per prompt: median {statistics.median(words):.0f}, 90th percentile {sorted(words)[int(len(words) * 0.9)]}")
    sessions = collections.Counter(r["sessionId"] for r in real)
    print(f"Sessions: {len(sessions)}, median {statistics.median(sessions.values()):.0f} prompts each")
    rapid = sum(1 for a, b in zip(real, real[1:]) if a["sessionId"] == b["sessionId"] and b["timestamp"] - a["timestamp"] < 120000)
    print(f"Follow-ups sent within 2 minutes of the previous prompt: {rapid} ({rapid * 100 // max(len(real), 1)}%)")
    by_month = collections.defaultdict(list)
    for r in real:
        by_month[datetime.datetime.fromtimestamp(r["timestamp"] / 1000).strftime("%Y-%m")].append(len(r["display"].split()))
    print("Median words by month:", ", ".join(f"{m} {statistics.median(v):.0f}" for m, v in sorted(by_month.items())))

print("\nHabits (share of typed prompts):")
for name, pat in habits:
    n = count(pat)
    print(f"  {n:5d}  {n * 100 // max(len(real), 1):3d}%  {name}")

print("\nSlash commands:", ", ".join(f"{c} x{n}" for c, n in collections.Counter(r["display"].split()[0] for r in slash).most_common(12)))

print("\nRecent examples per habit:")
for name, pat in habits:
    ex = sample(pat, args.samples)
    if not ex:
        continue
    print(f"\n## {name}")
    for t in ex:
        print("  -", t.replace("\n", " ")[:220])
