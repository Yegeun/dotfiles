//! Closes the Chrome tabs a Claude session opened when that session ends.
//!
//! Each Claude session drives Chrome through its own tab group, and no session can see or
//! close another one's, so a `/clear` or an exit used to leave the group behind for good.
//!
//! * `PostToolUse` (`tabs_create_mcp`, `tabs_context_mcp`) notes every tab ID the tool
//!   answered with, beside Chrome's process ID.
//! * `SessionEnd` closes those tabs, then the tabs of sessions that died without a
//!   `SessionEnd` (killed terminal, crash) once their note is a day old.
//!
//! A tab is only closed while Chrome is the same process that handed out its ID: IDs start
//! again when Chrome restarts, and a stale one could name a tab of yours.
//!
//! State: `~/.claude/chrome-tabs/<session_id>`, lines of `<chrome pid> <tab id>`.
//! Off switch: the file `~/.claude/chrome-tabs/off`, or `CHROME_TABS_KEEP=1` for one shell.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime};

use regex::Regex;
use serde_json::Value;

/// How old the note of a session with no `SessionEnd` must be before its tabs are closed.
pub const SWEEP_AFTER: Duration = Duration::from_hours(24);

/// `"tabId":123`, `tabId 123:` and `Tab ID: 123`, however deeply quoted.
static TAB_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)tab\s*id\W{0,8}(\d{3,})").expect("valid pattern"));

/// Close by ID, never by position: a tab's position shifts as others close.
const CLOSE: &str = r#"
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
"#;

/// Where the hook keeps its notes, and what it knows about the machine right now.
pub struct World<'a> {
    /// `~/.claude/chrome-tabs`
    pub state_dir: &'a Path,
    /// `~/.claude/sessions`, where each running Claude leaves `<pid>.json`.
    pub sessions_dir: &'a Path,
    /// Chrome's process ID, if Chrome is running.
    pub chrome_pid: Option<String>,
    pub now: SystemTime,
}

/// The session ID with everything but `[A-Za-z0-9_-]` dropped, so it is safe as a file name.
#[must_use]
pub fn safe_session(id: &str) -> String {
    id.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

/// Every tab ID mentioned in a tool's answer.
#[must_use]
pub fn tab_ids(tool_response: &Value) -> BTreeSet<String> {
    let text = tool_response.to_string();
    TAB_ID
        .captures_iter(&text)
        .map(|c| c[1].to_string())
        .collect()
}

/// The (chrome pid, tab id) pairs a session left.
#[must_use]
pub fn noted(file: &Path) -> BTreeSet<(String, String)> {
    let Ok(text) = fs::read_to_string(file) else {
        return BTreeSet::new();
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            match (parts.next(), parts.next(), parts.next()) {
                (Some(pid), Some(tab), None) if digits(pid) && digits(tab) => {
                    Some((pid.to_string(), tab.to_string()))
                }
                _ => None,
            }
        })
        .collect()
}

/// Session IDs of the Claude processes still running, or `None` if that cannot be known.
#[must_use]
pub fn live_sessions(sessions_dir: &Path) -> Option<BTreeSet<String>> {
    let files: Vec<_> = fs::read_dir(sessions_dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    if files.is_empty() {
        return None;
    }
    let mut live = BTreeSet::new();
    for file in files {
        let Some(d) = fs::read_to_string(&file)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        else {
            continue;
        };
        let pid = match &d["pid"] {
            Value::Number(n) => n.as_i64().and_then(|n| i32::try_from(n).ok()),
            Value::String(s) => s.trim().parse().ok(),
            _ => None,
        };
        let (Some(pid), Some(session)) = (pid, d["sessionId"].as_str()) else {
            continue;
        };
        if is_running(pid) {
            live.insert(session.to_string());
        }
    }
    Some(live)
}

/// Whether a process exists. One that exists but is not ours to signal still counts.
fn is_running(pid: i32) -> bool {
    let Some(pid) = rustix::process::Pid::from_raw(pid).filter(|_| pid > 0) else {
        return false;
    };
    !matches!(
        rustix::process::test_kill_process(pid),
        Err(rustix::io::Errno::SRCH)
    )
}

/// Chrome's process ID, if Chrome is running.
#[must_use]
pub fn chrome_pid() -> Option<String> {
    let out = Command::new("pgrep")
        .args(["-x", "Google Chrome"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .map(str::to_string)
}

/// Acts on one hook event. Returns the tab IDs that should now be closed.
///
/// `PostToolUse` only writes the session's note; `SessionEnd` removes the notes it has dealt
/// with. Anything else, or an event with no session ID, does nothing.
#[must_use]
pub fn handle(event: &Value, world: &World) -> BTreeSet<String> {
    let session = safe_session(event["session_id"].as_str().unwrap_or_default());
    if session.is_empty() {
        return BTreeSet::new();
    }
    let path = world.state_dir.join(&session);
    match event["hook_event_name"].as_str() {
        Some("PostToolUse") => {
            note(&path, &event["tool_response"], world.chrome_pid.as_deref());
            BTreeSet::new()
        }
        Some("SessionEnd") => session_end(&session, &path, world),
        _ => BTreeSet::new(),
    }
}

/// Adds the tabs in a tool's answer to the session's note. A pair already noted is not
/// written again, so the note stays as small as the number of tabs.
fn note(path: &Path, tool_response: &Value, chrome_pid: Option<&str>) {
    let Some(pid) = chrome_pid else { return };
    let known = noted(path);
    let new = tab_ids(tool_response)
        .into_iter()
        .filter(|tab| !known.contains(&(pid.to_string(), tab.clone())))
        .map(|tab| format!("{pid} {tab}\n"))
        .collect::<Vec<_>>()
        .concat();
    if new.is_empty() {
        return;
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(new.as_bytes());
    }
}

fn session_end(session: &str, path: &Path, world: &World) -> BTreeSet<String> {
    let pid = world.chrome_pid.as_deref();
    let ours = |file: &Path| -> BTreeSet<String> {
        noted(file)
            .into_iter()
            .filter(|(chrome, _)| Some(chrome.as_str()) == pid)
            .map(|(_, tab)| tab)
            .collect()
    };
    let mut to_close = ours(path);
    let _ = fs::remove_file(path);

    // Sessions that never got a SessionEnd.
    if let (Some(live), Ok(entries)) = (
        live_sessions(world.sessions_dir),
        fs::read_dir(world.state_dir),
    ) {
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "off" || name == session || live.contains(&name) {
                continue;
            }
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| world.now.duration_since(m).ok())
                .is_some_and(|age| age >= SWEEP_AFTER);
            if !old {
                continue;
            }
            to_close.extend(ours(&entry.path()));
            let _ = fs::remove_file(entry.path());
        }
    }
    to_close
}

/// Asks Chrome to close these tabs. Detached into its own process group: `SessionEnd` gives
/// a hook very little time, and Chrome may be slow.
pub fn close(tabs: &BTreeSet<String>) {
    if tabs.is_empty() {
        return;
    }
    let _ = Command::new("osascript")
        .args(["-l", "JavaScript", "-e", CLOSE])
        .args(tabs)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();
}
