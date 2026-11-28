//! The Claude Code hook: reads one hook event on stdin. See `dotfiles_tools::chrome_tabs`.

use std::io::Read;
use std::path::PathBuf;
use std::time::SystemTime;

use dotfiles_tools::chrome_tabs::{World, chrome_pid, close, handle};

fn main() {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return;
    };
    let state_dir = home.join(".claude/chrome-tabs");
    let _ = std::fs::create_dir_all(&state_dir);
    if std::env::var("CHROME_TABS_KEEP").is_ok_and(|v| v == "1") || state_dir.join("off").exists() {
        return;
    }
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        return;
    }
    let Ok(event) = serde_json::from_str(&input) else {
        return;
    };
    let world = World {
        state_dir: &state_dir,
        sessions_dir: &home.join(".claude/sessions"),
        chrome_pid: chrome_pid(),
        now: SystemTime::now(),
    };
    close(&handle(&event, &world));
}
