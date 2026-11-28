//! Merges `claude/hooks.json` into `~/.claude/settings.json`. See `dotfiles_tools::hooks_merge`.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use dotfiles_tools::hooks_merge::merge;
use serde_json::Value;

/// Registers the hooks this repo ships, and removes the ones it has retired.
#[derive(Parser)]
struct Args {
    /// The hooks to register: `{event: [groups]}`, the shape of `hooks` in settings.json
    wanted: PathBuf,
    /// The settings file to update
    settings: PathBuf,
    /// A file of commands to remove, one per line (blank lines and `#` comments skipped)
    #[arg(long)]
    retired: Option<PathBuf>,
}

fn run(args: &Args) -> Result<String, String> {
    let read = |path: &PathBuf| {
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
    let parse = |path: &PathBuf, text: &str| {
        serde_json::from_str::<Value>(text).map_err(|e| format!("{}: {e}", path.display()))
    };
    let wanted = parse(&args.wanted, &read(&args.wanted)?)?;
    let retired: Vec<String> = match &args.retired {
        Some(path) => read(path)?
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect(),
        None => Vec::new(),
    };
    let mut settings = if args.settings.exists() {
        parse(&args.settings, &read(&args.settings)?)?
    } else {
        Value::Null
    };
    let changes = merge(&mut settings, &wanted, &retired);
    if changes.added + changes.removed > 0 {
        // Written beside the real file and renamed, so a crash never leaves half a file.
        let tmp = args.settings.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
        fs::write(&tmp, text + "\n").map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
        fs::rename(&tmp, &args.settings).map_err(|e| e.to_string())?;
    }
    Ok(format!(
        "✓ hooks registered in settings.json ({} added, {} retired)",
        changes.added, changes.removed
    ))
}

fn main() -> ExitCode {
    match run(&Args::parse()) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("claude-hooks: {error}");
            ExitCode::FAILURE
        }
    }
}
