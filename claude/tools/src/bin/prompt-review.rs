//! Prints the prompting habits in `~/.claude/history.jsonl`. See `dotfiles_tools::prompt_review`.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use dotfiles_tools::prompt_review::{Options, report};

/// Habits in the prompts typed into Claude Code. Nothing leaves the machine.
#[derive(Parser)]
struct Args {
    /// Only the last N days (0 = everything)
    #[arg(long, default_value_t = 0)]
    days: u32,
    /// Only prompts typed in this project path
    #[arg(long, default_value = "")]
    project: String,
    /// How many prompts to quote per habit
    #[arg(long, default_value_t = 12)]
    samples: usize,
    /// The history file to read [default: ~/.claude/history.jsonl]
    #[arg(long)]
    history: Option<PathBuf>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let path = args.history.unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".claude/history.jsonl")
    });
    let history = match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            eprintln!("prompt-review: cannot read {}: {error}", path.display());
            return ExitCode::FAILURE;
        }
    };
    let options = Options {
        days: args.days,
        project: args.project,
        samples: args.samples,
    };
    print!(
        "{}",
        report(&history, &options, chrono::Utc::now().timestamp_millis())
    );
    ExitCode::SUCCESS
}
