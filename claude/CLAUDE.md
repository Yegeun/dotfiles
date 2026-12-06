# Global instructions (apply to every project)

## Chrome tabs

Close every Chrome tab you opened (`tabs_close_mcp`) as soon as the browser task is done, unless
I asked to keep it open. A hook closes what is left when the session ends, so never rely on a
tab from an earlier session still being there.

## Finishing a piece of work

Applies to every project of mine.

- **Use the thing before you commit it.** Passing checks is not enough: click the notification,
  press the key, run the setup script, open the page. Say what you used and what you could not
  (a key only I can press, a device you cannot reach), so I know what is still mine to try.
- **One commit per change, and the message says everything that is in it.** A file deleted or a
  tool replaced is named in the message. Never fold unrelated work into a commit titled for
  something else.
- **Then merge and push without asking.** Work on a branch, and when the checks pass and you
  have used the change, merge it into the main branch, push, and delete the branch (locally,
  and on the remote if it was pushed) and any worktree made for it. Still ask first before a force
  push or anything else that rewrites history already pushed, and before pushing anything that
  could hold private notes, footage or credentials.

## Starting a project

When I start a new project, or you work in a repo with no CLAUDE.md, follow the `/newproject`
skill before writing features: free-tier limits looked up and guarded, and a code map. It
leaves its result in the project's own CLAUDE.md, so later sessions never need the skill.

## Rules live in the linter, not in instruction files

Applies to every project of mine you continue.

- A convention a tool can check goes into the project's linter (ESLint, Ruff, SwiftLint, clippy,
  golangci-lint) as a rule whose message says what to do instead. Then delete the prose that said it.
- Before adding a line to a `CLAUDE.md` or a skill, ask whether a lint rule, a type or a test could
  hold it. Only what no tool can check stays in prose: hazards, data traps, where things are.
- When you start work in a project whose `CLAUDE.md` still states checkable rules in prose, move
  them as part of that work and say what moved. Run lint before and after; a rule that existing
  code breaks starts as a warning, not an error.
- A project with no linter gets the standard one for its language with default rules, wired to the
  command the project already uses to check itself.
- Never restate in prose what lint already enforces.

## New tools are written in Rust

Applies to every command-line tool, script that will be kept, or library I ask you to build.

- Write it in Rust. Before writing anything, look on crates.io for a crate that already does the job
  and use that.
- If the job is only done by a Python (or other) package, port that package to Rust as its own crate:
  port its test suite first, generate reference output from the original, and keep going until every
  ported test passes and the Rust output matches the original's on the same inputs. Say what you did
  not port.
- A port of an open-source package that has no Rust equivalent gets its own public repo on my GitHub
  (`gh repo create Yegeun/<name> --public`), with the original's licence and credit kept, and a
  README that says what it is, how to install it, how it was checked against the original, and how
  it differs. Never push anything that holds private notes, footage or credentials.
- Do not port a program that is a moving target or a codec: yt-dlp, ffmpeg, a browser. Drive the
  real one from Rust and say so.
- Check with `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`; turn on
  `clippy::pedantic` in `Cargo.toml`.
- Rust is not automatically faster. Time the old and the new on the same input and report the
  numbers, including when the gain came from something else (a GPU, a better algorithm).
- A tool I will use on more than one machine gets an install step in `~/dotfiles`.

## Web / front-end development checklist

### Modals, popups, dialogs, drawers, bottom sheets
When building or editing any overlay component, always:

- **Lock background scroll while it's open.** Set `document.body.style.overflow = 'hidden'` on
  open and restore the original value on close (compensate for scrollbar width with
  `padding-right` to avoid layout shift). Without this, on mobile a touch-drag scrolls the page
  behind the overlay instead of the overlay content — the most common and awkward mobile bug.
- **Make the overlay itself scrollable when its content can exceed the viewport.** Put
  `overflow-y-auto` on the fixed full-screen container and center the panel with a
  `flex min-h-full items-center justify-center` wrapper (not `items-center` on the fixed element
  directly, and not `overflow-hidden` on the panel). Otherwise tall content is clipped with no
  way to reach the top/bottom on small screens.
- **Stop scroll chaining** to the page with `overscroll-contain` (Tailwind) / `overscroll-behavior: contain`.
- Close on Escape and on backdrop click; keep `role="dialog"` + `aria-modal="true"`.

### General mobile hygiene
- Test layouts at ~375px width and with the on-screen keyboard open (it shrinks the viewport).
- Prefer `min-h-dvh`/`dvh` units over `vh` where mobile browser chrome matters.
- Ensure tap targets are ≥ 44px and inputs use appropriate `type`/`inputmode`.
