---
name: newproject
description: Start a new project on a sound footing - a version and changelog, free-tier limits looked up and guarded so nothing ever bills, a code map, for a website an address for every tab and view, and for an app a one-command release to App Store Connect - all written into the project's own CLAUDE.md. Use when starting a project, in the first session in a repo with no CLAUDE.md, or when invoked as /newproject.
---

# Starting a project

Run this once, before the first feature. Everything it sets up lives in the project: files,
tests, CI jobs and a few sections of its CLAUDE.md. Afterwards the project stands on its own,
and no later session needs this skill. Work through the steps in order. At the end, say which
ones you could not finish and why.

## 1. Map what the project touches

List every service it uses or will use: hosting, database, storage, auth, email, CI, app stores
and third-party APIs. Include the ones that look free, such as GitHub Actions on a private repo.
Read the config files as well as the README: `wrangler.jsonc`, `vercel.json`, `netlify.toml`,
`firebase.json`, `supabase/config.toml`, `fly.toml`, `render.yaml`, `.github/workflows/`.

## 2. Give it a version and a changelog

Every project gets both, from the first commit:

- **`VERSION`** at the root: one line, `x.y.z`, starting at `0.1.0` (or `1.0.0` for something
  already in use).
- **`CHANGELOG.md`**: newest first, one `## [x.y.z] - YYYY-MM-DD` entry per version, grouped under
  `### Added`, `### Changed` and `### Removed`, written for the people who use the thing.
  The first entry says what exists today.
