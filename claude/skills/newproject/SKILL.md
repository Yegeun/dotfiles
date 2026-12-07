---
name: newproject
description: Start a new project safely. Look up the stack's free-tier limits, make overage impossible, guard them with tests and CI, set up a code map, give an app a one-command release to App Store Connect, and copy the result into the project's CLAUDE.md. Use when starting a project, the first session in a repo with no CLAUDE.md, or when invoked as /newproject.
---

# Starting a project

Run this once, at the start. Everything it produces goes into the project itself: the CLAUDE.md
sections, tests, CI jobs and docs. After that the project stands on its own and never needs this
skill. Do the steps in order, and say at the end which ones you could not do.

## 1. List every service the project will touch

Hosting, database, storage, auth, email, CI, app stores, third-party APIs. Include the ones that
look free, such as GitHub Actions on a private repo. Read the config files, not just the README:
`wrangler.jsonc`, `vercel.json`, `netlify.toml`, `firebase.json`, `supabase/config.toml`,
`fly.toml`, `render.yaml`, `.github/workflows/`.

## 2. Look up each free limit on the provider's own page, today

Limits change, so never fill them in from memory. Read the official page and note the date you
read it. Start here:

| Provider                 | Where the limits are                                                                                  |
| ------------------------ | ----------------------------------------------------------------------------------------------------- |
| Cloudflare Workers       | developers.cloudflare.com/workers/platform/limits and /workers/platform/pricing                        |
| Cloudflare D1            | developers.cloudflare.com/d1/platform/pricing and /d1/platform/limits                                  |
| Cloudflare static assets | developers.cloudflare.com/workers/static-assets/billing-and-limitations                                |
| Cloudflare R2, Pages     | developers.cloudflare.com/r2/pricing, /pages/platform/limits                                           |
| GitHub Actions           | docs.github.com/en/billing/concepts/product-billing/github-actions and /billing/reference/product-usage-included |
| Vercel                   | vercel.com/docs/plans/hobby, vercel.com/docs/limits                                                    |
| Netlify                  | docs.netlify.com, "credit-based pricing plans"                                                         |
| Supabase                 | supabase.com/docs/guides/platform/billing-on-supabase, /free-project-pausing                           |
| Firebase                 | firebase.google.com/pricing                                                                            |
| Neon                     | neon.com/docs/introduction/plans                                                                       |
| Render                   | render.com/docs/free                                                                                   |
| Railway, Fly.io          | docs.railway.com/reference/pricing/free-trial, docs.fly.io/about/pricing                               |
| Turso, Upstash           | turso.tech/pricing, upstash.com/docs/redis/overall/pricing                                             |
| Expo EAS, TestFlight     | expo.dev/pricing, developer.apple.com TestFlight overview                                              |

For each limit, write down three things: the number, when it resets, and **what happens when it
is reached**. That last one decides how much protection it needs. Something that stops or pauses
is an outage. Something that bills automatically is the real danger.

## 3. Make overage impossible, not just unlikely

Choose the setting that turns going over into a stop rather than a bill, and write it into
CLAUDE.md as a rule.

- Cloudflare: stay on Workers Free, where Workers, D1 and KV stop at the limit instead of billing.
  Adding R2 starts a subscription that bills overage on its own. Leave out `run_worker_first`, so
  static files stay free.
- GitHub: with no card on the account, Actions stops at the included allowance. With a card, set
  an Actions budget of $0 with "Stop usage when budget limit is reached".
- Firebase: stay on Spark. Linking a billing account switches the project to Blaze, where alerts
  do not cap charges.
- Upstash: adding a card moves every free database to pay-as-you-go.
- Render: a payment method on the workspace makes bandwidth and build minutes billable.
- Supabase, Netlify, Vercel Hobby, Neon, Turso: the free plans pause or block instead of billing.
  Watch for the pause itself: Supabase pauses after 7 quiet days; Render deletes free Postgres
  after 30.
- Fly.io and Railway: no spending cap found. Stay inside the monthly credit.

Never add a payment method or a paid add-on for the user. Ask first.

## 4. Guard the limits with tools, not prose

- **A config test** that reads the deploy config and fails on anything outside the free plan.
  Allowlist the keys you checked, so a new key fails until someone looks up its limit. The
  failure message says what to do instead.
- **A scheduled usage check** (a daily CI job) that reads the provider's usage figures and fails
  at half of any limit, so the provider emails a warning long before the stop. Use the CLI's
  JSON output where it has one, such as `wrangler d1 info <db> --json`.
