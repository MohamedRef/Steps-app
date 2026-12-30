# Steps handbook

The one page to read before working on Steps: what the app is, the rules I work by, how the repo is laid out, how to build, test, merge, release and deploy it, and where things stand today. Someone who has never seen the project can pick it up from here with only this repo and my Mac. The other docs go deeper; this page links to them rather than repeating them.

**Keep this page true.** A pull request that changes something described here updates it in the same PR. §12 (state, roadmap, known issues) changes whenever a release ships, a roadmap item lands or a known issue appears or goes, and its date changes with it.

## Contents

1. [What Steps is](#1-what-steps-is)
2. [Rules that never bend](#2-rules-that-never-bend)
3. [Repo map and architecture](#3-repo-map-and-architecture)
4. [Build and run](#4-build-and-run)
5. [Tests and checks](#5-tests-and-checks)
6. [CI, platform runs and deploys](#6-ci-platform-runs-and-deploys)
7. [How a change gets merged](#7-how-a-change-gets-merged)
8. [Content](#8-content)
9. [Steps Cloud and Google sign-in](#9-steps-cloud-and-google-sign-in)
10. [Releases, signing and updates](#10-releases-signing-and-updates)
11. [Look: icon, font, themes and styles](#11-look-icon-font-themes-and-styles)
12. [State, roadmap and known issues](#12-state-roadmap-and-known-issues)
13. [Where things live outside the repo](#13-where-things-live-outside-the-repo)
14. [All docs](#14-all-docs)

## 1. What Steps is

My personal USMLE Step 1 study app, for one learner (me). Private, never in a store. Repo `MohamedRef/Steps-app`, branch `main`; clone with `https://github.com/MohamedRef/Steps-app.git` (the all-lowercase URL once served a stale `main`).

- **Backbone:** First Aid for the USMLE Step 1 2026. One course per First Aid discipline or organ system (16) plus Rapid Review (`rr`); one lecture per First Aid subsection, 84 in all (`cvs.L04` = Cardiovascular › Pathology). Pages are the **printed** numbers (printed = PDF page − 22).
- **Study:** FSRS spaced repetition and study sessions that survive leaving the app, cards, clozes, lists, tables, step-by-step equation drills (the `case` kind; its screen is «حسابات» until clinical cases are written), Step 1 style single-best-answer vignettes with a `why` for every option, lessons in Egyptian Arabic with drawings, try-it steps, importance-weighted text, mnemonic reminders and my own highlights.
- **Exam tools:** timed blocks in the 2026 format (20 questions / 30 minutes) on a test screen that works like a Step 1 question bank's (a top bar with the clock and a mark, a question navigator, struck-out options, stem highlights, and a block summary that starts a new block from the wrong and marked questions), lab values, go to a book page, an exam planner with phases, catch-up and rebalancing, a self-assessment log (NBME, UWSA, Free 120) with a readiness verdict, new cards only from pages read, confidence and error reasons, weak spots, Boards & Beyond videos and UWorld question ids per lecture with a custom-test basket, and a UWorld mistake log by question id.
- **Lesson reading.** Entering a step centers its card when it fits and focuses it for keyboard use. Page references can expand related teaching steps inside the sheet.
- **Shared scheduler.** The daily lesson allocator, remaining-work and review metrics, and agenda UI come from a pinned [study-libs](https://github.com/MohamedRef/study-libs) revision. Steps owns the systems, available time and assessment rules passed to it.
- **Shared update display.** The update settings and offer sheet use the pinned study-libs progress view. Steps supplies language, numeric formatting and update state.
- **Shared UI primitives.** Cards, card actions and settings navigation rows use the pinned study-libs components. Feature classes and theme values come from the app.
- **Shared infrastructure.** The pinned study-libs revision supplies updater signature checks, sync retry timing, FSRS training history and Anki collection encoding. Steps keeps the update schema and key, reconnect lifecycle, note models and ZIP policy.
- **Shared shell and platform contracts.** The library owns sheet snapping, document picker states, sync metadata reads and the JSON wire contract test helper. The app keeps the native providers, schema and routing.
- **Lesson assignments.** Today and the exam planner use the saved exam date, daily minutes, active systems and completed lessons to show what to study on each remaining day. The schedule protects review and assessment time. Progress uses the shared monthly calendar to show the names of planned lessons, recorded completions and answers, the protected review time, and the exam date. Each assigned lesson can open a timed paper from its matching questions, with any open paper kept available.
- **Also:** personal notes, my own cards, oral mode with the screen off, reminders, quick search (Ctrl/⌘+K), Anki export, backup and restore, and sync between devices.
- **Devices:** Galaxy S24 Ultra and Tab S11 (Android APK), the Mac (Steps.app) and any browser (web app), from one Rust codebase.
- **Language:** the UI is Egyptian Arabic, right to left. Medical content is English, wrapped in `<bdi>` inside Arabic text. Code, comments, commits and docs are English.
- **Origin:** Steps began on 2026-11-04 as a copy of Batna (`MohamedRef/Batna-app`), my internal-medicine app. It is now a separate app with its own identity, keys and cloud (§2).

## 2. Rules that never bend

These are my own decisions. They win over any default tool or habit.

**Money and privacy**
- $0 a month. Ask me before adding anything that could cost money.
- No secrets in the repo, ever: not in code, docs, workflows or commit messages. Only the names of variables and secrets are written down.
- No real patient data to any outside service. Tests never call live APIs or go online.

**Content**
- The textbook never goes in git: no PDF, no extracted text. Cropped book figures for lessons are the one exception. Items paraphrase the book, cite `src.page`, and quote what proves the fact. CI enforces this (`scripts/check-tracked-files.sh`).
- **No maximum length on First Aid quotes.** Never shorten a quote to fit a limit. `steps-tools validate` refuses an item or lesson quote whose last word is a function word ("of", "as", "and"…), the sign of a quote cut mid-sentence; complete it from the book.
- **Content is never shortened or deduplicated.** First Aid is already condensed, so nothing leaves a lecture, a lesson or a course glossary because it also appears elsewhere. Each course glossary lists every term its lectures use, with the meaning that course intends, even when another course lists it too (validate refuses a term twice in the same file, and an abbreviation a course shows that only another glossary file explains).
- **MCQs give no answer cues.** The key is not the longest option (trim keys, never pad distractors) and no distractor ends in a padding "only"/"alone"; `steps-tools validate` prints the key-longest share per lecture and refuses a bank-wide share over 25% or a padded distractor (docs/CONTENT.md). The lessons' check questions follow the same rule: validate prints their share per course and refuses more than 25% over all lessons (docs/LESSONS.md). A question bank's MCQs (a `qbank` source: VQ) stay exactly as written, with 2 to 26 options and no cue rules (Mohamed, 2026-11-18).
- Every item ships `status: unverified`. Only I approve, through my in-app export (`content/approved.txt`).
- The book's answer is the exam answer. A newer guideline or another source's view goes in `update:` with its name and year, never as a silent change.
- No generated images. Lesson figures are inline SVG, crops of the book's figures (`book: true`, cited by page), or open-licence images with credit, licence and source.

**Code and tests**
- **Tests never depend on today's date.** Build dates from now (`now - 5 days`) or pass a fixed clock.
- **Tests never depend on the size of the content.** Use a small paper or one topic; keep each test well under a minute.
- Keep CI fast: a slow run is a bug to fix. Don't add per-PR jobs without asking me.
- One concern per file. A feature gets its own folder (`crates/app/src/<feature>/`), its own UI text file (`i18n/<feature>.rs`), its own CSS and its own `changes/<topic>.yaml`, and adds one declaration line to a shared list. Unit tests longer than a screen live in a sibling file (`plan.rs` → `plan/tests.rs`). This keeps parallel PRs off the same lines.
- UI uses logical CSS properties only (RTL). Layout follows window width (compact under 600dp, medium under 840dp, expanded from 840dp), never the device name. Touch targets are at least 48dp (`--target`).
- Review events are append-only; statuses and settings are last-writer-wins; synced tables carry `account_id`, `device_id`, an HLC timestamp and a tombstone.

**Merging**
- Branch from `origin/main`; PRs go to `main`.
- **Update a branch by merging `origin/main` into it. Never rebase, never force-push.**
- **A PR with every check green and no conflicts is squash-merged at once.** A green PR never waits.
- A red `main` comes first. A fix that would take long is split into smaller pieces worked in parallel.

**Separate from Batna**
- Never push to or open PRs on Batna for Steps work, and never depend on Batna crates.
- Never share a key, an update feed, a Google client, a Worker or a secret with Batna or any other app.
- Porting a Batna improvement is fine: adapt it to Steps' look and credit it in a comment ("adapted from batna-app main: <path>"). Batna's content and calculators are never ported ([BATNA-SYNC.md](BATNA-SYNC.md)).

**GitHub**
- Everything on GitHub reads as written by me. Commits, branch names, PR titles and bodies, issues, reviews, docs and code never name the tools the work was written with: no generated-by footers, co-author trailers or session links. CI fails on tracked files that do and warns on PR text and merge messages.
- Branch names are the short topic (`toolchain-pin`, `cvs-quote-fix`), with no prefix naming a tool, a session or an assistant. A branch is deleted once its PR is merged ("Automatically delete head branches" is on in repository Settings → General → Pull Requests).
- No GitHub comments as a workflow. Issues close through "Fixes #N" in a PR, or a close reason.

**Tone**
- Warm, specific, encouraging. No guilt, no fear, no fake urgency, no dark patterns.

## 3. Repo map and architecture

Rust 1.100.0, pinned in `rust-toolchain.toml` (edition 2024), and Dioxus 0.7 with HTML/CSS. A Cargo workspace:

| Path | What it is |
|---|---|
| `crates/core` | Pure logic, no UI or IO, builds for wasm32: content schema and validation (`content.rs`, `validate.rs`, `lesson.rs` + `lesson/`, `glossary.rs`, `quote.rs`), FSRS and sessions (`srs.rs`, `review/`, `session.rs`), planner (`plan.rs`), timed exam (`exam.rs`; `exam/` holds a paper's stem highlights and its end-of-block summary), self-assessment (`selfassess.rs`), pages read (`pages.rs`), highlights (`highlight.rs`), UWorld misses (`uwmiss.rs`), question-bank tests (`qbank.rs`), packs (`pack.rs`), sealed VQ questions (`sealed.rs`), update feed (`update.rs`), themes (`theme.rs`). |
| `crates/app` | The app: one folder per feature (`today`, `study`, `bank`, `case`, `learn`, `lecture`, `plan`, `stats`, `oral`, `notes`, `own`, `qbank`, `labs`, `shortcuts`, `settings`, `update`, `cloud`, `vq`, …). `store/` is SQLite plus the sync outbox; `platform/` is device glue (Android JNI, Mac, browser); `i18n/` holds all Arabic UI text, one file per feature; `prefs.rs` and `look.rs` hold appearance; `render_tests/` are the screen tests; `assets/` holds its CSS and small scripts; `tests/` the Node and browser checks. |
| `crates/protocol` | Types shared by app and server: sync ops and `TABLES` (`sync.rs`), the cloud API (`cloud.rs`), merge rules, the client state machine. |
| `crates/server` | Steps Cloud, the Cloudflare Worker (Durable Objects, no D1 or R2), with `wrangler.toml`. |
| `crates/tools` | The `steps-tools` CLI: `validate`, `refs`, `packs`, `ids`, `content` (next-id, new-item, diff, preflight), `anki`, `qbank sync`, `update` (changes, guard, publish), `verdicts`, `counts` (the numbers in README and §12), `vq` (keygen, open, seal). |
| `crates/anki` | Builds the `.apkg`. |
| `content/` | All study content as YAML (§8). |
| `changes/` | One YAML per user-visible change; becomes the in-app "What's new". |
| `assets/` | Fonts (`fonts/readex-pro`), sounds, icon sources (`src/icon/*.svg`) and exported icons (`export/`). |
| `android/` | Kotlin glue called from Rust through JNI: oral mode with the screen off, reminders, Back key and bars, sharing, backups, installing updates, the Google sign-in return. |
| `web/` | Web shell: `index.html`, service worker `sw.js`, manifest, `wrangler.toml` for the static site. |
| `vendor/` | Patched Dioxus 0.7.10 `dioxus-desktop` and `dioxus-interpreter-js` (`[patch.crates-io]` in the root `Cargo.toml`), so the Android screen keeps updating after the phone is locked. Read `vendor/README.md` before any Dioxus upgrade; drop the folder once upstream ships the fix (DioxusLabs/dioxus#5812). |
| `scripts/` | Build, signing, release, check and sync scripts. |
| `fixtures/` | Sample content: `fixtures/content/sample.yaml` shows every item kind. |
| `.github/workflows/` | CI, platform runs, deploys and release (§6). |
| `justfile` | Every common command; `just` alone lists them. |

How the pieces talk: content YAML → `steps-tools packs build` → one signed content pack. Each app carries a built-in pack and downloads newer ones from the update feed, so content-only changes need no new APK. Each device keeps reviews, checks and settings in SQLite (IndexedDB in the browser) and pushes an outbox of ops to Steps Cloud over a WebSocket; other devices receive them within seconds. Everything works offline.

## 4. Build and run

Full detail: [RUN.md](RUN.md).

| Platform | One-time setup | Command |
|---|---|---|
| Mac desktop | Rust (`rustup`), `brew install just` | `just run` (`STEPS_WINDOW_SIZE=412x900` previews the phone; `STEPS_OPEN_SCREEN`, `STEPS_OPEN_LECTURE`, `STEPS_OPEN_SETTINGS` open a screen; `STEPS_DATA_DIR` uses another profile) |
| Android debug, on a cable | `cargo install dioxus-cli --version 0.7.10 --locked`, Java 17, Android SDK + NDK r27c (the recipe adds the Rust target) | `just android` (app id `app.steps`) |
| Android release APK | the keys (§10) | `just apk`, then `just install-android <serial>` |
| Mac release app | the keys (§10) | `just bundle-mac` → `dist/mac/Steps.app` |
| Web | `cargo install wasm-bindgen-cli@<version in Cargo.lock> --locked` | `just web` → http://localhost:8080 ([WEB.md](WEB.md)) |
| Steps Cloud locally | `just cloud-tools` | `just cloud-dev` → http://127.0.0.1:8787 |
| Anki file | — | `just anki` → `dist/anki/steps.apkg` ([ANKI.md](ANKI.md)) |

**Rust version:** `rust-toolchain.toml` pins one version (now 1.100.0) with rustfmt and clippy, and no cross targets, so host-only work (`just check`, tests, `validate`) never downloads Android or wasm targets. The recipes that build for another target add it themselves (`just android`, `just apk`, `scripts/web/build.sh`, `just cloud-*`); CI jobs install Rust through `.github/actions/rust`, passing only the targets and extra components they need. To move to a newer Rust: change `channel`, run `just check`, fix any new clippy findings in the same PR.

Sync in a local build needs `.env` (copy `.env.example`; git-ignored) with `STEPS_CLOUD_URL`, `STEPS_GOOGLE_CLIENT_ID` and `STEPS_GOOGLE_CLIENT_SECRET`. Without it the app runs offline and says sync isn't set up.

On Linux the desktop app needs `libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev libsoup-3.0-dev`. Without them, check with `--no-default-features`, or test `-p steps-core -p steps-tools`.

## 5. Tests and checks

- **`just check`** runs everything CI's per-PR job runs, against `origin/main`: the tracked-files check, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, the Node and Python tests, `steps-tools validate`, `packs build --check`, `ids check` (ids my records point at must survive) and the What's new gate (commit `changes/<topic>.yaml` first). It needs `node` and `python3`. Without `just`, run the recipe's lines from the `justfile` by hand.
- **Screen tests** (`crates/app/src/render_tests/`) open the whole app with the real content, tap through it and read each screen. Each starts from empty data and never touches a real profile or the network. A second `App` over the same data tests a restart.
- **Browser checks** (Chromium): `crates/app/tests/screens-browser.cjs` (lessons and study, with the keyboard-focus and highlight checks, per PR) and `settings-browser.cjs` (daily). See [SCREENS-BROWSER-QA.md](SCREENS-BROWSER-QA.md) and [SETTINGS-BROWSER-QA.md](SETTINGS-BROWSER-QA.md).
- **Coverage:** at least 90% of lines, checked daily: `cargo llvm-cov --workspace --summary-only --ignore-filename-regex '(browser\.rs|browser_fixture\.rs|crates/app/src/platform/)'` (`cargo install cargo-llvm-cov` once).
- **Later dates:** `scripts/test-later-dates.sh` runs every test binary under `faketime` at +37 hours and +400 days. The nightly opens the "Nightly: a test depends on today's date" issue only when a shifted test binary fails (the script sets `test_failure=true`); a setup, build or clock-probe failure fails the job without that issue (#897).
- CI warns about any test that runs over a minute, and its run summary shows what a Study step costs at 100, 1,000 and 3,000 answers (informational, no timing gate).

## 6. CI, platform runs and deploys

| Workflow | When | What |
|---|---|---|
| `ci.yml` (CI) | every PR and push to `main` | "fmt, clippy, tests, content", about 5 to 13 minutes; the app is checked with `--no-default-features`, so no WebKitGTK install |
| `screens-browser.yml` | every PR and push to `main` | lesson and study browser check; a red run on `main` opens an alert issue |
| `nightly.yml` (Nightly checks) | by hand only (no schedule since 2026-12-30) | Android arm64, web wasm32 and Worker compiles; the 90% coverage gate; tests on later dates; README and §12 counts within 5% of the content |
| `mac.yml` (Mac) | by hand only (no schedule since 2026-12-30; input `runner`: `macos-15` or `macos-26`) | Mac clippy, tests and `dx bundle`; never on PRs, Mac runners are slow |
| `steps-android-preview.yml` | by hand only (no schedule since 2026-12-07: releases carry every change) | signed preview APK on the `steps-preview` prerelease; PRs touching `android/` build it as a check. It and `release.yml` build the APK through `scripts/android-bundle.sh`, which also has Gradle search Google's mirror of Maven Central (an init script in `~/.gradle/init.d`) and, when Gradle still couldn't fetch, runs Gradle again in dx's project with `--refresh-dependencies`, after 1 and 3 minutes. Every job that bundles (these two and `mac.yml`) gets dx from `.github/actions/dx`: the Actions cache, keyed by version, OS and architecture, else a prebuilt download on Linux (with the job's token) or a build from source on macOS |
| `settings-browser.yml`, `android-webview-regression.yml` | daily + by hand | Settings browser check; Android WebView renderer-loss tests |
| `web-deploy.yml` | after green CI on `main`, when app or content changed, and after a release | deploys the web app to `https://steps-web.hamorefaat85.workers.dev` |
| `cloud-deploy.yml` | after green CI on `main`, when `crates/server` or `crates/protocol` changed; or by hand | deploys Steps Cloud and checks sign-in answers |
| `qbank-sync.yml` | weekly (Mondays) + by hand | refreshes B&B videos and UWorld ids; opens a PR when they change ([QBANK.md](QBANK.md)) |
| `release.yml` (Release) | by hand only | §10 |
| `content-feed.yml` | push to `main` touching `content/**` + by hand (dry run option) | content-only update on the stable, beta and alpha feeds, built with the released app's tools (study-libs `content-feed`; RELEASE.md §5) |
| `audit.yml` (Dependency advisories) | weekly (Mondays) + by hand, never on PRs | `cargo audit` of `Cargo.lock` against RustSec; a finding is fixed in its own PR (adapted from Batna's, 2026-12-24) |

- Every apt install (nightly WebKitGTK libraries, `faketime`) goes through the shared study-libs action `.github/actions/apt-install` (pinned by commit), which moves apt to the first Ubuntu mirror that answers when the runner's own mirror or security.ubuntu.com is down (the 2026-11-30 nightly failed that way).
- Every job installs Rust with `.github/actions/rust` (the version in `rust-toolchain.toml`, plus only its own `targets` and `components`), never a floating `stable`.
- A PR waits only on CI and the screens check.
- A newer push to a branch cancels its older run, on `main` too.
- GitHub's `schedule:` triggers fire for this repo since 2026-11-30 (every night since 2026-12-03), so the platform runs start from their own schedules; `daily.yml`, which started them after CI while the cron was silent, was removed on 2026-12-12.
- Every watched workflow (CI, Nightly checks, Mac, the Settings check, the WebView regression, QBank sync, both deploys, the content feed, the lesson and study check and Dependency advisories) ends with an `Alert if main breaks` job (study-libs `failure-alert`, given `needs-json: ${{ toJSON(needs) }}`): when it fails on `main` it opens one "<workflow> failed on main" issue (or comments on it), and the next pass closes it. Any needed job that did not pass or skip counts as a failure, a Mac job no runner picked up included, and so does a scheduled run that ended cancelled (2026-12-24); pull requests, cancelled push runs and runs started by hand are left alone. It is a job inside each workflow, not a separate `workflow_run` workflow, so the Actions list shows real runs only (2026-12-12). A new workflow nobody watches gets the same last job.
- Actions are pinned by commit on Node 24 versions (`actions/upload-artifact` v7, `download-artifact` v8, `setup-gradle` v6 with `cache-provider: basic`, the open-source cache).
- A run that still says "in progress" after its jobs finished, and answers "run not running" to Cancel, is GitHub recording the end late (5 to 30 minutes). Don't re-run or push for it.
- No alert issue doesn't prove a platform run happened. Before a release, look at the runs themselves.

## 7. How a change gets merged

1. `git fetch origin && git checkout -b <short-topic> origin/main`, named after the topic.
2. Make the change. Content stays inside its own course's folders (§8). Changes to `crates/`, the schema or shared files go in their own PRs.
3. Add `changes/<topic>.yaml` (or append to one): one line per change I can see, with `kind` (`new`, `improved`, `fixed`), `ar_eg` (at most 160 characters) and optional `en`. A housekeeping PR adds a file holding `[]`. CI fails without one ([RELEASE.md](RELEASE.md) §5).
4. Update this handbook if the change touches anything it describes (§12 for state, roadmap or known issues), and [RUN.md](RUN.md) if a command or setup step changes.
5. `git merge origin/main` (no rebase), `just check`, push, open the PR against `main`.
6. When CI and the screens check are green with no conflicts, **squash-merge at once**, pinned to the PR's head commit, with the title "<PR title> (#N)" and a short message written by hand (what changed, `Fixes #N`). Never use the plain "merge" method, and never accept a default message: some merge tools append a generated-by line or the branch's co-author trailers, and `main`'s history is never rewritten. CI warns on `main` if a merge message names a tool.

## 8. Content

How to write it: [CONTENT.md](CONTENT.md) (items), [LESSONS.md](LESSONS.md) (lessons), [SOURCES.md](SOURCES.md) (other sources), [AUTHORING.md](AUTHORING.md) (commands), [CONTENT-IDS.md](CONTENT-IDS.md) (ids), [WORKSTREAMS.md](WORKSTREAMS.md) (who owns which folders).

**Files**
- `content/program.yaml`: the 16 courses + `rr` (group `general` = First Aid Section II, `systems` = Section III).
- `content/index.yaml`: every lecture with its printed page range and its workstream (`chunk`).
- `content/<course>/LNN.yaml`: a lecture's items. `content/lessons/<course>/LNN.yaml`: its lessons (`steps.lesson/v1`).
- `content/book-refs/<course>/LNN.tsv`: locked page references.
- `content/glossary/<course>.yaml`: every abbreviation the course's lessons and items show, with the course's meaning (the app reads it first). `content/glossary.yaml`: the same terms as Steps reads them outside any one course; `validate` prints how many of them nothing uses.
- `content/sources.yaml`: sources besides First Aid (`fa2026`). An item from another source carries `src.book: <id>` and goes under the same First Aid lecture and topic, never a parallel tree.
- `content/<course>/vq/LNN.yaml`: my VQ question bank's questions filed under that lecture, **sealed** (`steps.sealed/v1`, encrypted with the VQ key, §10). Only `steps-tools vq seal` writes them; `vq open` gives them back in plain YAML outside the repo for editing. Packs carry them as they are, and a device opens them once I paste the key in Settings › بياناتك. [VQ.md](VQ.md).
- `content/qbank/`: `uworld.yaml` (generated) and `bb-map.yaml` (B&B section → lecture). `content/labs.yaml`: lab values.
- `content/approved.txt`: items I approved. `content/ids-retired.txt`: ids never reused.

**Items:** each has `id` (`cvs.L04.001`, never reused), `kind` (`card`, `cloze`, `mcq`, `enumerate`, `essay`, `case`, `table`, `order`, `calc`), `topic` (a slug of First Aid's own heading, in book order), `src.page`, `src.quote` and `status: unverified`. One fact per card or cloze; lists become `enumerate`, optionally with a `hook` (a تحشيشة); comparisons become `table`; each topic gets at least one Step 1 vignette MCQ (A–E, one best answer, a `why` per option, one step past the diagnosis; optional `objective:` and a deep `explanation:`, `docs/CONTENT.md`). `high-yield` marks only First Aid's own emphasis on the item's fact: a red bold mnemonic or the book's words such as "most common" or "classic" in its quote (Mohamed, 2026-11-14; rule in `docs/CONTENT.md`, applied by `scripts/high_yield_tags.py --pdf …`, about 15% of the First Aid course items, plus all of Rapid Review, which the book calls high-yield as a whole; `validate` refuses a course over 30%, `rr` exempt). A lesson step that teaches a list again lists its تحشيشة under `remind:`.

**Pipeline**
1. The book text per lecture lives outside git (§13).
2. Write items and lessons; `just content-next-id <lecture>` and `just content-new-item <lecture> <kind>` help.
3. `cargo run -p steps-tools -- refs --lecture <id> --write` checks and locks page references against the book text. A reference it can't confirm is read by eye and recorded in the verdicts file outside git.
4. `just content-preflight` runs validate, the pack check and the id check in one table; `just content-diff` shows the change per lecture; `just content-impact` says whether it ships without a new APK.
5. Merge. The web app redeploys by itself; installed apps get the new pack with the next release or content-only update. A change to `pack::SCHEMA` (now 3) ships only with a new app build.

**Duplicates:** an item may carry `same_as: <id>` for another item that asks the same question; both stay in their lectures and share one review schedule, derived when the log is replayed (the log is never rewritten). `validate` refuses unknown ids, self-links, chains or cycles and kind mismatches ([CONTENT.md](CONTENT.md) § Items, Duplicates).

**Approvals:** I mark ✓ / ✎ / ✗ in the app and export from Settings (`steps-verdicts-YYYY-MM-DD.yaml`); `steps-tools verdicts FILE` turns it into a fix list per lecture, and `--approve` adds my ✓ to `content/approved.txt`. Nothing else ever approves an item.

## 9. Steps Cloud and Google sign-in

Full detail: [CLOUD.md](CLOUD.md) and [WEB.md](WEB.md) § Sync.

- **What:** a Rust Cloudflare Worker (`crates/server`) on the free plan, named `steps-cloud`, at `https://steps-cloud.hamorefaat85.workers.dev`. One Durable Object per account is the sync hub; one per username handles password sign-in. Sign-in is Google (only my Gmail) or a username and password (stretched with Argon2id on the device; the server stores only a salted hash). Steps issues its own 15-minute access tokens and 60-day rotating refresh tokens.
- **Synced tables:** `review_events`, `item_status`, `settings`, `own_cards`, `notes`, `self_assessments`, `own_questions`, `own_images` (`steps_protocol::sync::TABLES`; a new table must be added there). Newer per-feature data (highlights, UWorld misses, question-bank tests, the bank's marked questions) are synced settings. When `steps_protocol::sync` changes, deploy the hub before installing the new app.
- **Last place:** the lesson and step on show, or the lesson just finished, is the synced setting `study.last` (`study_lesson_scheduler::LastPlace`, `crates/app/src/learn/last.rs`). The player writes it on opening a lesson, every step and saved answer, and finishing, and each write pushes the outbox at once (`cloud::push_now`). Going to the back or leaving the page pushes too (`study_sync::FOREGROUND_JS`). Today's «ابدأ مذاكرة الدروس» reopens a lesson left part-way on any device at its saved step; after a finished one the day's rotation picks the next lesson (`continue_lesson`, Mohamed 2026-12-01). A lesson opened at a step only to look (a book page, «اشرحهولي») doesn't write the place on opening; moving on or answering there does.
- **Google Cloud:** project "Steps" (`steps-513803`), consent screen in Testing mode with my Gmail as test user. Two OAuth clients: "Steps desktop" (Desktop app type, used by the Mac and Android with PKCE and a loopback redirect) and a Web client for the web app. On Android the sign-in page returns to the app through `app.steps://signed-in`, and the code is exchanged only while Steps is in front.
- **Cloudflare:** my free account, `workers.dev` subdomain `hamorefaat85`.

GitHub Actions settings (Settings › Secrets and variables › Actions). Names only; values live in GitHub, Cloudflare and Google Cloud, never in the repo:

| Kind | Name | Used for |
|---|---|---|
| Secret | `CLOUDFLARE_API_TOKEN` | deploying Steps Cloud and the web app ("Edit Cloudflare Workers" token) |
| Secret | `STEPS_ALLOWED_EMAILS` | the Gmail allowlist |
| Variable | `STEPS_GOOGLE_CLIENT_IDS` | every client id the Worker accepts (desktop, then web, comma-separated); the deploy fails without it |
| Variable | `STEPS_GOOGLE_CLIENT_ID` | the Desktop client id built into the APK and Mac app |
| Secret | `STEPS_GOOGLE_CLIENT_SECRET` | the Desktop client's secret (an installed-app secret, public by Google's rules, still kept out of git) |
| Variable | `STEPS_WEB_GOOGLE_CLIENT_ID` | the Web client id |
| Variable | `STEPS_CLOUD_URL` | the Worker URL built into the apps |

The Worker's own secrets (`TOKEN_SIGNING_KEY`, `ALLOWED_EMAILS`) live in Cloudflare; the first deploy made the signing key. `crates/server/wrangler.toml` keeps `GOOGLE_CLIENT_IDS` empty on purpose, because the deploy passes it from the variable and would overwrite a dashboard edit.

If sign-in fails: check `STEPS_GOOGLE_CLIENT_IDS`, run Actions › Deploy Steps Cloud, then `curl https://steps-cloud.hamorefaat85.workers.dev/v1/health`. Android sign-in waiting and retries are in `crates/app/src/cloud/oauth.rs` and `engine.rs`; the return activity is `android/src/main/kotlin/app/steps/SignInReturn.kt`. It, Share and the update-notice tap bring the running Steps forward through `StepsFront.kt` (the task that holds `MainActivity`, which is `singleTop`), never the bare launcher intent: after a manual install the installer's task does not match it, and a second `MainActivity` in one process crashes the app (seen in Kabar v2026.11.25, 2026-11-29). Settings diagnostics also show the last Java crash and the last Rust panic (`last-panic.txt` in the data folder).

The update settings and offer sheet show the package transfer in bytes and percent. Update settings also show the installed and offered builds together.

## 10. Releases, signing and updates

Full detail: [RELEASE.md](RELEASE.md) and [COMPATIBILITY.md](COMPATIBILITY.md).

CI computes and applies calendar versions through the pinned study-libs release-version action. Local builds can still use `scripts/version.sh`.

**Versions** (since 2026-11-09, docs/RELEASE.md §1): a release is `YEAR.MONTH.N` (`2026.11.1`), worked out by `scripts/version.sh release` from this month's `v*` tags; nobody bumps `Cargo.toml` (it stays `2026.11.0`; CI writes the real version in with `scripts/version.sh apply`). The channel (alpha, beta, stable) is picked when the Release workflow runs. Build number = commit count on `main`, one counter for previews and releases; Android `versionCode` = `20000000 + build` and may never go down. Settings › About shows `2026.11.1 · بناء 812`. `steps-tools update guard` refuses versions that aren't newer. Before that: `1.0.0-alpha.1` to `1.0.0-alpha.3`.

**Permanent keys. Never make them again:** a new keystore forces uninstalling Steps on every device, and a new update key strands every installed build.

| Key | Where it lives | GitHub secret / variable |
|---|---|---|
| Android release keystore (RSA 4096, alias `steps`) | my Mac: `~/.steps/steps-release.jks`, password in the Keychain item `steps-android` | `STEPS_ANDROID_KEYSTORE`, `STEPS_ANDROID_KEYSTORE_PASSWORD`; public fingerprint in the variable `STEPS_ANDROID_CERT_SHA256` (workflows refuse an APK signed with anything else) |
| Update signing key (Ed25519) | secret half in the Keychain item `steps-update`; public half committed as `crates/app/update-key.pub` | `STEPS_UPDATE_SECRET` |
| Mac code-signing identity "Steps Code Signing" | my Mac's Keychain, also `~/.steps/steps-codesign.p12` (password: Keychain `steps-codesign`) | `STEPS_MAC_CERT_P12`, `STEPS_MAC_CERT_PASSWORD` |
| VQ key (32 bytes, typed as 13 groups of four; `steps-tools vq keygen`) | my password manager; each unlocked device keeps a copy in its vault, never in its database ([VQ.md](VQ.md)) | `STEPS_VQ_KEY` (CI's `validate` opens and checks the sealed questions with it) |

`just release-keys` made them once; run again, it reuses every key and only refreshes the GitHub secrets. **Backup:** an encrypted `Steps-release-keys.dmg` from `just release-keys-backup` (keys, Keychain passwords, `RESTORE.txt`), kept in two places, passphrase in my password manager. On a new Mac: restore from it, then `just release-keys`.

**Release day:**
1. A PR sets the new `version` in `Cargo.toml` with its `changes/` line; merge it.
2. Optional: run Nightly checks or Mac by hand on that commit, or a dry run (tick "Dry run"). The Release builds and checks both platforms itself, as in Batna and Kabar.
3. Actions › Release (publishes by default; "Dry run" unticked). It builds the content pack, the signed APK and Steps.app, and publishes the `v<version>` release (download table by platform, `Steps-<version>-android-arm64.apk`, `Steps-<version>-macos-arm64.zip`) and the signed channel feed (`steps-alpha`, …). "Mac runner" picks the hosted image for Steps.app: `macos-15` by default, `macos-26` when `macos-15` gets no runner (same input as Batna).
4. Web and Cloud deploy by themselves after green CI on `main`.
5. Update the README's version and links, and §12 here.

**New content needs no release (Mohamed, 2026-12-07):** after a merge that changes `content/`, `content-feed.yml` publishes a content-only feed on stable, beta and alpha (the released app's tools build the pack, the app files are carried over, «الجديد في الدروس» lists the changed lessons). Only app code needs a release.

**Updates:** installed apps update themselves from their channel's feed; Settings › التحديثات switches between preview, alpha, beta and stable without reinstalling. The manifest is Ed25519-signed and every file is checked against its SHA-256 and size. Every request (updates, Steps Cloud, Google sign-in) fails after 20 s without progress, and a failed check or download is retried as soon as Steps is back in front on Android. The Mac app needs `xattr -dr com.apple.quarantine /Applications/Steps.app` once after the first install (it is self-signed).

## 11. Look: icon, font, themes and styles

Steps has its own look, chosen by me on 2026-11-05. Full design system: [DESIGN.md](DESIGN.md).

On a day with assigned lessons, Today uses the shared study-start cards for the first unfinished lesson and the timed card session. An open session resumes in place. Self-assessment days keep their score entry.

- **Icon:** a bold petrol **S** that turns like a stair, with a gold summit dot. Sources `assets/src/icon/*.svg` and `web/icon.svg`; `just icons` re-exports the PNGs (`pip install cairosvg pillow`). The same mark is the CSS `--mark` and appears in the update sheet.
- **Font:** **Readex Pro**, bundled in `assets/fonts/readex-pro` and loaded by `crates/app/src/fonts.rs`.
- **Shape:** even session-length chips (they rose like steps until 2026-11-26 and read as a broken row), a hero with a staircase and a gold summit whose corner the first two lines keep clear, a stair-to-the-summit drawing on the welcome and Today (`icons::summit`, never Batna's pulse), cards on a solid "ledge", a docked bottom bar with a top marker, the mark before the "Steps" wordmark.
- **Themes (10, plus three that follow the device):** صبح, بترولي, أسود AMOLED, سهر (amber, no blue), سكرَب, سيبيا, نيلي, تباين عالي, مذاكرة and مذاكرة خافت; plus زي الجهاز, زي الجهاز وبالليل أسود and مذاكرة زي الجهاز. Code in `crates/core/src/theme.rs`, where every colour pair is tested for WCAG AA. Theme ids never change. Each theme has a key-term pill colour (`--key`, `--key-ink`) for `==key==` in lessons.
- **Styles (10):** درجات (the default), خط رفيع, من غير حدود, فواصل, خط جانبي, رمادي فاتح, أبيض وأسود, خطوط, ملوّن, زجاج مصنفر. Code in `crates/app/src/prefs.rs` (`Appearance`), `crates/app/assets/appearance.css` and `crates/app/assets/frost.css`. زجاج مصنفر (Frost, id `frost`) is Steps' own glass: matte frosted cards on a brand ledge over a terrace of the theme's colour with a gold summit glow, and a docked frosted bar; a stored `liquid-glass` loads as Frost.
- **Sounds:** Steps' own, synthesized by `scripts/assets/synth_sounds.py` (`pip install numpy`, ffmpeg on PATH) into `assets/sounds/`: a right answer is a light footstep up (`step-1..3`: wooden steps, two plucked tines, a soft hop) and the end of a session is reaching the top (`summit-1..3`: a short climb opening onto a held chord). No samples, so no licence; about -18 LUFS. Played by `crates/app/src/sounds.rs`, picked in Settings › Study. A device preference, never synced.
- **Lesson reading:** text size, line spacing and line width (tablet and Mac), from «Aa» in the lesson bar or Settings › Look; device preferences (`Reading` in `prefs.rs`, UI in `learn/reading.rs`).
- **Wide windows:** from 840dp the whole window is the canvas; from 1100dp info sheets open as a side panel and lessons can take two columns.
- Labels live in `crates/app/src/i18n/` (`THEME_*`, `APPEARANCE_*`). Feature stylesheets use tokens only (`--bg`, `--surface`, `--accent`, …), never their own colours or copies of shared parts. I prefer minimal looks, and alternatives offered as options rather than a single pick.

## 12. State, roadmap and known issues

2026-12-30. UI round (with study-libs #81, `study-ui`/`study-update-ui` bumped): shared controls and sheets meet 48dp (`--target`); info sheets take keyboard focus and hand it back to their opener; case and order go two-column only with room (1100px beside the sidebar, 840px with the slim rail); the return bar names tool pages in Arabic, hides during a timed block and never offers an ended session or paper (`returns::live`); the lessons search gets its own line on phones; Progress tabs scroll on phones; the top-bar search and settings buttons are 48dp; the exam-night picker is styled; Progress and «وقتي» name rolling 7/30-day windows; Today «بكرة: N مراجعات» and weakest-topic headings count right; the recap says the exam is tomorrow and hides «0 learned»; «high-yield» stays one LTR run; counts agree past 100; screen readers hear lecture progress, calendar dates, remove-time and device names. Known UI leftovers: the «وقتي» goal calendar and 30-day bars are under 48dp (needs a redesign); muted text on the light-blue card is 3.8–4.4:1; the lesson timer text is 3.6:1.
2026-12-30. `StudyData` (Today, the lecture page and its refs, progress, the planner; loaded on every render, twice on Today) shares one book-order `Arc<[Lecture]>` per library (`stats::book_lectures`, built through `content::Derived`) instead of copying every lecture each time, and compares it by pointer first. Release build, 83 lectures / 9,965 items, empty log (`stats::perf`, ignored, run by hand with `cargo test --release -p steps-app stats::perf -- --ignored --nocapture`): load 5.7 ms → 0.002 ms, props compare 1.9 ms → ~0. Ported from Batna #1620.

2026-12-30. Bank (ported from Batna): the «keep or start» card goes once the paper on hand is submitted (`bank::waiting::settle`), and a left paper never answered is dropped when a new one starts instead of saved as 0 / N.

2026-12-30. Review fixes (same as Batna): `same_as` twins share one weak mark (`weak::weak_ids` keys the log by group); Today's «بكرة» counts reviews due on tomorrow's study day, not ones coming back later today; a catch-up share is cut only from the due items the session can play (`study::planning::playable_due`: picked lectures and topics, playable kinds, not hidden, one per twin group), and a session on explicit ids plays a twin pair once.

2026-12-30. Final review fixes (`steps_core::final_review::session`): every course shares one exam day, so the session now takes all courses together source by source (every mistake before any high-yield item, so Biochemistry's long high-yield list no longer crowds out later courses' mistakes); a `same_as` pair is one item; items answered today wait for tomorrow, so a second tap brings the next 40 and an empty card says the day's review is done (`Counts::done_today`).

2026-12-30. Study time fixes (study-libs #79, ported from Batna): «وقتي» shows whole minutes like the lesson timer (59:40 read 60 against a 60-minute goal that was not met), one answer counts at most 20 minutes of study time on the timer and the dashboard (`study_ui::time_stats::answer_ms`: a card left open over lunch is not an hour), and the timer recounts its answer time at the 4 am rollover instead of carrying yesterday's.

2026-12-30. Lesson resume after a content update (ported from Batna): when a lesson gains or loses steps, `Attempt::restore` remaps the saved attempt by step fingerprint (`Attempt::regrown`), so he reopens on the step he was on with his answers instead of a fresh attempt at step 1. Test: `response::tests::a_lesson_that_gained_a_step_keeps_his_place_and_answers`.

2026-12-30. Updates (from Batna #1605): a check that found no network is tried again at the loop's next half-hourly step (`RETRY_OFFLINE`, was 6 h), and in automatic mode on Wi-Fi a download the network cut resumes then from its `.part`. Every content and update file is written to `<name>.part`, flushed (`sync_all`) and renamed (`write_whole`). A pack found torn or missing on disk at start is dropped for that start but not refused, so the next check fetches it again; only a pack that fails to open, isn't sound or stops Steps starting is refused.

2026-12-30. Restore, ported from Batna #1609: a backup Steps wrote itself (its `format` key is read from the file's first 4 KB) restores up to 1 GB, past the old 50 MB guess that still refuses any other file (the Android picker, `Documents.kt`, now copies up to 1 GB, and own questions refuse a pick past 50 MB before reading it; sharing or «Open with» still stops at 50 MB in `Share.kt`); a backup from a newer Steps with tables this build doesn't have lists them in `ImportPlan::unknown`, and the preview says the rest is merged and to update and merge again.

2026-12-30. Deep explanations, second half: every open MCQ in path, pharm, phs, psych, renal, repro, resp and rr (644) now carries `explanation:` and `objective:`, and thin wrong-option whys were rewritten (the first half is #940), so every open MCQ in Steps now has both. rr.L03.005's cystic fibrosis patient is now 17, since First Aid places Pseudomonas colonisation in adulthood and S aureus in early childhood (p58). Glossary: resp adds DNA and SSRIs, rr adds mRNA and RIPE.

2026-12-30. Two connections share the database (the UI's and the sync engine's, `cloud::start`), ported from Batna (`store/contention.rs`): every transaction now takes the write lock up front (IMMEDIATE), so a read that turns into a write never fails at once on the other's lock; the UI waits at most 750 ms (`UI_BUSY`), the sync thread 5 s (`SYNC_BUSY`). A backup export reads every table in one read transaction, so a sync merge mid-export can't tear the file.

2026-12-30. Deep explanations, first half of the courses (bio, cvs, endo, gi, heme, imm, mic, msk, neuro): every MCQ there now carries `explanation:` and `objective:` (about 1,030 more, model `cvs.L04`, how-to `steps-expl-howto.md`), checked against the First Aid pages, and thin wrong-option whys were rewritten. A few misleading wrong-option whys were corrected (endo.L03.055, endo.L04.069, gi.L04.080, heme.L04.111, mic.L06.052, msk.L04.031, neuro.L01.033); no keyed answer was wrong. Gap: `validate` checks MCQ abbreviations only against other courses' glossaries, not for terms no glossary defines. The other courses follow in their own PR.

2026-12-30. The nightly is off (Mohamed 2026-12-30: no scheduled runs when nothing changed, so the nightly is off): `nightly.yml` (Nightly checks) and `mac.yml` run by hand only; the Mac afternoon second try, its "Mac run needed?" gate and the Release's "Nightly checks and Mac on this commit" warning are gone. The Release still builds and checks Android and Mac. The daily WebView regression and Settings check, the weekly advisories and QBank sync keep their schedules.

2026-12-30. Steps Cloud hardening (docs/CLOUD.md, limits): made-up account ids and usernames store nothing (the account object makes its tables on the first sign-in only); an idle socket's pings write "last seen" at most every 5 minutes, to spare the free plan's daily row writes; the hub refuses an upsert or append whose payload isn't the op's own stamped row, which would stop every device's catch-up.

2026-12-30. Sync: a remote op that can never merge here (a bad or newer row) is set aside in `meta` and reported instead of stopping its page, so one bad op no longer stalls sync for good (`docs/CLOUD.md` § sync paragraph; from Batna).

2026-12-26. Final review (Mohamed; Batna has the same with an exam day per course): from 21 days before the exam (`steps_core::final_review::FINAL_REVIEW_DAYS`, inside dedicated, which already brings no new items) Today offers no new lessons (its lesson card and "get ahead" skip every course) and shows «المراجعة النهائية»: one session of at most 40 items, all courses together source by source (2026-12-30), from the mistakes log, the weak items (last answer a miss) and the seen items of each course's weakest topics, then its `high-yield` items (seen first). Today also has a card with the three weakest topics (`stats::weakest_topics`), each opening a session on that topic; it is hidden until there are enough answers.

2026-12-26. Exam-night sheet per course («ملخص ليلة الامتحان», `crate::examnight`, a lecture-stack page; More / the rail and a chip beside the abbreviations on Lessons): his weak items, notes and lesson highlights, then every تحشيشة (enumerate hooks and lesson mnemonics), the high-yield cards and clozes, and every table, by lecture, each part switchable and narrowable to one lecture; hidden and rejected items never show. «اطبع أو احفظ PDF» prints only the sheet (shared study-ui `ExamSheet`, `print_js`, `EXAM_SHEET_CSS`): Android `app.steps.PrintPage` (PrintManager over the WebView, A4), the Mac WebView's print, `window.print()` on the web. Ported from Batna #1590.

2026-12-26. A new question paper never closes one on hand without asking (`bank/waiting.rs`, from Batna): `bank::start_paper` (quick search, mistakes, the planner's lesson quiz, setup, retake) holds the new paper in `WAITING` while a paper he has answered, drafted or moved in is running or left, and the Bank asks «كمّل اللي شغّال» (a left paper comes back) or «ابدأ الجديدة» (the paper on hand is left, then scored as it stands). An untouched paper is replaced without asking; quick search no longer silently drops the question over a running paper. Phone focus keeps only the way out, progress, the item and its answer, and the rating: under 600dp with «تركيز» on, study-ui (study-libs #78, pinned `2740672`) hides everything marked `data-study-extra` (Study and lesson practice: badges, where-from line, hints, confidence chips, note/page/lesson tools, book quote; question sets: lecture chips, page/note row, "cards behind this", Report). The phone Study focus button no longer stretches across the toolbar's second row.

2026-12-24. Release has a "Mac runner" input (`macos-15` or `macos-26`), as Batna does: on 12-22 and 12-23 hosted `macos-15` gave Steps no runner while `macos-26` did.

2026-12-24. Code fixes from the 2026-12-24 review. A reason picked on an earlier tutor question is now saved: a paper keeps the logged event of every checked question (`Paper::logged`, a list; a paper saved with the old single entry still loads), and a question with nothing logged takes no reason. A changed UWorld miss keeps the day it was first logged. A self-assessment row whose numbers are not percents (an edited backup) is skipped on read, readiness can't overflow, and an own-question figure row over `MAX_IMAGE_BYTES` is refused before any allocation. Pages read are one synced setting per lecture (`pages.<lecture>`, was per course): two devices marking pages offline now lose marks only within one lecture; an old `pages.<course>` key is still read and moves to lecture keys on the first mark in that course. Reminders turn each local time into UTC with the offset in force then (`Zone::utc_from_local`, from Batna), so a switch to or from summer time inside the 14 days no longer moves them by an hour. Lesson time not yet written when the study day rolls over at 4 am is written to its own day's record first (from Batna).

2026-12-24. Duplicate questions share one review (`same_as`, Mohamed's 2026-12-02 decision): an item may name another that asks the same question; both stay in their lectures, and an answer to either counts for both. Shared code in study-libs `study_review::same_as` (#76): `Scheduler::twins` replays a group as one item and gives each member its state (the log stays append-only); a session, a bank paper and a block play one member; Today, the forecast and the new-item cap count the group once; the bank keeps one last result per group. `validate` refuses unknown ids, self-links, chains, cycles and kind mismatches. The known pairs (critique 2026-12-24 STEPS-CONTENT-5 and -9) are linked in a separate content PR.

2026-12-24. Duplicate questions share one review (`same_as`, Mohamed's 2026-12-02 decision): an item may name another that asks the same question; both stay in their lectures, and an answer to either counts for both. Shared code in study-libs `study_review::same_as` (#76): `Scheduler::twins` replays a group as one item and gives each member its state (the log stays append-only); a session, a bank paper and a block play one member; Today, the forecast and the new-item cap count the group once; the bank keeps one last result per group. `validate` refuses unknown ids, self-links, chains, cycles and kind mismatches. Linked (each pair read side by side first): gi.L04.430 → gi.L04.294, heme.L04.049 → bio.L05.049, rr.L01.092 → endo.L04.002, mic.L02.092 → endo.L04.105, neuro.L02.216 → gi.L01.034, neuro.L02.136 → gi.L01.035, mic.L07.025 → mic.L01.031, rr.L01.269 → bio.L05.059, rr.L01.239 → neuro.L05.053 (critique 2026-12-24 STEPS-CONTENT-5 and -9).

2026-12-24. `macos-14` is no longer offered ("The configuration 'macos-14-arm64-us-default' is not supported"), so the Mac second try and the `runner` input use `macos-26`. By hand the same morning, `macos-15` got no runner in 15 min while `macos-26` started in 10 and passed in 13.

2026-12-24. Content fixes from the 2026-12-24 critique (`steps-content.md`): cvs.L04 is the model lecture for deep explanations (all 49 MCQs carry `objective:` and `explanation:`, and the thin wrong-option whys were rewritten); the 29 MCQs whose key was at least 1.3× longer than any other option now have options of one form (STEPS-CONTENT-4); readable quotes for heme.L05.105 and heme.L03.060 and the book's list beside the mnemonic in pharm.L03.077 and mic.L06.017 (-6, -7); bio.L04.104 tagged high-yield (-8); stems of renal.L03.084, heme.L02.034 and pharm.L04.015 no longer give the answer away (-10); renal.L04.045 lost its pessary option for a man (-11); the six `rr.L06` cases have `why_options` (-12). Other courses add objectives and explanations in their own content PRs.

2026-12-24. `calamine` 0.38 → 0.39 (RUSTSEC-2026-0628: a crafted .xls/.xlsb/.ods file could panic or allocate without bound in the questions-from-a-file import). `cargo audit` is otherwise clean (warnings only: unmaintained or yanked crates with no fix).

2026-12-24. Deep MCQ explanations, as in Batna (#1552; critique STEPS-CONTENT-2): an open `mcq` may carry `explanation:` before `objective:`, a list of English paragraphs (`**bold**` for the deciding words) and small tables (`{ table: { columns, rows } }`), the mechanism, the deciding clue and the First Aid page (`content::Explain`; rule in `docs/CONTENT.md`). The bank shows it under «الشرح» before the why lines (`study_ui::Explanation`, already in the pinned study-ui), the Anki back carries it, and `validate` refuses an empty paragraph, an unclosed `**` or a ragged table and checks its abbreviations (and the objective's) against the course glossary. No open MCQ has one yet: courses add them in their own content PRs, cvs.L04 first as the model.

2026-12-24. The 12-17 Mac retry did not help: on 12-22 and 12-23 no macOS arm64 runner picked up the nightly or its retry, which started right away into the same busy window, and the alert job stayed silent (it read the unpicked job as skipped). `mac.yml` now runs at 04:41 UTC (off Batna's minute) and tries again at 14:19 UTC on `macos-26` only when no Mac run passed that day; any needed job that did not pass or skip now opens the alert issue (study-libs failure-alert `needs-json`). New `audit.yml` (weekly `cargo audit`), and the content feed and the lesson and study check now alert on `main` too. The `serde_json` advisory fix (#918) reaches installed apps with the next release, after a green Mac run.

2026-12-24. UX round fixes: the daily goal (`daily_minutes`, «هدفك اليومي») is set on the agenda and, with no agenda (no exam day yet, or the exam past), on its own card at the top of the planner, so «وقتي»'s goal tile always leads to it; a lecture's case tile opens its one case or the Cases list narrowed to that lecture (cleared when the screen closes); the catch-up card and the lecture read count use `count` like Batna; agenda strings moved to `i18n/plan.rs` (counted minutes, short dates, a `bdi` lesson title, the planner's weekday names on the calendar); «وقتي» isolates English titles in its notes, names its rolling 7 and 30 days, and shows time with no lesson as a plain row (study-libs #75, study-ui pinned to `6802e38`); minutes read «25د» on the timer, agenda and dashboard alike; the sign-in hints use 0–9; compact media queries end at 599.98px.

2026-12-17. Hosted macOS runners are sometimes all busy, and GitHub cancels the Mac job unstarted after 15 min. `mac.yml` now ends with a `Retry if no Mac runner` job: a scheduled run that did not pass starts the workflow once more by dispatch (a dispatched run never retries itself).

2026-12-14. Release pages look like RustDesk's (Mohamed): the shared study-libs `release-page` action writes a download table (columns Android, macOS, web; row ARM64), first-time steps and the changelog, and names the files `<App>-<version>-android-arm64.apk` and `<App>-<version>-macos-arm64.zip` (`scripts/release-notes.sh` is gone). A dry run now builds the page into the run's summary, unsigned, and publishes nothing. The update feeds keep their file names.

2026-12-12. The WebView renderer tests resolve Gradle plugins and test libraries from Google's mirror of Maven Central first, since Maven Central answers 429 to busy runners (as `scripts/android-bundle.sh` already does).

2026-12-12. The new `Alert if main breaks` job failed on every main run: the shared action's description held an expression, which GitHub evaluates. Fixed in study-libs #72 and re-pinned; its test now refuses an expression outside `runs`.

2026-12-12. Tidy Actions: `alerts.yml` and `daily.yml` are gone; each watched workflow ends with an `Alert if main breaks` job (study-libs #71), and the platform runs start from their own schedules, which GitHub fires again; about half the runs in the Actions list disappear. Actions moved to Node 24 versions and every job has a clear name (§6).

2026-12-07. Study time dashboard (Mohamed): Stats opens on a new «وقتي» tab (shared `study_ui::TimeDashboard` + `study_ui::time_stats`, study-libs #68; `stats/time.rs`, adapted from Batna). Lesson-page time is now kept per lesson and local hour, one synced setting per device and study day (`study_log.<device>.<day>`, a `DayLog`; the old `study_time.<device>` today total is carried over once); answers come from the review log. The tab shows today/week/month tiles that open what they show, a goal streak (one rest day a week, a broken streak is never shown), goal-day rate, the span against the one before, minutes per day with the goal line and accuracy beside it, a day panel, time per course and lecture, an 18-week goal calendar, hours and weekdays, and feedback lines. Progress' minutes and study days count lesson time too, and its activity card opens «وقتي». Screenshots: `STEPS_STATS_DEMO=1 APP_BROWSER_FIXTURES=<dir> cargo test -p steps-app --no-default-features export_time_fixture -- --ignored`. study-ui is pinned to study-libs main `808c0ba`.

2026-12-07. The Android preview APK runs by hand only (Mohamed: releases carry every change now): its nightly cron is gone and `daily.yml` no longer starts it; pull requests touching the Android glue still build it as a check. `release.yml` saves the `steps-android-preview` Rust cache itself, since the preview no longer warms it.

2026-12-07. A quiet study timer sits in the lesson bar (Mohamed; shared `study_ui::StudyTimer`, study-libs #66; `learn/timer.rs`, adapted from Batna): a thin ring fills toward the planner's `daily_minutes`, with today's minutes and «فاضل N» beside it; in a narrow bar (`.ls-bar` is the `study-bar` container) the minutes sit inside the ring, and in focus mode the ring is alone. A press opens a popover card (this lesson, today, goal, left) with «اخفي العدّاد» (synced setting `study_timer`). Today = answer time in the review log + active lesson-page time, one synced setting per device (`study_time.<device>`, `DayTime`; try-it answers come off it). The page script counts only visible, focused time with input in the last 3 minutes; going idle keeps the first minute. study-ui is pinned to study-libs main `2307ce8`.

2026-12-07. New content reaches stable, beta and alpha without a release (Mohamed, from Batna #1561): `content-feed.yml` (study-libs `content-feed`) builds the pack with the released app's tools and publishes a content-only feed after each content merge; its "what's new" is `steps-tools content changes` (lessons and lectures added or changed, lines with `scope`/`open`, read by older apps as plain lines). Settings › التحديثات shows the content download (size, MB so far, percent), and the content row opens «الجديد في الدروس», only those lines by build (`SheetMode::Lessons`).

2026-12-03. `alerts.yml` uses the shared study-libs `failure-alert` action and also watches CI on main, and `scripts/web/build.sh` fails before deploying when any web file passes 24 MiB, warning from 20 MiB (study-libs #63 `check-assets.py`).

2026-12-03. The web content pack ships as `pack/0`, `pack/1`, ... (20 MiB each; study-shell `split-pack.py` and `web-pack.mjs`, study-libs #62), because Cloudflare static assets refuse any file over 25 MiB and Batna's pack passed that on 2026-12-02, failing its web deploys.

2026-12-02. Settings › Updates stays usable while new lessons come in (Mohamed, from Batna #1553). A waiting content pack (and a library reopened for his own questions) is read, hashed and decoded off the UI thread (`study_platform::off_thread`, `Updater::prepare_content`, `content::Library::prepare`) and only swapped in at a calm moment (`finish_content`, dropped if a newer pack came meanwhile); `pack_settled` runs on its own thread. The content download has its own lock (`content_job`), so «نزّلها», «دوّر على تحديث» and install wait for a running check instead of dropping the tap, and a channel pick stops the old channel's content download at its next read (`content_epoch`, `get_limited_until`) and then checks the new channel. study-platform is pinned to study-libs main `00b7eae` (study-libs #61).

2026-12-02. The MH bank says when this device holds the sealed MH questions locked (no key kept here, or the key went missing): «فيه N سؤال MH مقفولين…» with a button to Settings › بياناتك, instead of showing only his own MH questions (`bank/setup.rs` `MhLocked`). On Android a Keystore that can't read the kept key is now noted in the diagnostics (`vq/vault.rs`). Cause: a phone showed 5 MH questions (his own) after its key stopped loading; the pack still carried all 1314.

2026-12-02. An inline page citation that names a figure ("figure", شكل, صورة, رسمة just before it, «بص على شكل ص 289») shows the lesson figures drawn for that First Aid page (book crops first, else the drawn SVGs; up to 3) above the text in its card (`inline_ref::figures`, `data-peek-figs` in `hover.js`; Mohamed, from Batna #1549).

2026-12-01. Explanations UWorld style, as in Batna: an open `mcq` may carry `objective:` (the one point it teaches, English) and a `case` step `why_options:` (one line per option; `validate` refuses an empty objective or a count that isn't the step's options). The objective shows through the same `vq::Objective` as a VQ question's (an open item's first, then the sealed one, then his own), a step's why lines after its pick with «الخلاصة» over its `why`, and both reach the Anki back. The why list and the objective are study-libs' `study_ui::{WhyList, Objective}` (`EXPLANATION_CSS`, loaded in `main.rs`), shared with Batna; study-ui is pinned to study-libs main `5f0a70d` (study-libs #59).

2026-12-01. CI: the GitHub Actions in `.github/` are pinned to full commit SHAs (tag in a comment), checkouts that need no git credentials set `persist-credentials: false`, and wrangler is pinned to 4.169.1 (code-scanning findings). Bump a pin by replacing the SHA and its comment together.

2026-12-01. A lesson opened from a book page or «اشرحهولي» only to look no longer becomes the last place Today reopens.

2026-12-01. Fixes from the Batna review trial (Batna issues #1538, #1539, #1541, #1542), ported here: the page quote card's linger restarts on each scroll inside it, a lesson reopened by «ارجع للي كنت فيه» keeps its × destination (`returns::Spot::Lesson.from`), study calendar labels use `i18n::count`, and the minutes unit lives in i18n.

2026-12-01. The code is under the MIT License (`LICENSE`, Cargo `license = "MIT"`, Mohamed); First Aid quotes, book figure crops and third-party files keep their own licences (`ATTRIBUTION.md`).

2026-12-01. Today's lesson button reopens the lesson left part-way on any device at its step; the place syncs at once and as the app goes to the back (§9 Last place, study-libs #56).

2026-12-01. The focus button is its icon alone on every width (study-libs #55, Mohamed); its label
stays the accessible name and tooltip.

2026-11-30. `ed25519-dalek` 3 (with study-libs `update-verify` on the same version) moves the lockfile to `curve25519-dalek` 5.1.0 for RUSTSEC-2026-0620, and nightly apt installs use the shared mirror-fallback action.

2026-11-29. On a wide lesson pane (44rem and up: tablet landscape, the Mac, wide web) a step
with reminders (تحشيشة) shows them in a side column beside the step instead of under it
(`study_ui::lesson_split`, `data-study-split-part="aside"`, study-libs #51); narrow panes and the
narrow reading width keep one column. Player: `learn/player.rs` `Stage` (`.ls-stage-main`,
`.ls-stage-aside`).

2026-11-29. Focus mode on every platform and width: the focus button (F) is the shared
`study_ui::FocusToggle` (study-libs #50) on phone, tablet, Mac and web, in lessons and running
study. On, it hides everything marked `data-study-chrome` (sidebar, rail, top bar) while a screen
shows the button (`study_ui::FOCUS_CSS`, `:root[data-study-focus]`), a lesson keeps its centred
reading column (learn.css), and on Android the status and navigation bars hide too
(`platform::system_bars::use_immersive`, `SystemBars.immersive`). Saved per device as `desk_focus`.

2026-11-29. «ارجع للي كنت فيه»: a jump from a lesson part-way (its step), a running review
session or its summary, a question paper or its results, an open case or a lecture page
(«اشرحهولي», a lecture chip, a page sheet's study buttons) leaves a way back. The page it opens
shows a bar stuck to the top of the scroller, naming the spot (lesson title and «خطوة k من n»);
it reopens that spot exactly (`learn::open_at`, ported from Batna), chained jumps go back one at
a time, × lets them go, and it hides once he is back on the spot. Order and bar are shared
(`study_shell::ReturnTrail`, `study_ui::ReturnBar`, study-libs #49); `crates/app/src/returns.rs`
says what a spot is and how to reopen it, and every open function calls `returns::leave` first.
The lesson player is now keyed by lesson, so moving to another lesson starts it afresh.
Tests: `render_tests::learn::a_jump_out_of_a_lesson_offers_the_way_back_to_its_step`, `returns::tests`.

2026-11-29. Copying selected text gives plain text everywhere (`study_shell::plain_copy_script`,
study-libs #48): a `copy` handler writes only `text/plain` (the WebView's styled HTML pasted as a
picture in some Mac apps); the desktop right-click menu (with Copy) is back, shown only over a
selection or a text field; Android no longer cancels `contextmenu`, so a long press can select
text. Test: `node --test crates/app/tests/plain-copy.test.cjs`.

2026-11-29. Lectures in the Lessons tree show their book-order number in a round badge (study-libs #47), and the open
subject and lecture show a progress bar with done of total lessons and a percentage
(study-libs #46).

2026-11-29. The Lessons tree reads by one accent rail instead of stacked fills
(study-libs #45): subjects are large rows over a hairline, the open lecture has an
accent bar, and each lesson has a node coloured by its `data-state`.

2026-11-29. The reader shows the current lesson's position and switches between
lecture completion and Today's lesson completion. Arabic and English paragraphs
use explicit reading direction and tighter default line spacing.

2026-11-29. The Lessons index uses the shared curriculum tree. Subjects open their
lectures inline, and each lecture keeps its lessons and their First Aid page
ranges together. A lesson opens its player and the lecture page is a separate action.

2026-11-29. Back to Steps after Google sign-in, Share and the update-notice tap no longer start a second Steps screen (it crashed Kabar after a manual install): `StepsFront` moves the running task forward and `MainActivity` is `singleTop`. Diagnostics keep the last Java crash and Rust panic for the next start.

2026-11-28. The oral think timer counts the time that really passed (unpaused) instead of summing 100 ms ticks, which ran late on a busy device and failed the Mac run's `an_enumeration_asks_what_else_after_the_think_time` test.

2026-11-26. The Release workflow publishes by default and only warns when Nightly checks or Mac has no green run on the commit, the same flow as Batna and Kabar (Mohamed); "Dry run" stays as an option.

2026-11-26. UI review follow-ups: the welcome and Today use Steps' own stair-to-the-summit drawing and Step 1 / First Aid copy, the session-length chips sit in one even row, the summit dot no longer covers the days-left pill, a self-assessment day's start opens Scores to log the result, and a day with no new lessons says so instead of "خلّصت الدروس". Lesson terms are set at weight 500 so the key pill is the one stand-out, and the Lessons search and abbreviations chip share one row.

2026-11-24. The lesson disclosure opens more assignments in place. Lesson titles and the lesson quiz have separate actions.

2026-11-24. The release gate filters Nightly and Mac workflow results locally after looking up the release commit, because the Actions status filter can omit successful runs.

2026-11-24. Today groups assigned lessons by course in curriculum order, shows the next unfinished lesson, and folds extra lessons into each course card. The shared study-ui component presents compact mobile rows, theme-aware scrolling and subject headings, localized minute badges, and optional quizzes.

2026-11-26. The study calendar shows total planned minutes in each date cell and opens a lesson from its full row. The month and selected day sit side by side when the calendar has enough space. The calendar shows the full month at every viewport width.

2026-11-24. Progress shows the study calendar from recorded activity through the planned exam. Today stays on today's items. Unfinished lessons are redistributed as the study day rolls over.

The WebView Back stack and Settings keyboard boundary use study-shell (2026-11-24). Steps owns its screen policy and native Android bridge.

The shared Dioxus and CSS audit lives in study-testkit (2026-11-24). Steps retains its CSS class policy and screen-specific tests.

- 2026-11-23. In wide lessons, choices and sorting bins share horizontal space in both focus and standard views. The narrow reading setting keeps its measure. Inline citations, glossary terms and cross-lesson reminders can show a hint in place. Page excerpts use the current source and stay hidden until the answer is revealed.

*Last updated: 2026-11-29.*

### State
- 2026-11-24. Use shared SQLite snapshot encoding and Mac bundle staging. Keep schema migrations, update policy and signing checks with the app.

- 2026-11-24. Write Anki archives with the shared collection and media packager. Keep the app's deck hierarchy, note models, identities and content mapping.

- 2026-11-24. Pin the common Dioxus renderer, use shared settings search, and compute FSRS review intervals with the shared rounding rule. Keep local study clocks and serialized ratings.

- 2026-11-24. Use shared Worker SQL and the pinned Dioxus installer. Assessment and Anki use common seeded option ordering, and the lesson player uses shared focus behavior. Settings use the shared navigation surface.

- **Latest release:** `2026.11.15` (beta, build 443), with the shared study-libs integration. <https://github.com/MohamedRef/Steps-app/releases/tag/v2026.11.15>
- **Dependency security (2026-11-24):** the lockfile updates `cookie` to 0.18.3 and `url` to 2.5.9 for RUSTSEC-2026-0594 and RUSTSEC-2026-0592, and moves to the patched Calamine/Quick-XML, ZIP, and RSA releases for question imports, Anki exports, and Google token verification.
- **Earlier releases:** `2026.11.13` (2026-11-22, alpha channel, build 434 at a27a466): Mac and Android, with full question previews and a list of the additions from the latest import (#852). <https://github.com/MohamedRef/Steps-app/releases/tag/v2026.11.13>. Earlier: `2026.11.12` (2026-11-22, alpha channel, build 432 at f53f543): Mac and Android, with fixes for returning to MH, choosing ZIP archives with question images on Android, and opening tabs, questions and lessons through More and search (#848, #849, #850). <https://github.com/MohamedRef/Steps-app/releases/tag/v2026.11.12>. `2026.11.11` (2026-11-20, alpha channel, build 427 at 26e626e): APK, Mac app, web and Steps Cloud, with questions from a file showing what a file does, question by question, like Anki's import log (#842, #844), and APK builds that search Google's mirror of Maven Central and retry only Gradle (#845). <https://github.com/MohamedRef/Steps-app/releases/tag/v2026.11.11>. `2026.11.10` (2026-11-20, Android's questions picker offering Excel, zip and YAML (#834), and a file shared to Steps or opened with it from another app opening the import with it read (#836)), `2026.11.9` (2026-11-20, the fixes for #829, #830 and #831: the Mac update card explains macOS's read-only copy, content that needs a newer app says so, MH questions from a file join the MH bank, and an unknown lecture names its course's), `2026.11.8` (2026-11-19, MH as a bank of its own with each question's video, the 1,314 MH questions reviewed against their videos, and questions from a file), `2026.11.7` (2026-11-19, the tab in view going back to its start on a second tap), `2026.11.6` (2026-11-19, the 2026-11-19 UI/UX pass), `2026.11.5` (2026-11-19, the sealed VQ bank's 1,314 questions and the bank's Step 1 test screen), `2026.11.4` (2026-11-16), `2026.11.3` (2026-11-14), `2026.11.2` (2026-11-13), `2026.11.1` (2026-11-09), and before the calendar numbers `1.0.0-alpha.1` to `alpha.3` (2026-11-05 and 2026-11-06).
- **Content:** all 84 lectures written (16 First Aid courses + Rapid Review), <!-- counts -->about 10,040 items (5,440 cards, 1,720 MCQs, 1,170 clozes, 980 tables, 580 lists, 140 orders, 6 cases), 360 lessons and 1,550 glossary terms<!-- /counts -->, with First Aid coverage gaps filled after alpha.1. All `unverified` until I approve them.
- **Quality:** two full review rounds (code, platform, UX, content by course) on 2026-11-04 and 2026-11-05; every finding of every severity was fixed before alpha.1.
- **Sync:** Steps Cloud is live with Google and password sign-in. The lesson place syncs live, and Today reopens it on any device (2026-12-01).
- **Sources:** First Aid 2026, and my VQ question bank (`vq`, which I call MH), which is sealed: all 1,314 questions are written in, each under the First Aid lecture and topic it tests (`content/<course>/vq/`, 522 with a figure, each with the video that explains it), reviewed against verbatim transcripts of their videos on 2026-11-19 (#825), `unverified` until I check them in the app ([VQ.md](VQ.md)). My own questions come in from files ([OWN-QUESTIONS.md](OWN-QUESTIONS.md)). B&B videos and UWorld ids come from a public mapping document ([QBANK.md](QBANK.md)).
- **In `2026.11.5`** (after `2026.11.4`): the sealed VQ bank (2026-11-18): `steps-tools vq keygen | open | seal`, its checks in `validate` (CI opens them with the secret `STEPS_VQ_KEY`), and in the app the key card in Settings › بياناتك, figures above options, the educational objective after the why lines, the `VQ-0001` chip, the «أسئلة VQ» filter and quick search by number; then its 1,314 questions, sealed, one PR per course at a time (#768-#813, 2026-11-18). `2026.11.4` carried everything up to 7041d3c, the fixes of the 2026-11-16 review included (below); `2026.11.5` carried everything up to b52448f.
- **The bank's papers as a Step 1 test screen** (2026-11-18, `bank/`, in Steps' own look): a top bar with the paper's kind, «سؤال N من M», the VQ number, «علّم», the moves, lab values, a note, the clock (time left, or the time on the question in tutor mode) and «إنهاء البلوك», compact under 600dp; a navigator (a column from 840dp, a sheet from «N / M» below it) with each question's state in colour and a symbol; strike-out by long press or right click and stem highlights («لوّن»), both kept with the paper, with a one-time tip on phones; Enter confirms and ← / → move, while Escape only closes sheets; a verdict over an answered question, kept in view below the bar; a paper left with ✕, timed or tutor, waits on the device («كمّل البلوك»); and the end-of-block summary (score, time, counts, the average over answered questions, a table of the questions, per course) with a review of what was missed («راجع الأسئلة الغلط», or «راجع الغلط واللي ما اتجاوبش» when some went unanswered), counted inside what it shows, and a new block from the misses and marks that names its size before it starts. A mark outlives its paper: marked ids are the synced setting `bank.marked`, and the setup can draw from them («المتعلّم عليه»).
- **In `2026.11.6`** (after `2026.11.5`): the 2026-11-19 UI/UX pass of the web build (44 findings at phone, tablet and desktop sizes, light and dark): the bank's paper (above, #818); Today, Settings, progress, quick search, the dictionary, oral and onboarding (#817); and the study session and lessons: one filled grade (the suggested one), only the grade row sticky on phones with the reasons behind one line, intervals that read «5 ساعات», neutral blanks after «مش فاكر، وريني», an honest early end, tables that fit a phone, matching that reads as pairs, Arabic explanation and mnemonic lines right to left, one marker per key term, and a session started from Today staying under Today; and the customise footer flush at the foot of the screen (#820). `2026.11.6` carried everything up to 2716f94.
- **In `2026.11.7`** (after `2026.11.6`): the tab in view, tapped again, goes back to its start (a page over it closes; the bank's result and the study summary give way to their setup; a paper or a session in progress stays; #822). `2026.11.7` carries everything up to c2d5118.
- **In `2026.11.8`** (after `2026.11.7`): MH as a bank of its own, with each question's video, and the 1,314 questions reviewed (#824, #825); and questions from a file (#826), below. `2026.11.8` carries everything up to 0540de1.
- **In `2026.11.9`** (after `2026.11.8`, carries everything up to fd402f0): content that needs a newer app («فيه محتوى جديد محتاج نسخة أحدث من Steps») is told apart from a failed fetch, and waits for the app update (#830). On the Mac, an update that can't be written because macOS runs Steps from its read-only copy of a downloaded app (App Translocation: not moved to Applications, or still marked as downloaded) now says so and gives the one-time fix, with a button that copies the `xattr` line (2026-11-20). His own questions filed under the category `MH` join the MH bank itself (`ownq::is_mh`), and a lecture id that isn't one names the lectures its course has (#831).
- **In `2026.11.10`** (after `2026.11.9`, carries everything up to 130f82c): on Android, «اختار ملف» for questions from a file offers Excel, zip and YAML files too; it had used the restore picker, which offers only JSON (#834). Each caller names its picker types (`platform::documents::BACKUP`, `QUESTIONS`). A file shared to Steps, or opened with it, from another app (an Excel sheet, a zip, JSON or YAML) opens Settings › بياناتك with it already read: a Steps backup in the restore card, anything else in questions from a file (#836, `crate::inbox`, `PendingFile` in Share.kt). CI: the APK build retries when Maven doesn't answer, and dx comes from the Actions cache (#837).
- **In `2026.11.11`** (after `2026.11.10`, carries everything up to 26e626e): questions from a file show what a file does, question by question, like Anki's import log (`ownq/report.rs`): before «ضيفهم» what it would add, change, keep and leave out, and after it what it did, each question with its id, lecture, page, the start of its stem, its answer, and what changed; a question opens in the bank with a tap, and a category opens its bank.
- **Questions from a file** (2026-11-19, [OWN-QUESTIONS.md](OWN-QUESTIONS.md)): Settings › بياناتك › «ضيف أسئلة من ملف» reads an Excel sheet, JSON or YAML, alone or in a zip with figures, says what is wrong with which row, and adds the rest to the synced `own_questions` and `own_images` tables; each category is a bank of its own, and each question joins the First Aid lecture its page or lecture id names. A file again updates questions by category and id. The template is `crates/app/src/ownq/steps-questions-template.xlsx`, also offered by the card.
- **MH, a bank of its own** (2026-11-19): the VQ bank as a bank of its own, «أسئلة MH» (2026-11-19, my name for it; numbers stay `VQ-0001`): a switch at the top of the bank, an entry in the side menu and More, its own heading and past papers, and practice and blocks drawn from it alone (`exam::Set`); each question's video (`sealed::Video`, pack schema 4), its title and link after the objective, and in quick search by number.

### Roadmap
- **Next beta** (calendar numbering, §10): ship the dependency patches after the release checks pass.
- **More sources:** Pathoma, Sketchy, UWorld notes and my own materials, merged into the First Aid lectures and topics as they arrive ([SOURCES.md](SOURCES.md)). With the first one, `steps-tools refs` must learn to read its text.
- **VQ review:** I check the VQ questions in the app, starting with those whose key or options were rebuilt from the bank's own explanation (their list is kept with the conversion notes, outside the repo).
- **Approvals:** I check items against the book in the app and export my verdicts; fixes follow per lecture.
- **Smaller files:** keep splitting the busiest shared files, one area per PR, with no change in behaviour. Done so far: UI text, unit tests, the lesson module.
- **Beta, then stable:** after daily use of the alphas; I decide when.
- Features that copy a commercial question bank stay low priority: I already have the banks.
- **Exam:** Step 1 around September 2027 (date not fixed). Since May 2026 it is 14 blocks of 30 minutes, up to 20 questions each.
- **Phone touch and quick search (2026-11-09, from Batna #746-#751 and #758):** every phone control in the shell, lists, bank and tables is a full 48dp target; the Study progress row splits into a meter row and an Undo/End row under 600dp; the top bar has a search button (`shortcuts::SearchButton`) for «دوّر بسرعة», which gives focus back to it when closed. `crates/app/tests/screens-browser.cjs` checks these at 320 and 384px, a 520px-tall (keyboard-up) Study screen, and `mobile-touch-browser.cjs` the list, bank and table controls. The nightly Cloud end-to-end test builds the Worker with `--no-opt` in a throwaway `wrangler.e2e.toml` and uses a cached `wasm-bindgen` CLI built at the Cargo.lock version, so GitHub release-download 504s no longer stop it (Batna #760, #762).
- **Own sounds and glass (2026-11-13, #675):** the last parts shared with Batna are replaced: new `step-N`/`summit-N` sounds and the Frost glass style (§11).
- **Calendar versions (2026-11-09, from Batna #768, Mohamed's pick):** the next release is `2026.11.1`, tagged `v2026.11.1`, with `Steps-<version>-android.apk`, `-mac.zip` and `SHA256SUMS.txt`; installed alpha.3 builds take it as an ordinary update (higher version and versionCode, same keys and feeds).

### Known issues
- **2026-11-22:** the question import previews complete questions before saving. The result summary opens the added questions from that file; a saved question can also be opened from its preview in the bank.
- **2026-11-22:** direct question and lesson links now reveal their destination over a tool page; selecting a tab from More, search or the keyboard follows the same rules as the tab bar.
- **2026-11-22, on `2026.11.11`:** the MH shortcut could leave UWorld covering the bank when returning to MH. Opening a bank set now dismisses the page covering it.
- **2026-11-20, Maven:** Gradle couldn't fetch its Kotlin plugin from Maven («Could not find org.jetbrains.kotlin:kotlin-gradle-plugin») in the `2026.11.9` release and in #835's build, a few minutes at a time; a re-run passed. The APK build now tries again by itself (`scripts/android-bundle.sh`, #837; `2026.11.10` built at the first try). The `2026.11.11` dry run then failed all three tries: Gradle remembers a miss, so its retries failed at once, and each one rebuilt the Rust library for nothing. Since then the build also searches Google's mirror of Maven Central, and a retry runs only Gradle, with `--refresh-dependencies`.
- **#834** (2026-11-20, on `2026.11.9`): on Android the questions-from-a-file picker greyed out Excel and zip files. Fixed in #835, in `2026.11.10`. On 2026-11-22, some providers could still grey out ZIP archives. The picker now allows them regardless of the provider's type, and the importer checks the file after selection.
- **2026-11-20, found updating to `2026.11.8`:** #829 a Mac update failed with "Read-only file system" when Steps ran from macOS's read-only copy (not in Applications, still marked as downloaded); #830 content needing a newer app said "will try again later". Both fixed in #828, in `2026.11.9` (the one-time Mac fix is in the update card; the README's install steps stand). #831: see the questions-from-a-file fixes.
- **#831** (2026-11-20, his first file of questions): lecture ids that don't exist (`imm.L08`, `cvs.L11`) were refused with no way forward, and MH questions would have opened a second MH bank. Fixed in #832, in `2026.11.9`: the message names the course's lectures or the page as the way, and `MH` joins the MH bank.
- **Review of 2026-11-13** (on 150add5) opened #662 to #677; they are being fixed one PR per issue. Done here: Rust pinned to 1.100.0 with cross targets only where needed (#674); #677 (57 remote branches with a tool name in their prefix) was closed as not planned at the time, and the merged branches were later deleted under #752.
- **Review of 2026-11-16** (on c9b34cf) opened #743 to #752. Fixed the same day: the bank's topic chip no longer names the answer (#743), each course glossary explains its own abbreviations (#744), lesson check cues (#746), Today leads with the lesson before a lecture's first cards (#747), the Cases screen is «حسابات» (#748), hooks on the long recall lists (#749), the phone tagline and the bank's answer footer (#750, #751). #745 (Steps opens in Batna's look) was settled the same day by my choice: the petrol default, the first screen and its wording stay as they are, and the looks I was shown are theme choices (Indigo day «نيلي فاتح» and «نيلي زي الجهاز» added beside Scrubs). #752 (merged branches on the remote) was fixed on 2026-11-20.
- **#752 merged branches on the remote** (2026-11-16): fixed (2026-11-20). "Automatically delete head branches" is on, and the merged branches were deleted from the remote (leaving `main` and 5 unmerged branches).
- **#667 high-yield on 58% of items** (2026-11-14): fixed. The tag now follows the book's own emphasis (red bold mnemonics, "most common", "classic" and the like), about 1,380 of 9,000 First Aid course items plus all 1,036 Rapid Review items; the courses were retagged one PR each, and `validate` refuses a course over 30% (`rr` exempt).
- **#744 abbreviations showed another field's meaning** (2026-11-16): fixed. Every course glossary now explains each abbreviation its lessons and items show (2,183 entries added, US spelling), the shared file went from 2,154 terms to the 836 Steps uses, and `validate` refuses a course term that only another file explains.
- **#746 answer cues in lesson checks** (2026-11-16): fixed. The key is the single longest option in 129 of 621 check questions (20.8%, from 38%), and `validate` now reports and limits it as it does for the bank.
- **#839 / #840 Nightly later-dates check** (2026-11-20, on 6015648): `render_tests::verify::an_mcq_answer_is_edited_from_the_bank` called `App::tap` on the right option, so when the time-seeded draw picked an MCQ whose key was `"5"` (`repro.L03.046`) it tapped the navigator's question 5 instead. Fixed on `main` (`App::answer` scopes option clicks to `.q-options` and matches `.answer-text` first); #840 closes itself when Nightly passes again.
- Not yet confirmed on a real phone: the lock/unlock screen-freeze fix (`vendor/`), and restoring a Study session after Android ends the app.

## 13. Where things live outside the repo

The project files folder is a shared working folder that sits beside the repo (on the server it is `/mnt/project-files/`). It holds what must never be in git.

| What | Where |
|---|---|
| First Aid 2026 PDF | my Mac: `~/Shared Folder/USMLE/Books`; also the project files folder |
| Book text per lecture (reading order with `=== book page N` markers, and a column-preserving `.layout.txt` copy) | project files: `steps/courses/<course>/text/LNN.txt`; whole pages by PDF number in `steps/book/pNNN.txt`. If lost, regenerate from the PDF with `pdftotext` (printed page = PDF page − 22) |
| References read by eye | project files: `steps/courses/<course>/verdicts/LNN.tsv` |
| Research reports (apps, question banks, study methods) | project files: `steps/research/` |
| Review round briefs and results | project files: `critique/round-2026-11-04/`, `critique/round-2026-11-05/` |
| Batna | `MohamedRef/Batna-app`; on my Mac in `~/Documents/projects apps` |
| Release keys | my Mac (`~/.steps/`, Keychain) and the encrypted backup (§10) |
| Consoles | Cloudflare dashboard (Workers & Pages); Google Cloud Console, project "Steps" |

## 14. All docs

| Doc | About |
|---|---|
| [RUN.md](RUN.md) | running the app on each device, data files, env variables |
| [CONTENT.md](CONTENT.md), [LESSONS.md](LESSONS.md), [AUTHORING.md](AUTHORING.md) | writing items and lessons, and the commands around them |
| [SOURCES.md](SOURCES.md), [CONTENT-IDS.md](CONTENT-IDS.md), [WORKSTREAMS.md](WORKSTREAMS.md) | other sources, ids, folder ownership |
| [VQ.md](VQ.md) | my VQ question bank: the key, the sealed files, editing them, unlocking a device |
| [OWN-QUESTIONS.md](OWN-QUESTIONS.md) | questions I add from a file: the template, the columns, updating, storage and sync |
| [QBANK.md](QBANK.md), [ANKI.md](ANKI.md) | UWorld and B&B data; the Anki export |
| [DESIGN.md](DESIGN.md), [UI-MAINTENANCE.md](UI-MAINTENANCE.md) | design system; UI architecture and rules |
| [SCREENS-BROWSER-QA.md](SCREENS-BROWSER-QA.md), [SETTINGS-BROWSER-QA.md](SETTINGS-BROWSER-QA.md) | browser checks |
| [CLOUD.md](CLOUD.md), [WEB.md](WEB.md) | Steps Cloud; the web app |
| [RELEASE.md](RELEASE.md), [COMPATIBILITY.md](COMPATIBILITY.md), [CONTENT-DELIVERY.md](CONTENT-DELIVERY.md) | releases, keys and updates; version compatibility; content packs |
| [BATNA-SYNC.md](BATNA-SYNC.md) | porting improvements from Batna |

— Mohamed Refaat
