#!/usr/bin/env bash
# Chrome tabs: closes the tabs a Claude session opened when that session ends.
#
# Each Claude session drives Chrome through its own tab group, and no session
# can see or close another one's. So a /clear or an exit used to leave the
# group behind for good. This hook ties the tabs to the session's life:
#
#   PostToolUse (tabs_create_mcp, tabs_context_mcp)
#       notes every tab ID the tool answered with, beside Chrome's process ID.
#   SessionEnd (/clear, exit, resume, logout)
#       closes those tabs through AppleScript, then closes the tabs of
#       sessions that died without a SessionEnd (killed terminal, crash)
#       once their note is a day old.
#
# A tab is only closed while Chrome is the same process that handed out its
# ID: IDs start again when Chrome restarts, and a stale one could name a tab
# of yours.
#
# State:   ~/.claude/chrome-tabs/<session_id>   lines of "<chrome pid> <tab id>"
# Config:  ~/.claude/chrome-tabs/off    exists = tabs are left open (touch / rm it)
#          CHROME_TABS_KEEP=1           same, for one shell
#
# Wired from ~/.claude/settings.json by ~/dotfiles/setup-claude.sh.

set -uo pipefail

DIR="$HOME/.claude/chrome-tabs"
mkdir -p "$DIR"
[ "${CHROME_TABS_KEEP:-0}" = "1" ] && exit 0
[ -f "$DIR/off" ] && exit 0

PY=$(cat <<'EOF'
import glob, json, os, re, subprocess, sys, time

state_dir = sys.argv[1]
SWEEP_AFTER_SECONDS = 24 * 60 * 60

try:
    data = json.load(sys.stdin)
except Exception:
    sys.exit(0)

session = re.sub(r"[^A-Za-z0-9_-]", "", data.get("session_id") or "")
event = data.get("hook_event_name") or ""
if not session:
    sys.exit(0)
path = os.path.join(state_dir, session)


def chrome_pid():
    try:
        out = subprocess.run(
            ["pgrep", "-x", "Google Chrome"], capture_output=True, text=True, timeout=2
        ).stdout.split()
    except Exception:
        return ""
    return out[0] if out else ""


def noted(file):
    """The (chrome pid, tab id) pairs a session left."""
    pairs = set()
    try:
        with open(file, encoding="utf-8") as f:
            for line in f:
                parts = line.split()
                if len(parts) == 2 and all(p.isdigit() for p in parts):
                    pairs.add((parts[0], parts[1]))
    except OSError:
        pass
    return pairs


def live_sessions():
    """Session IDs of the Claude processes still running, or None if unknown."""
    files = glob.glob(os.path.expanduser("~/.claude/sessions/*.json"))
    if not files:
        return None
    live = set()
    for file in files:
        try:
            with open(file, encoding="utf-8") as f:
                d = json.load(f)
            process, session_id = int(d["pid"]), str(d["sessionId"])
        except Exception:
            continue
        try:
            os.kill(process, 0)
        except ProcessLookupError:
            continue
        except OSError:
            pass  # running, just not ours to signal
        live.add(session_id)
    return live


# Close by ID, never by position: a tab's position shifts as others close.
CLOSE = """
function run(argv) {
  const want = new Set(argv.map(String));
  const chrome = Application("Google Chrome");
  if (!chrome.running()) return;
  chrome.windows().forEach(w => {
    let ids = [];
    try { ids = w.tabs.id(); } catch (e) { return; }
    ids.filter(id => want.has(String(id))).forEach(id => {
      try { w.tabs.byId(id).close(); } catch (e) {}
    });
  });
}
"""


def close(tab_ids):
    if not tab_ids:
        return
    # Detached: SessionEnd gives a hook very little time, and Chrome may be slow.
    subprocess.Popen(
        ["osascript", "-l", "JavaScript", "-e", CLOSE, *sorted(tab_ids)],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        start_new_session=True,
    )


if event == "PostToolUse":
    text = json.dumps(data.get("tool_response"))
    # '"tabId":123', 'tabId 123:' and 'Tab ID: 123', however deeply quoted.
    ids = sorted(set(re.findall(r"tab\s*id\W{0,8}(\d{3,})", text, re.I)))
    pid = chrome_pid()
    if ids and pid:
        with open(path, "a", encoding="utf-8") as f:
            for tab_id in ids:
                f.write(f"{pid} {tab_id}\n")
    sys.exit(0)

if event != "SessionEnd":
    sys.exit(0)

pid = chrome_pid()
to_close = {tab for chrome, tab in noted(path) if chrome == pid}
try:
    os.remove(path)
except OSError:
    pass

# Sessions that never got a SessionEnd.
live = live_sessions()
if live is not None:
    now = time.time()
    for file in glob.glob(os.path.join(state_dir, "*")):
        name = os.path.basename(file)
        if name in ("off", session) or name in live:
            continue
        try:
            if now - os.path.getmtime(file) < SWEEP_AFTER_SECONDS:
                continue
        except OSError:
            continue
        to_close |= {tab for chrome, tab in noted(file) if chrome == pid}
        try:
            os.remove(file)
        except OSError:
            pass

if pid:
    close(to_close)
EOF
)

exec python3 -I -c "$PY" "$DIR"
