//! Registers the hooks in `claude/hooks.json` in `~/.claude/settings.json`.
//!
//! `settings.json` stays out of the dotfiles repo (it holds machine and project specifics),
//! so only the hook entries are merged in, once each, by command. Commands the repo used to
//! register and no longer has are taken out again.

use serde_json::{Map, Value};

/// What a merge did to the settings.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: usize,
    pub removed: usize,
}

fn commands(group: &Value) -> impl Iterator<Item = &str> {
    group["hooks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|h| h["command"].as_str())
}

/// Adds each wanted hook group whose command is not registered yet, and removes every hook
/// whose command is retired. Everything else in the settings is left exactly as it was.
pub fn merge(settings: &mut Value, wanted: &Value, retired: &[String]) -> Changes {
    let mut changes = Changes::default();
    if !settings.is_object() {
        *settings = Value::Object(Map::new());
    }
    let Some(root) = settings.as_object_mut() else {
        return changes;
    };
    let hooks = root
        .entry("hooks")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(hooks) = hooks.as_object_mut() else {
        return changes;
    };

    for groups in hooks.values_mut().filter_map(Value::as_array_mut) {
        for group in groups.iter_mut() {
            if let Some(list) = group["hooks"].as_array_mut() {
                let before = list.len();
                list.retain(|h| {
                    h["command"]
                        .as_str()
                        .is_none_or(|c| !retired.iter().any(|r| r == c))
                });
                changes.removed += before - list.len();
            }
        }
        groups.retain(|g| g["hooks"].as_array().is_none_or(|list| !list.is_empty()));
    }
    hooks.retain(|_, groups| groups.as_array().is_none_or(|g| !g.is_empty()));

    for (event, groups) in wanted.as_object().into_iter().flatten() {
        let have = hooks
            .entry(event.as_str())
            .or_insert_with(|| Value::Array(Vec::new()));
        let Some(have) = have.as_array_mut() else {
            continue;
        };
        for group in groups.as_array().into_iter().flatten() {
            let present = commands(group).any(|c| have.iter().flat_map(commands).any(|h| h == c));
            if !present {
                have.push(group.clone());
                changes.added += 1;
            }
        }
    }
    if hooks.is_empty() {
        root.remove("hooks");
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn group(command: &str) -> Value {
        json!({"hooks": [{"type": "command", "command": command}]})
    }

    #[test]
    fn adds_once_and_keeps_what_was_there() {
        let mut settings = json!({"model": "x", "hooks": {"Stop": [group("mine")]}});
        let wanted = json!({"Stop": [group("ours")], "SessionEnd": [group("ours")]});
        assert_eq!(
            merge(&mut settings, &wanted, &[]),
            Changes {
                added: 2,
                removed: 0
            }
        );
        assert_eq!(merge(&mut settings, &wanted, &[]), Changes::default());
        assert_eq!(settings["model"], "x");
        assert_eq!(
            settings["hooks"]["Stop"],
            json!([group("mine"), group("ours")])
        );
    }

    #[test]
    fn retired_commands_are_removed_with_their_empty_groups() {
        let mut settings = json!({"hooks": {
            "Stop": [group("old")],
            "SessionEnd": [group("old"), group("mine")],
        }});
        let changes = merge(&mut settings, &json!({}), &["old".to_string()]);
        assert_eq!(
            changes,
            Changes {
                added: 0,
                removed: 2
            }
        );
        assert_eq!(settings, json!({"hooks": {"SessionEnd": [group("mine")]}}));
    }

    #[test]
    fn settings_that_do_not_exist_yet_are_created() {
        let mut settings = Value::Null;
        merge(&mut settings, &json!({"Stop": [group("ours")]}), &[]);
        assert_eq!(settings, json!({"hooks": {"Stop": [group("ours")]}}));
    }
}
