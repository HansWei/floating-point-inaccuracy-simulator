# floating point inaccuracy simulator

A simple and extremely long clicker game where every number is shown exactly as the
computer stores it. Originally written in Python with Tkinter by **PZ**; this repository
also has a browser version, ready for GitHub Pages, itch.io or any static web host.

**Play in the browser:** https://hanswei.github.io/floating-point-inaccuracy-simulator/
(full game: [/full/](https://hanswei.github.io/floating-point-inaccuracy-simulator/full/),
demo: [/demo/](https://hanswei.github.io/floating-point-inaccuracy-simulator/demo/)).
Desktop apps for Windows and macOS, and zips for offline play, are on the
[Releases](https://github.com/HansWei/floating-point-inaccuracy-simulator/releases) page
(see [Desktop apps](#desktop-apps-windows-and-macos)).

Two editions:

- **full game** (`original/floating_point_inaccuracy_simulator.py`): win at 10^63 score, 24
  achievements plus 5 hidden ones, milestones, four prestige upgrades.
- **demo** (`original/floating_point_inaccuracy_simulator_demo.py`): the original is won at
  5000 score; the web demo is won at **1000** score. The web demo also has 22 achievements,
  scaled down from the full game. They were added
  to a desktop copy first (`desktop/floating_point_inaccuracy_simulator_demo.py`), which
  is the reference the web demo is tested against; see [Demo achievements](#demo-achievements).

The joke of the game is that every number is shown raw, so `0.1 + 0.2` shows up as
`0.30000000000000004`. The port therefore reproduces Python's arithmetic **and** Python's
float printing digit for digit. Tests run the untouched original files and the web
version side by side and require every value and every pop-up to match.

| full game | achievement pop-up | demo on a phone |
|---|---|---|
| ![main screen](screenshots/full-main.png) | ![achievement](screenshots/full-achievement.png) | ![demo, 360 px wide](screenshots/demo-mobile.png) |

## Quick start

```bash
python3 tools/build.py          # writes dist/ (Python 3.8+, standard library only)
open dist/full/index.html       # or double-click it; no server needed
```

To try it the way a website serves it (landing page with both editions):

```bash
python3 -m http.server 8765 --bind 127.0.0.1 --directory dist
# then open http://127.0.0.1:8765/
```

The build produces one self-contained `index.html` per edition (about 75 KB and 68 KB, no
external requests), a zip for each, and `dist/index.html`, a landing page that links both
editions when `dist/` is hosted as one site:

| file | upload to |
|---|---|
| `dist/floating-point-inaccuracy-simulator-web.zip` | the full game's itch.io page |
| `dist/floating-point-inaccuracy-simulator-demo-web.zip` | the demo's itch.io page |

Controls: click or tap **increment**; <kbd>Space</kbd> also increments (holding it down
does not auto-click); <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> switch between the main,
upgrade and prestige menus.

## Publishing on itch.io

You need an itch.io account. Do this once per edition (full game and demo are best as two
separate project pages, because a page can only have one "played in the browser" upload):

1. Run `python3 tools/build.py`.
2. On itch.io choose **Upload new project**.
3. Set **Kind of project** to **HTML**.
4. Under **Uploads**, upload the edition's zip and tick **This file will be played in the
   browser**.
5. Under **Embed options**:
   - **Embed in page**, viewport **640 × 560** (the layout also adapts to any other size).
   - Tick **Mobile friendly** (orientation: portrait or default). Phones then open the
     game full screen.
   - Optional: **Fullscreen button**. Leave **Scrollbars** off.
   - **Click to play** can be turned off: the page is tiny and has no sound.
6. Fill in the title, cover image and description (the screenshots in `screenshots/`
   can be used), then **Save & view page** and play it once in the preview before setting
   visibility to **Public**.

To update a published game later, either upload the new zip and delete the old one, or use
butler, itch.io's uploader, which keeps the upload and only sends changes:

```bash
butler login                                    # once
tools/publish_itch.sh <user>/<full-slug> <user>/<demo-slug>
```

### Saves on itch.io

Progress is saved automatically in the player's browser (`localStorage`) every second and
when the tab is hidden. Each edition uses its own key, because all itch.io HTML games share
one storage origin. If a browser blocks storage inside the itch.io frame (some privacy
settings do), the game shows a warning and still runs; **export save** and **import save**
let players move or back up progress. The full game's export is the same `save.json` format
as the desktop version, so a desktop save can be imported and vice versa.

### Other hosts

The zips are plain static files, so they also work on Newgrounds, Game Jolt (HTML game
upload), GitHub Pages (next section), Netlify or any web server. Portals such as Poki or CrazyGames
additionally require their own SDK for ads and analytics, which this port does not include.

Hosts that build from the repository must run the build and publish `dist/`, not
`web/src/` (that folder holds templates with `{{TITLE}}` and `{{SCRIPTS}}` placeholders):

- **Build command:** `python3 tools/build.py` (Python 3, standard library only)
- **Output directory:** `dist`

For **Tencent Cloud EdgeOne Pages** these settings are already in `edgeone.json`; import the
repository and deploy. For Netlify, Vercel or Cloudflare Pages, enter them in the project's
build settings.

## Publishing on GitHub

`.github/workflows/publish.yml` does it all:

| when | what happens |
|---|---|
| every push and pull request | builds both editions, runs `tests/smoke.js` and `tests/i18n_check.js`, keeps the two itch.io zips as a workflow artifact (run page, **Artifacts**); builds the desktop apps on macOS and Windows, runs their self-test and keeps them as the `desktop-macos` and `desktop-windows` artifacts |
| push to `main` | also deploys the site to GitHub Pages: the landing page, `/full/` and `/demo/` |
| push of a tag `v*` | also creates a release with the web zips and the desktop apps attached, with the notes in `.github/release-notes.md` |

Pages is set to **Settings > Pages > Source: GitHub Actions**. To redeploy without a code
change, open the **Actions** tab, choose **build and publish** and **Run workflow** on
`main`.

To publish a release (for example after a game update):

```bash
git tag v1.1.0 && git push origin v1.1.0
```

Before tagging a new version, set the same version in `desktop-app/package.json`,
`desktop-app/src-tauri/Cargo.toml` and `desktop-app/src-tauri/tauri.conf.json`; the
Windows installer file names and the apps' version information use it.

Saves on Pages work as on itch.io. Each edition keeps its own `localStorage` key; the site
origin is `hanswei.github.io`, which is shared with the account's other Pages sites.

The parity and browser tests are not run in the workflow, because they compare against
macOS Python, whose float results differ slightly from Linux. Run them locally before
publishing a change to the game logic (see [Tests](#tests)).

## Desktop apps (Windows and macOS)

The desktop apps are the web version in its own window, made with
[Tauri](https://tauri.app/): the same `index.html` from `dist/full` or `dist/demo`, shown
by the system's web view (WebKit on macOS, Edge WebView2 on Windows). Each app is about
3.5 MB, works offline, and keeps its save between launches. The full game and the demo
are two separate apps with separate saves.

| file on the Releases page | system | how to run |
|---|---|---|
| `floating-point-inaccuracy-simulator-macos.zip` (and `-demo-macos.zip`) | macOS 11 or later, Intel and Apple silicon | unzip, move the app to Applications, open it |
| `floating-point-inaccuracy-simulator-windows-setup.exe` (and `-demo-windows-setup.exe`) | Windows 10 or 11 | run it; installs for the current user, no admin rights; uninstall from Settings > Apps |
| `floating-point-inaccuracy-simulator-windows-portable.zip` (and `-demo-windows-portable.zip`) | Windows 10 or 11 | unzip and run the `.exe`; nothing is installed |

The apps are not signed with a paid Apple or Microsoft certificate, so the first launch
shows a warning:

- **macOS** refuses the first launch because Apple "could not verify" the app. Open **System Settings >
  Privacy & Security**, scroll down and click **Open Anyway**. If no button appears, run
  `xattr -cr "/Applications/Floating Point Inaccuracy Simulator.app"` in Terminal once.
- **Windows** SmartScreen says "Windows protected your PC". Click **More info**, then
  **Run anyway**.

Removing the warnings needs an Apple Developer ID (99 USD a year, then notarization) and
a Windows code-signing certificate; Tauri signs with them when they are set as the
[environment variables it documents](https://tauri.app/distribute/sign/macos/).

Differences from the web version: **export save > download** puts `save.json` in the
Downloads folder (macOS may ask once for permission), and saves live in the app's own storage
instead of the browser's: `~/Library/WebKit/io.github.hanswei.fpis` on macOS
(`.fpis.demo` for the demo) and `%LOCALAPPDATA%\io.github.hanswei.fpis` on Windows. To move
a game between the browser and an app, use **export save** and **import save**.

### Building the apps yourself

Needs Python 3, Node.js 18+, [Rust](https://rustup.rs/) and, on Windows, the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) (Visual Studio C++ build
tools; WebView2 ships with Windows 10 and 11).

```bash
python3 tools/build.py                       # the apps show dist/full and dist/demo
cd desktop-app && npm ci
npx tauri build --bundles app                # macOS; Windows: --bundles nsis
npx tauri build --bundles app --config src-tauri/tauri.demo.conf.json   # the demo
```

The apps appear in `desktop-app/src-tauri/target/release/bundle/` (`macos/` or `nsis/`).
CI builds one macOS app for both Intel and Apple silicon with
`--target universal-apple-darwin`.

`tools/desktop_selftest.py <app binary> full|demo` starts an app twice with
`FPIS_SELFTEST` set: each run clicks five times, saves, downloads an exported save and
quits, and the second run must find the first run's clicks. Without that variable the
apps run normally.

### Desktop builds on itch.io

itch.io pages can offer the desktop apps next to the browser version. Upload each file
with butler to a channel named after the system, so the itch.io app installs the right
one:

```bash
butler push floating-point-inaccuracy-simulator-macos.zip <user>/<game>:mac
butler push floating-point-inaccuracy-simulator-windows-portable.zip <user>/<game>:windows
```

### Desktop approaches compared

| approach | app size | same game as the web version | verdict |
|---|---|---|---|
| **Tauri** (chosen) | about 3.5 MB; uses the system web view | yes, the same `index.html` | small; one project builds the macOS and Windows apps |
| Electron | about 100 MB per app; bundles Chromium | yes | works, but 30 times bigger for a clicker |
| PyInstaller of the Tkinter originals | about 10-20 MB | no: the originals lack languages, the demo's achievements and the 1000 goal, and their save-file path needs changes inside a frozen app | would ship an older game |
| pywebview (Python wrapper around the web view) | about 15 MB with Python bundled | yes | the same idea as Tauri, but bigger |
| Progressive web app ("Install" in the browser) | none | yes | no file to hand out or put on itch.io |

## Languages

The web versions can be played in **English, Chinese (中文) and Spanish (Español)**. Pick a
language with the 🌐 menu at the bottom of the page; the choice is kept in the browser. A
link can also choose it with `?lang=en`, `?lang=zh` or `?lang=es` (for example
https://hanswei.github.io/floating-point-inaccuracy-simulator/full/?lang=zh). Without either,
the game follows the browser's language and falls back to English.

Only the words change. Numbers are always shown raw, exactly as in the original (that is the
joke), and saves are the same in every language. The game rules keep producing the original
English text, and `web/src/i18n.js` translates it just before it is shown, so the parity tests
with the Python games are unaffected. To add a language, add a column to the `EXACT` and
`PATTERNS` tables in `i18n.js` and an entry to `LANGUAGES`; `node tests/i18n_check.js` lists
every text that still needs a translation.

Achievement pop-ups carry a gold **"🏆 achievement unlocked!"** label (**"secret achievement
unlocked!"** for the hidden ones), so they stand out from other messages.

## How the port works

```mermaid
flowchart LR
  subgraph browser ["index.html"]
    ui["ui.js: tabs, pop-up queue, 1 s tick, autosave"] --> i18n["i18n.js: Chinese and Spanish text"]
    ui --> engine["engine-full.js / engine-demo.js: game rules"]
    engine --> pyfloat["pyfloat.js: Python int/float semantics, repr, log"]
    engine --> savejson["savejson.js: save.json read/write"]
    pyfloat --> powx["pow-exceptions.js"]
  end
  orig["original/*.py and desktop/*.py"] -.->|"same steps"| parity["tests/test_parity.py"]
  engine -.->|"tests/replay.js"| parity
```

- **Python numbers in JavaScript** (`web/src/pyfloat.js`). Python ints are BigInt and
  Python floats are JS numbers; mixed arithmetic follows Python's rules (int + int stays
  int, anything with a float becomes float). `str()` of a float uses Python's repr rules
  (shortest round-trip digits, `e+16` style exponents, `.0` on whole numbers).
- **Powers.** Upgrade costs use `0.9 ** n`, `1.5 ** n`, `0.95 ** n` and so on. JavaScript's
  `Math.pow` disagrees with Python in about 9% of these cases, which would change costs.
  The port computes the exactly rounded power with BigInt, then applies a table of the 39
  cases (out of about 12,000 that the game can reach) where Python's C library is itself one
  unit off. `tools/gen_pow_exceptions.py` regenerates the table.
- **Logarithms** (`log(score, 10)` and `log(score, 5)` for prestige points and progress).
  JavaScript's `Math.log` is not exact and differs between browsers, which can turn 9
  prestige points into 8 right next to a power of 10. The port computes a correctly rounded
  log with BigInt instead (`crLog`). macOS's C library is not always correctly rounded
  either (about 1 input in 7,000 is one unit off), so `tools/check_log_rounding.py` scans
  every score near every prestige and progress boundary, up to the largest float (15.7
  million scores), and confirms the truncated results always match Python.
- **Rules** (`engine-full.js`, `engine-demo.js`) are a line-by-line port of the original
  functions, keeping their names and quirks (for example an achievement's reward is
  evaluated twice, and the full game's prestige resets upgrade levels to 0 while the demo
  resets them to 1).

## Demo achievements

The original demo has no achievements. The web demo adds the full game's system, scaled
to a game that is won at 1000 score. The change was made in Python first, in
`desktop/floating_point_inaccuracy_simulator_demo.py` (a copy of the original demo plus
the achievement code, started like the original with `python3 desktop/...`; the tests run
it with a stand-in for Tkinter), so the web demo is tested against real Python like
everything else. Without any achievement unlocked it plays
exactly like the original demo, apart from the lower win score
(`test_demo_rules_unchanged_apart_from_achievements`).

| achievement | goal | reward |
|---|---|---|
| the name of the game | score reaches 0.30000000000000004 (three clicks) | 1e-17 score |
| beginning of the end | first click | |
| making progress | 100 score | +5% passive, +5% all income |
| halfway there! | 500 score | +2% all income, 1 prestige point |
| time wasters: wasters of time | 200 score before earning any prestige point | -1 score |
| lol | first prestige point earned | -0.1% all income |
| hoarder | 10 prestige points at once | +1% clicking |
| carpal tunnel syndrome | 1000 clicks | 10% of score, +1% passive |
| filler text | 1947 clicks | 1% of score, +1% clicking, 1 prestige point |
| autoclicker | 10000 clicks | +1% clicking, +0.5% all income |
| cheater! | more than 20 clicks per second on average | -20% of score, -10% clicking, +1% passive |
| i got you a gift! | 492 seconds played | +1% all income, 1 prestige point |
| stop. | 600 seconds played | |
| go touch grass | 24 hours played | +5% all income, 1 prestige point |
| bankruptcy | 100 upgrade clicks you could not afford | |
| need a loan? | 1000 upgrade clicks you could not afford | 10% of score, -1% clicking |
| free sample | an upgrade that cost 0 (after 7 or more "cheaper upgrades") | 2.5 score, 1 prestige point |
| 100 percenting ... (demo) any % speedrun | every achievement above | +5% all income, 5 prestige points |
| why? (hidden) | prestige with less than 10 score | -1% all income |
| take a break. (hidden) | 42 unaffordable clicks, checked 35 s after one | |
| the average costco: (hidden) | prestige with 10+ score without paying for an upgrade | +1% clicking, 1 prestige point |
| lazy. (hidden) | prestige with 10+ score without clicking increment | +0.1% clicking, -0.1% passive |

Choices: the full game's achievements tied to 10^63 score, milestones, the sps prestige
upgrade or 50 years of play were left out because the demo has none of those. "making
progress" gives no prestige point, so "time wasters" stays possible: it needs 200 score
before "halfway there!" (500 score), the 492-second gift or the 1947th click, each of which
pays a prestige point, which makes it a small speed challenge (the full game's "lol" achievement tells players when they have missed
it). The demo's labels show income including the boosts, and the "instant 3 minutes"
prestige upgrade uses the boosted income, like the full game.

## Tests

```bash
python3 -m pip install pytest playwright      # playwright only for the browser tests
python3 tools/build.py
python3 -m pytest -q tests                    # needs Node.js 16+ on PATH
node tests/smoke.js                           # quick check, runs anywhere (used by CI)
node tests/i18n_check.js                      # every text has a translation (used by CI)
python3 tools/check_log_rounding.py           # optional, about a minute
```

`FPIS_BROWSER_CHANNEL=webkit python3 -m pytest -q tests/test_browser.py` runs the browser
tests in WebKit, the engine of the macOS desktop app (after `python3 -m playwright install
webkit`). `tools/desktop_selftest.py` checks a built desktop app (see
[Building the apps yourself](#building-the-apps-yourself)).

- `tests/test_parity.py` loads each original `.py` (and the desktop demo with
  achievements) with a fake Tkinter, plays 27 scripted and random games (over 24,000
  actions: clicks, purchases, prestiges, ticks, the delayed
  35 s check, and jumps in score, time and clicks that reach every achievement and the win),
  replays them in the JavaScript engines with `tests/replay.js`, and compares every variable
  after every step plus every pop-up's title and text. It also checks that desktop saves
  load identically in the web version and that web saves load identically in the desktop
  version. A one-off run of 400 longer random games (200 per edition, 1,200,000 steps) also
  matched.
- `tests/test_browser.py` drives the built pages in Chrome with a fake clock: it replays
  the scripted stories through real button clicks and compares with the originals, reloads
  inside a sandboxed cross-origin iframe (how itch.io embeds games) to check saving,
  imports a desktop `save.json`, rejects a save that loads but cannot run without touching
  the stored one, checks that a pop-up blocks the buttons behind it (mouse and keyboard),
  checks that a held key does not auto-click, checks a 320 px wide screen for sideways
  scrolling in each language, checks the achievement label, switches language and opens
  every dialog with no untranslated text, and fails on any console error.
- `tests/smoke.js` plays 20,000 random actions in each engine with Node alone and checks
  that saves reload exactly. It needs neither Python nor a browser.
- `tests/i18n_check.js` collects every achievement pop-up, every label from 20,000 random
  actions per edition, and every page and dialog text, and checks that each has a Chinese
  and a Spanish translation that keeps its numbers unchanged.

## Differences from the desktop originals

Intentional, and kept small:

- **Labels show the values actually used.** In the original full game the click-power
  label applied achievement boosts twice at start-up, and the score-per-second label used
  the score-milestone bonus instead of the upgrade-milestone bonus that income really uses.
  The game rules themselves are unchanged.
- **The save keeps three more counters** (`broke_counter`, `upgrades_paid_for`,
  `run_clicks`). The original did not save them, so reloading could grant "free sample" or
  reset "take a break." progress. The desktop game ignores unknown keys, so saves still
  work in both directions.
- **Languages and achievement label** (see [Languages](#languages)). The desktop games are
  English only.
- **The demo saves progress** (the original demo had no save) and has achievements (see
  [Demo achievements](#demo-achievements)).
- **Pop-ups pause the game**, as they do in the original full game (its next tick waits
  until the message box is closed). Missed seconds while the page is open in a background
  tab are caught up, up to one hour per gap, so sleeping the computer does not grant a
  windfall. While a pop-up is open, the game behind it cannot be clicked or reached with
  the keyboard.
- **Imported saves are tried first.** A save that loads but cannot run (for example a
  hand-edited upgrade level so high that its cost overflows) is rejected instead of
  replacing the current game.
- **Window wiggle on macOS** (the original's `force_mac_refresh` nudges the window by one
  pixel to force a redraw) is not needed in a browser.

Known limit: the power-exceptions table was generated with Python 3.14 on macOS (Apple
silicon). Python on Windows or Linux uses a different C library and may differ from it in
the last digit for a handful of the 12,000 cost values; the web version always matches the
macOS results.

## Why plain JavaScript (approaches compared)

| approach | download | float output matches Python | work needed | verdict |
|---|---|---|---|---|
| **Plain JS port with Python number layer** (chosen) | ~15 KB zip | yes, tested on every step | rewrite rules + UI, parity tests | best fit for itch.io |
| Pyodide (CPython in WebAssembly) | several MB runtime before the game starts | yes, it is CPython | Tkinter does not run in a browser, so the UI must be rewritten anyway | heavy for a clicker |
| pygbag (pygame in WebAssembly) | several MB | yes | game must be rewritten for pygame (no Tkinter) and an async loop | same rewrite, bigger download |
| Brython / Transcrypt (Python syntax compiled to JS) | small | **no**: floats become JS numbers, so `**` uses `Math.pow`, which differs from Python in ~9% of the game's cost values | still no Tkinter | breaks the game's premise |
| Godot web export | tens of MB | no: GDScript has its own float-to-text rules | full rewrite in GDScript plus the same parity work | overkill |

## Files

```
original/      the two Tkinter games, unchanged (reference for the tests)
desktop/       the demo with achievements as a Tkinter game (reference for the web demo)
web/src/       index.html template, style.css, ui.js, i18n.js (translations), engines,
               Python number layer
desktop-app/   the Windows and macOS apps (Tauri): src-tauri/tauri.conf.json (full game),
               tauri.demo.conf.json (demo), src/main.rs (window, downloads, self-test)
tools/         build.py (dist/ + zips + landing page), publish_itch.sh (butler),
               desktop_selftest.py, gen_pow_exceptions.py, check_log_rounding.py
tests/         py_harness.py (runs originals headless), replay.js, pytest suites, smoke.js,
               i18n_check.js
.github/workflows/publish.yml   build, smoke and translation tests, desktop apps,
                                GitHub Pages and Releases
screenshots/   images for this README and the itch.io page
```

## Copyright and credit

Copyright (c) 2026 PZ. The game, its rules and its text were created by **PZ**, the author.
Please acknowledge PZ as the author wherever you share, modify, port or republish the game,
for example on a store page, in a release or in a fork's README. The code is shared under the
terms in [LICENSE](LICENSE).
