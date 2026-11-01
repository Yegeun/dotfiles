---
name: prompt-review
description: Review how the user prompts Claude Code, from ~/.claude/history.jsonl, and coach them on the habits that would improve results most. Use when the user asks how they could prompt better, for a prompt review or prompt analysis, or invokes /prompt-review (optionally with --days N or --project PATH).
---

You are reviewing the user's own prompting, not Claude's answers. The data is local: every prompt typed into Claude Code, in `~/.claude/history.jsonl`.

## Steps

1. Run the analysis, passing through any arguments the user gave:
   ```
   python3 -I ~/dotfiles/claude/skills/prompt-review/analyse.py $ARGUMENTS
   ```
2. Read the counts and the quoted examples. Judge them against the rubric below. Look for the habits that cost the most reruns, not the ones that are merely common.
3. Report as a self-contained HTML page published with the Artifact tool (the user reads reports as HTML, never markdown): the numbers in a short table, then at most five habits, each with two real quoted prompts, what it costs, and the same prompt rewritten. End with one "already good" list so the user keeps what works, and three things to try this week.
4. Also set the coaching cadence if asked: `~/.claude/prompt-coach/every` holds the number of prompts between coachings (default 4); `touch ~/.claude/prompt-coach/off` pauses the live coach, `rm` it resumes.

## Rubric

From the Claude Code docs (prompt library, best practices), Boris Cherny and Cat Wu (the `/boris` skill holds the sources):

- Describe the outcome, not the steps; let Claude find the files.
- Full context in the first turn: goal, constraints, acceptance criteria.
- Give it a way to verify its work: the test, page, command or screenshot that proves it.
- Point at a reference to match: a URL, a file, "like the profile page".
- Give the artifact: paste the error, log or screenshot instead of describing it.
- One ask per prompt; several asks become a numbered list, or separate sessions in worktrees.
- Concrete over vague: a number, a name, an example; "this" and "it" name the thing.
- For a big or fuzzy feature, ask for an interview first, or use plan mode.
- Say the answer shape wanted: HTML report, list, one line, a diff.
- A correction that keeps recurring belongs in CLAUDE.md or a skill, not in the next prompt.
- After a mediocre fix: "knowing what you know now, scrap this and do the clean version".
