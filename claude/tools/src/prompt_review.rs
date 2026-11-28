//! Habits in `~/.claude/history.jsonl`, the prompts typed into every Claude Code session.
//!
//! Prints plain text for the `/prompt-review` skill to judge. Nothing leaves the machine.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::LazyLock;

use chrono::{Local, TimeZone};
use regex::Regex;
use serde_json::Value;

pub struct Options {
    /// Only the last N days. 0 means everything.
    pub days: u32,
    /// Only prompts typed in this project path. Empty means every project.
    pub project: String,
    /// How many prompts to quote per habit.
    pub samples: usize,
}

struct Row {
    display: String,
    timestamp: i64,
    session: String,
    project: String,
}

/// A habit and how to spot it in a lower-cased prompt.
struct Habit {
    name: &'static str,
    pattern: Regex,
    /// The match must not be followed by this many characters on the same line: it only
    /// counts when the prompt is little more than the matched word.
    not_followed_by: Option<usize>,
}

impl Habit {
    fn matches(&self, lower: &str) -> bool {
        let Some(found) = self.pattern.find(lower) else {
            return false;
        };
        self.not_followed_by.is_none_or(|limit| {
            let rest: Vec<char> = lower[found.end()..].chars().take(limit).collect();
            rest.len() < limit || rest.contains(&'\n')
        })
    }
}

static HABITS: LazyLock<Vec<Habit>> = LazyLock::new(|| {
    let habit = |name, pattern: &str, not_followed_by| Habit {
        name,
        pattern: Regex::new(pattern).expect("valid pattern"),
        not_followed_by,
    };
    vec![
        habit(
            "Starts with 'can you' (ask for the outcome instead)",
            r"^(can|could) you\b",
            None,
        ),
        habit(
            "Points at 'this' / 'it' with nothing named",
            r"^(it|this|that|the) \b",
            None,
        ),
        habit(
            "Vague size words (bigger, slightly, a bit, nicer)",
            r"\b(a (little|bit)|slightly|bigger|smaller|nicer|clearer|better looking)\b",
            None,
        ),
        habit(
            "Several asks chained with 'also / and then'",
            r"\b(and also|also can you|another thing|and then (can|could|also)|as well as)\b",
            None,
        ),
        habit(
            "Correction after the fact (no / still / didn't work)",
            r"^(no|nope|not)\b|still (not|doesn|isn|broken|wrong)|didn'?t work|doesn'?t work|that'?s (not|wrong)|you (broke|removed|missed)",
            None,
        ),
        habit(
            "One-word nudges (continue / yes / ok)",
            r"^(continue|yes|yep|ok|okay|go|do it|proceed)\b",
            Some(40),
        ),
        habit(
            "Names a way to verify (test, check it works, screenshot)",
            r"\b(test|tests|verify|check (that|it) works|make sure it works|screenshot|simulator)\b",
            None,
        ),
        habit(
            "Points at a reference (URL, file, 'like the X page')",
            r"https?://|[\w/-]+\.(tsx?|swift|md|sh|json|sql|py)\b|\blike the \w+ (page|screen|one)\b|same as\b",
            None,
        ),
        habit(
            "Asks for interview / options first",
            r"\b(ask me|question me|interview me|think of (multiple|different|several) ways|options? (first|before))\b",
            None,
        ),
        habit(
            "Pastes the artifact (error, log, screenshot)",
            r"\[pasted text|\[image",
            None,
        ),
    ]
});

/// The rows worth reading: valid JSON objects with a prompt and a time. A line that is not
/// one is skipped, never fatal.
fn rows(history: &str) -> Vec<Row> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    history
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|r| {
            let display = r["display"].as_str().filter(|d| !d.is_empty())?.to_string();
            Some(Row {
                display,
                timestamp: r["timestamp"].as_i64()?,
                session: text(&r["sessionId"]),
                project: text(&r["project"]),
            })
        })
        .collect()
}

/// The median, rounded to a whole number with halves going to the even neighbour.
fn median(values: &mut [usize]) -> usize {
    values.sort_unstable();
    let n = values.len();
    if n == 0 {
        return 0;
    }
    if n % 2 == 1 {
        return values[n / 2];
    }
    let sum = values[n / 2 - 1] + values[n / 2];
    let half = sum / 2;
    if sum % 2 == 1 && half % 2 == 1 {
        half + 1
    } else {
        half
    }
}

fn local(timestamp_ms: i64) -> chrono::DateTime<Local> {
    Local
        .timestamp_millis_opt(timestamp_ms)
        .single()
        .unwrap_or_default()
}

fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The size and pace of the prompts: dates, lengths, sessions, quick follow-ups.
fn numbers(out: &mut String, real: &[&Row]) {
    let first = real.iter().map(|r| r.timestamp).min().unwrap_or_default();
    let last = real.iter().map(|r| r.timestamp).max().unwrap_or_default();
    writeln!(
        out,
        "From {} to {}",
        local(first).date_naive(),
        local(last).date_naive()
    )
    .unwrap();

    let mut counts: Vec<usize> = real.iter().map(|r| words(&r.display)).collect();
    let middle = median(&mut counts);
    writeln!(
        out,
        "Words per prompt: median {middle}, 90th percentile {}",
        counts[counts.len() * 9 / 10]
    )
    .unwrap();

    let mut sessions: BTreeMap<&str, usize> = BTreeMap::new();
    for r in real {
        *sessions.entry(&r.session).or_default() += 1;
    }
    let mut sizes: Vec<usize> = sessions.values().copied().collect();
    writeln!(
        out,
        "Sessions: {}, median {} prompts each",
        sessions.len(),
        median(&mut sizes)
    )
    .unwrap();

    let rapid = real
        .windows(2)
        .filter(|w| w[0].session == w[1].session && w[1].timestamp - w[0].timestamp < 120_000)
        .count();
    writeln!(
        out,
        "Follow-ups sent within 2 minutes of the previous prompt: {rapid} ({}%)",
        rapid * 100 / real.len()
    )
    .unwrap();

    let mut by_month: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for r in real {
        by_month
            .entry(local(r.timestamp).format("%Y-%m").to_string())
            .or_default()
            .push(words(&r.display));
    }
    let months: Vec<String> = by_month
        .iter_mut()
        .map(|(month, counts)| format!("{month} {}", median(counts)))
        .collect();
    writeln!(out, "Median words by month: {}", months.join(", ")).unwrap();
}

/// The whole report, as plain text.
///
/// # Panics
///
/// Never in practice: writing to a `String` cannot fail.
#[must_use]
pub fn report(history: &str, options: &Options, now_ms: i64) -> String {
    let mut all = rows(history);
    if options.days > 0 {
        let cutoff = now_ms - i64::from(options.days) * 24 * 60 * 60 * 1000;
        all.retain(|r| r.timestamp >= cutoff);
    }
    if !options.project.is_empty() {
        all.retain(|r| r.project == options.project);
    }
    let (slash, real): (Vec<&Row>, Vec<&Row>) =
        all.iter().partition(|r| r.display.starts_with('/'));
    let low: Vec<String> = real.iter().map(|r| r.display.to_lowercase()).collect();
    let share = |n: usize| n * 100 / real.len().max(1);

    let mut out = String::new();
    writeln!(
        out,
        "Prompts: {} total, {} typed, {} slash commands",
        all.len(),
        real.len(),
        slash.len()
    )
    .unwrap();

    if !real.is_empty() {
        numbers(&mut out, &real);
    }

    writeln!(out, "\nHabits (share of typed prompts):").unwrap();
    for habit in HABITS.iter() {
        let n = low.iter().filter(|t| habit.matches(t)).count();
        writeln!(out, "  {n:5}  {:3}%  {}", share(n), habit.name).unwrap();
    }

    // Most used first; commands used equally often stay in the order they first appeared.
    let mut commands: Vec<(&str, usize)> = Vec::new();
    for r in &slash {
        let command = r.display.split_whitespace().next().unwrap_or_default();
        match commands.iter_mut().find(|(c, _)| *c == command) {
            Some((_, n)) => *n += 1,
            None => commands.push((command, 1)),
        }
    }
    commands.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let commands: Vec<String> = commands
        .iter()
        .take(12)
        .map(|(c, n)| format!("{c} x{n}"))
        .collect();
    writeln!(out, "\nSlash commands: {}", commands.join(", ")).unwrap();

    writeln!(out, "\nRecent examples per habit:").unwrap();
    for habit in HABITS.iter() {
        let matching: Vec<&str> = real
            .iter()
            .zip(&low)
            .filter(|(_, lower)| habit.matches(lower))
            .map(|(r, _)| r.display.as_str())
            .collect();
        if matching.is_empty() {
            continue;
        }
        writeln!(out, "\n## {}", habit.name).unwrap();
        for text in &matching[matching.len().saturating_sub(options.samples)..] {
            let line: String = text.replace('\n', " ").chars().take(220).collect();
            writeln!(out, "  - {line}").unwrap();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_rounds_halves_to_even() {
        assert_eq!(median(&mut [1, 2]), 2); // 1.5
        assert_eq!(median(&mut [2, 3]), 2); // 2.5
        assert_eq!(median(&mut [3, 1, 2]), 2);
        assert_eq!(median(&mut []), 0);
    }

    #[test]
    fn a_nudge_only_counts_when_the_prompt_is_short() {
        let nudge = &HABITS[5];
        assert!(nudge.matches("yes"));
        assert!(nudge.matches("ok do that"));
        assert!(!nudge.matches("okay so the thing I actually wanted was a different layout"));
        assert!(nudge.matches("yes\nand here is a much longer second line of explanation, see"));
        assert!(!nudge.matches("going"));
    }

    #[test]
    fn broken_lines_are_skipped() {
        let history = "not json\n[1,2]\n{\"display\":\"\"}\n{\"display\":\"hi\"}\n\
                       {\"display\":\"fix it\",\"timestamp\":1,\"sessionId\":\"a\"}\n";
        let options = Options {
            days: 0,
            project: String::new(),
            samples: 12,
        };
        assert!(report(history, &options, 0).starts_with("Prompts: 1 total, 1 typed, 0 slash"));
    }
}