- **CI jobs time out** (`timeout-minutes`) and share a concurrency group, so a stuck run cannot
  spend the minutes.
- **Code that grows with data:** index the queries that run on every request, rate-limit public
  endpoints, and batch writes. Name the code path most likely to hit a limit under "Watch for".

## 5. Set up a code map

- `docs/ARCHITECTURE.md`: a hand-written Mermaid diagram of how the pieces connect (front ends,
  server, database, outside services, deploy), plus a "where things live" table. GitHub draws
  Mermaid in Markdown.
- `docs/code-map.md`: an import graph generated from the code, never drawn by hand. Add a script
  that regenerates it, and a CI step that fails when it is stale.
  - TypeScript, JavaScript, Svelte, Vue: **dependency-cruiser**. Use `-T mermaid` and `--collapse`
    to group by folder. The same config holds import rules for lint, such as "browser code may
    not import server code".
  - Python: **pydeps** for the graph, **import-linter** for the rules.
  - Rust: **cargo-modules** (`cargo modules dependencies`).
  - Go: `go mod graph`, or **goda** for packages.
  - Swift and Kotlin apps: nothing reliable; keep them in the ARCHITECTURE.md diagram.

## 6. If it is an app, give it a one-command release to App Store Connect

Set this up before the first feature, so every release goes the same way. Build these:

- **`VERSION`** at the root holds the marketing version, and a sync command writes it into
  `MARKETING_VERSION` (and `package.json` if there is one). Keep a `CHANGELOG.md` entry per version.
- **`ios/ExportOptions.plist`**, committed: `method` `app-store-connect`, `destination` `upload`,
  `signingStyle` `automatic`, `teamID`, `uploadSymbols` true. It holds no secret. The upload
  signs in through the Apple ID in Xcode, so no App Store Connect key goes in the repo.
- **A release command** that stops at the first failure and does, in order:
  1. Refuse uncommitted changes, and a `VERSION` that is out of sync.
  2. If the app talks to a backend, refuse until production already serves this version (for
     example, its changelog page names it). Otherwise the binary calls routes that do not exist
     yet.
  3. Bump `CURRENT_PROJECT_VERSION` on every target. App Store Connect rejects a reused build
     number.
  4. Run the tests on a simulator, then
     `xcodebuild archive -configuration Release -destination 'generic/platform=iOS' -allowProvisioningUpdates`,
     then `xcodebuild -exportArchive -exportOptionsPlist ios/ExportOptions.plist -allowProvisioningUpdates`,
     which uploads it.
  5. Commit the bump. If anything after the bump fails, put the build number back.

  Send the full xcodebuild output to a log file and print only a summary.
- **A read-only release check**: the branch, a clean tree, `VERSION` synced, a changelog entry,
  production on this version, and the listing copy present. It exits non-zero on a blocker and
  changes nothing.
- **A `./run` menu** at the root with `check` and `release`, so a release is one command whoever
  runs it.
- **`docs/app-store.md`**: the bundle id, Apple ID, team, the App Review sign-in (accounts named,
  password never in the repo), the screenshot recipe, a real-device checklist, and the release
  steps.

Then run the check and do one TestFlight upload, to see the whole path work. The App Store
Connect pages themselves (the app record, prices, privacy label, the version page) are the
`/app-store-connect` skill. Only the owner presses Submit for Review, and only the owner gives
any password.

## 7. Copy the result into the project's CLAUDE.md

Paste this block, with the real numbers, the date you read them, and the paths of the guards:

```markdown
## Free limits (checked YYYY-MM-DD)

Everything runs on free plans that stop at their limits instead of billing. Never add a payment
method or a paid add-on without asking.

| Service | Free limit | At the limit |
| ------- | ---------- | ------------ |
|         |            |              |

Sources: <official pages>.

Guards: <config test> refuses paid settings; <usage workflow> fails daily at half of any limit;
CI jobs time out at <n> minutes. Watch for: <the code path most likely to hit a limit>.

## Code map

`docs/ARCHITECTURE.md` shows how the pieces connect; update it when one changes.
`docs/code-map.md` is generated by `<command>`; CI fails if it is stale.

## Release (apps)

`./run check` before a submission; `./run release` uploads to TestFlight (needs production on
`VERSION` first). Identifiers, review fields and the device checklist are in `docs/app-store.md`.
```

Then run the project's checks once, start the usage workflow by hand to see it pass, and say
which limits you could not confirm on an official page.