- **One version everywhere**: wherever else a version is written (`package.json`, `Cargo.toml`,
  the Xcode project's `MARKETING_VERSION`), a sync command copies `VERSION` into it, and a test
  fails when any copy differs or the changelog has no entry for `VERSION`.

The `/commit` skill bumps `VERSION` and adds the changelog entry with each change people can notice.

## 3. Free limits: read them today

Limits change, so never fill them in from memory. Read each provider's own page and note the
date you read it:

| Provider                 | Where the limits are                                                                                 |
| ------------------------ | ---------------------------------------------------------------------------------------------------- |
| Cloudflare Workers       | developers.cloudflare.com/workers/platform/limits and /workers/platform/pricing                       |
| Cloudflare D1            | developers.cloudflare.com/d1/platform/pricing and /d1/platform/limits                                 |
| Cloudflare static assets | developers.cloudflare.com/workers/static-assets/billing-and-limitations                               |
| Cloudflare R2, Pages     | developers.cloudflare.com/r2/pricing and /pages/platform/limits                                       |
| GitHub Actions           | docs.github.com/en/billing/concepts/product-billing/github-actions and /billing/reference/product-usage-included |
| Vercel                   | vercel.com/docs/plans/hobby and vercel.com/docs/limits                                                |
| Netlify                  | docs.netlify.com, "credit-based pricing plans"                                                        |
| Supabase                 | supabase.com/docs/guides/platform/billing-on-supabase and /free-project-pausing                       |
| Firebase                 | firebase.google.com/pricing                                                                           |
| Neon                     | neon.com/docs/introduction/plans                                                                      |
| Render                   | render.com/docs/free                                                                                  |
| Railway, Fly.io          | docs.railway.com/reference/pricing/free-trial and docs.fly.io/about/pricing                           |
| Turso, Upstash           | turso.tech/pricing and upstash.com/docs/redis/overall/pricing                                         |
| Expo EAS, TestFlight     | expo.dev/pricing and Apple's TestFlight overview                                                     |

For each limit, write down the number, when it resets, and what happens when it is reached. The
last one decides how much protection it needs: a stop or a pause is an outage, but an automatic
charge is the real danger.

## 4. Free limits: make going over stop, never bill

Pick the setting that turns going over into a stop. Then record it in CLAUDE.md as a rule.

- **Cloudflare:** stay on Workers Free, where Workers, D1 and KV stop at the limit. R2 starts a
  subscription that bills overage by itself. Leave out `run_worker_first`, so static files stay free.
- **GitHub:** with no card on the account, Actions stops at the included allowance. With a card,
  set an Actions budget of $0 with "Stop usage when budget limit is reached".
- **Firebase:** stay on Spark. Linking a billing account moves the project to Blaze, where alerts
  do not cap charges.
- **Upstash:** adding a card moves every free database to pay-as-you-go.
- **Render:** a payment method on the workspace makes bandwidth and build minutes billable, and
  free Postgres is deleted after 30 days.
- **Supabase, Netlify, Vercel Hobby, Neon, Turso:** the free plans pause or block rather than
  bill. Plan for the pause: Supabase pauses a project after 7 quiet days.
- **Fly.io, Railway:** no spending cap, so stay inside the monthly credit.

Never add a payment method or a paid add-on yourself; ask the owner.

## 5. Free limits: guard them with tools

- **A config test** reads the deploy config and fails on anything outside the free plan. It
  allowlists the keys already checked, so a new key fails until someone looks up its limit, and
  its message says what to do.
- **A daily usage check** in CI reads the provider's usage figures and fails at half of any
  limit, so GitHub emails a warning long before the stop. Use the CLI's JSON output where there is
  one, such as `wrangler d1 info <db> --json`.
- **CI jobs** have `timeout-minutes` and a concurrency group, so a stuck run cannot spend the
  allowance. Generate any types the linter needs before linting. Pin the toolchain of any tool CI
  builds, so CI and this Mac report the same problems.
- **Code that grows with data:** index the queries that run on every request, rate-limit public
  endpoints and batch writes. Name the code path most likely to reach a limit as "Watch for".

## 6. Draw a code map

- **`docs/ARCHITECTURE.md`**: a hand-written Mermaid diagram of how the pieces connect (front
  ends, server, database, outside services, deploy) and a "where things live" table. GitHub draws
  Mermaid inside Markdown.
- **`docs/code-map.md`**: the import graph, generated from the code and never drawn by hand. A
  script regenerates it, and CI fails when it is stale.
  - TypeScript, JavaScript, Svelte, Vue: **dependency-cruiser** with `-T mermaid` and
    `--collapse` to group by folder. Its config also holds import rules for lint, such as
    "browser code may not import server code".
  - Python: **pydeps** for the graph, **import-linter** for the rules.
  - Rust: **cargo-modules** (`cargo modules dependencies`).
  - Go: `go mod graph`, or **goda** for packages.
  - Swift and Kotlin: no reliable generator, so draw them in `ARCHITECTURE.md`.

## 7. Websites: every tab and view has an address

Set this up before the first screen, so nothing is ever only in a component's memory. Whatever
someone can switch to (a tab, a sub-view, a sort order, a filter, a chosen year or item) shows in
the address, so it can be bookmarked, sent to someone, and come back to with the back button.

- **Things go in the path, choices in the query:** `/live/53` is a station;
  `/live?view=gyms&order=price` is two choices on one page. The first choice is the plain
  address, and a value that does not exist opens the first choice instead of an error.
- **A tab is a link, not a button:** an `<a>` inside a `<nav>`, marked with `aria-current`. The
  open tab is read from the address, never kept in component state.
- **One helper, with tests,** reads the open tab from the address and builds each tab's link,
  keeping every other choice already in the address. Test that each link opens its own tab.
- **Switching a tab replaces the history entry and keeps the scroll position,** so back leaves
  the page instead of replaying every tab. In SvelteKit 3 that is `data-sveltekit-replacestate`
  with `data-sveltekit-reset="false"` (`noscroll` and `keepfocus` are gone).
- **Saving a form leaves the address alone.** SvelteKit 3's `use:enhance` moves to the form's
  own address after a save, which drops the query: call `update({ navigate: false })` in the one
  shared submit handler.
- **A lint rule keeps it so,** with a message that says what to do instead: for Svelte,
  `no-restricted-syntax` refusing a `<button>` inside a `<nav>`, and the tab bar's class on
  anything but a `<nav>`. Nothing about this goes into CLAUDE.md.
- **A phone app has no addresses.** Keep its tabs as they are, and say so in the commit.

## 8. Apps: release to App Store Connect in one command

Set this up before the first feature, so every release goes the same way:

- **`ios/ExportOptions.plist`**, committed: `method` `app-store-connect`, `destination` `upload`,
  `signingStyle` `automatic`, `teamID`, `uploadSymbols` true. It holds no secret: the upload
  signs in with the Apple ID in Xcode, so no App Store Connect key goes in the repo.
- **A public `/version` route** on the backend, if there is one, returning the deployed `VERSION`.
- **A release command** that stops at the first failure:
  1. Refuse uncommitted changes, a branch other than the main one, and a `VERSION` out of sync.
  2. Refuse until production's `/version` returns this `VERSION`, so the binary never calls
     routes that are not deployed yet.
  3. Bump `CURRENT_PROJECT_VERSION` on every target; App Store Connect rejects a reused number.
  4. Run the tests on a simulator (or build for one, if there is no test target), then
     `xcodebuild archive -configuration Release -destination 'generic/platform=iOS' -allowProvisioningUpdates`
     and `xcodebuild -exportArchive -exportOptionsPlist ios/ExportOptions.plist -allowProvisioningUpdates`,
     which uploads it.
  5. Commit the bump. If anything after the bump fails, put the number back.

  Send xcodebuild's full output to a log file and print only a summary.
- **A release check** that runs the same refusals without changing anything and lists every
  blocker with what to do about it.
- **`./run`** at the root with `sync`, `check` and `release`, so a release is one command.
- **`docs/app-store.md`**: the bundle id, Apple ID and team, who receives builds (TestFlight
  internal testers need no review), the App Review sign-in for a public release (accounts named,
  passwords never in the repo), a real-device checklist, and the release steps.

The App Store Connect pages (the app record, prices, privacy label, the version page) are the
`/app-store-connect` skill. Only the owner creates the app record, presses Submit for Review or
gives a password.

## 9. Write it into the project's CLAUDE.md

Add these sections, with the real numbers, the date you read them and the real paths. Leave out
Release if it is not an app.

```markdown
## Version

`VERSION` is the product's version and `CHANGELOG.md` says what changed in each. <test> keeps
every other copy in step; <sync command> copies it.

## Free limits (checked YYYY-MM-DD)

Everything runs on free plans that stop at their limits instead of billing. Never add a payment
method or a paid add-on without asking.

| Service | Free limit | At the limit |
| ------- | ---------- | ------------ |
|         |            |              |

Sources: <official pages>.

Guards: <config test> refuses paid settings; <usage workflow> fails daily at half of any limit;
CI jobs time out at <n> minutes. Watch for: <the code path most likely to reach a limit>.

## Code map

`docs/ARCHITECTURE.md` shows how the pieces connect; update it when one changes.
`docs/code-map.md` is generated by <command>; CI fails when it is stale.

## Release

`./run check` lists what blocks a release; `./run release` uploads to TestFlight once production
serves `VERSION`. Identifiers, the steps and the device checklist are in `docs/app-store.md`.
```

## 10. See it all work

Run the project's checks. Start the usage workflow by hand and see it pass. For a website, open
a tab's address in a new window and see that tab open. For an app, push,
wait for production to serve `VERSION`, run `./run check` until it is clean, and do one
TestFlight upload once the owner has created the app record. Then report what is in place,
which limits you could not confirm on an official page, and what is left for the owner.
