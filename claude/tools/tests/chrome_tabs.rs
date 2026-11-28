//! The hook's bookkeeping, against a temporary state directory. Nothing here touches Chrome.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use dotfiles_tools::chrome_tabs::{SWEEP_AFTER, World, handle, noted, safe_session, tab_ids};
use serde_json::{Value, json};
use tempfile::TempDir;

struct Dirs {
    _root: TempDir,
    state: std::path::PathBuf,
    sessions: std::path::PathBuf,
}

fn dirs() -> Dirs {
    let root = TempDir::new().unwrap();
    let state = root.path().join("chrome-tabs");
    let sessions = root.path().join("sessions");
    fs::create_dir_all(&state).unwrap();
    fs::create_dir_all(&sessions).unwrap();
    Dirs {
        _root: root,
        state,
        sessions,
    }
}

fn world<'a>(d: &'a Dirs, chrome: Option<&str>, now: SystemTime) -> World<'a> {
    World {
        state_dir: &d.state,
        sessions_dir: &d.sessions,
        chrome_pid: chrome.map(str::to_string),
        now,
    }
}

fn tool(session: &str, response: &Value) -> Value {
    json!({"hook_event_name": "PostToolUse", "session_id": session, "tool_response": response})
}

fn end(session: &str) -> Value {
    json!({"hook_event_name": "SessionEnd", "session_id": session})
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(ToString::to_string).collect()
}

fn lines(file: &Path) -> Vec<String> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// A session file for a process that is running (this test) or one that cannot be (pid 0).
fn session_file(d: &Dirs, name: &str, pid: u32, session: &str) {
    fs::write(
        d.sessions.join(format!("{name}.json")),
        json!({"pid": pid, "sessionId": session}).to_string(),
    )
    .unwrap();
}

#[test]
fn tab_ids_are_found_in_every_shape_the_tools_answer_with() {
    assert_eq!(tab_ids(&json!({"tabId": 1_234_567})), set(&["1234567"]));
    assert_eq!(
        tab_ids(&json!([{"type": "text", "text": "{\"tabId\": 111222, \"url\": \"x\"}"}])),
        set(&["111222"])
    );
    assert_eq!(
        tab_ids(&json!("Tab ID: 555 opened. tabId 666: about:blank")),
        set(&["555", "666"])
    );
    // Short numbers are not tab IDs, and neither is a number with no "tab id" before it.
    assert_eq!(tab_ids(&json!({"tabId": 12, "windowId": 98765})), set(&[]));
}

#[test]
fn a_session_id_cannot_escape_the_state_directory() {
    assert_eq!(safe_session("../../etc/passwd"), "etcpasswd");
    assert_eq!(safe_session("abc-DEF_123"), "abc-DEF_123");
}

#[test]
fn tabs_are_noted_once_each_beside_chromes_pid() {
    let d = dirs();
    let w = world(&d, Some("4242"), SystemTime::now());
    assert!(handle(&tool("s1", &json!({"tabId": 1001})), &w).is_empty());
    let _ = handle(
        &tool("s1", &json!({"tabs": [{"tabId": 1001}, {"tabId": 1002}]})),
        &w,
    );
    let _ = handle(
        &tool("s1", &json!({"tabs": [{"tabId": 1001}, {"tabId": 1002}]})),
        &w,
    );
    assert_eq!(lines(&d.state.join("s1")), ["4242 1001", "4242 1002"]);
}

#[test]
fn nothing_is_noted_while_chrome_is_not_running() {
    let d = dirs();
    let _ = handle(
        &tool("s1", &json!({"tabId": 1001})),
        &world(&d, None, SystemTime::now()),
    );
    assert!(!d.state.join("s1").exists());
}

#[test]
fn session_end_closes_this_sessions_tabs_and_forgets_them() {
    let d = dirs();
    let w = world(&d, Some("4242"), SystemTime::now());
    let _ = handle(&tool("s1", &json!({"tabId": 1001})), &w);
    let _ = handle(&tool("other", &json!({"tabId": 2002})), &w);
    session_file(&d, "a", std::process::id(), "other");
    assert_eq!(handle(&end("s1"), &w), set(&["1001"]));
    assert!(!d.state.join("s1").exists());
    assert!(d.state.join("other").exists());
}

#[test]
fn tabs_noted_under_an_earlier_chrome_are_never_closed() {
    let d = dirs();
    fs::write(d.state.join("s1"), "1111 1001\n4242 1002\nrubbish line\n").unwrap();
    assert_eq!(
        noted(&d.state.join("s1")).len(),
        2,
        "the rubbish line is skipped"
    );
    let w = world(&d, Some("4242"), SystemTime::now());
    assert_eq!(handle(&end("s1"), &w), set(&["1002"]));
    assert!(!d.state.join("s1").exists());
}

#[test]
fn a_dead_sessions_tabs_are_swept_only_once_the_note_is_a_day_old() {
    let d = dirs();
    fs::write(d.state.join("dead"), "4242 3003\n").unwrap();
    fs::write(d.state.join("alive"), "4242 4004\n").unwrap();
    fs::write(d.state.join("off-not-this"), "4242 5005\n").unwrap();
    session_file(&d, "a", std::process::id(), "alive");
    session_file(&d, "b", 0, "dead");

    let soon = SystemTime::now() + Duration::from_secs(60);
    assert!(handle(&end("s1"), &world(&d, Some("4242"), soon)).is_empty());
    assert!(d.state.join("dead").exists());

    let later = SystemTime::now() + SWEEP_AFTER + Duration::from_secs(60);
    assert_eq!(
        handle(&end("s1"), &world(&d, Some("4242"), later)),
        set(&["3003", "5005"])
    );
    assert!(!d.state.join("dead").exists());
    assert!(
        d.state.join("alive").exists(),
        "a running session keeps its note"
    );
}

#[test]
fn nothing_is_swept_when_the_running_sessions_are_unknown() {
    let d = dirs();
    fs::write(d.state.join("dead"), "4242 3003\n").unwrap();
    let later = SystemTime::now() + SWEEP_AFTER + Duration::from_secs(60);
    assert!(handle(&end("s1"), &world(&d, Some("4242"), later)).is_empty());
    assert!(d.state.join("dead").exists());
}

#[test]
fn the_off_file_is_never_treated_as_a_session() {
    let d = dirs();
    fs::write(d.state.join("off"), "4242 9009\n").unwrap();
    session_file(&d, "a", std::process::id(), "alive");
    let later = SystemTime::now() + SWEEP_AFTER + Duration::from_secs(60);
    assert!(handle(&end("s1"), &world(&d, Some("4242"), later)).is_empty());
    assert!(d.state.join("off").exists());
}

#[test]
fn other_events_and_events_with_no_session_do_nothing() {
    let d = dirs();
    let w = world(&d, Some("4242"), SystemTime::now());
    assert!(handle(&json!({"hook_event_name": "Stop", "session_id": "s1"}), &w).is_empty());
    assert!(handle(&json!({"hook_event_name": "SessionEnd"}), &w).is_empty());
    assert_eq!(fs::read_dir(&d.state).unwrap().count(), 0);
}
