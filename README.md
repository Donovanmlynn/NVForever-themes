# Launcher work for NVForever

## To do

### 1. Frontier Tan

Open [pull request #10979](https://github.com/Forever-Engine/NVForever/pull/10979), tap **···** on your first post and pick **Edit**. Replace the whole text with this one and save:

```markdown
Fixes #10977

## What changed

A new built-in launcher style, Frontier Tan (id `frontier`): tan map paper, riveted olive plates, brass and a windpump among Joshua trees. It's made after my own mockup (Nano Banana 3) and stays off until a player picks it.

| | Mojave amber | A light theme |
|---|---|---|
| Home | ![Frontier Tan: Home in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/frontier-mojave-home.png) | ![Frontier Tan: Home in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/frontier-light-home.png) |
| Settings | ![Frontier Tan: Settings in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/frontier-mojave-settings.png) | ![Frontier Tan: Settings in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/frontier-light-settings.png) |

These are screenshots of the real launcher on Linux. The light theme is a custom one in the colours of the mockup's page.

- `crates/nvf-launcher/skins/frontier/`: 38 WebP pictures (330 KB), `skin.json` and `CREDITS`.
- Registered in `STYLES`, named in the allow-list of `game-data-guard.yml`, in `LEGAL.md` and in the docs.
- Tests: `frontier_is_there` is new, `every_built_in_style_blends_as_picked` knows the paper colour, and the dropdown tests count four styles.

`[design]` decisions (#6949, Phase 4), for the launcher's owner to agree:

1. The paper colour is `#F4E8D0`.
2. Its bars are pale paper in every theme, with dark words of the style's own (`ink`).
3. The page buttons are olive, not cream as in the mockup, so that a dark theme's words read on them.
4. The top bar is 72 points tall, as in Roman Crimson (#10971). The other styles use 64.
5. The mockup's statues, bear, seal and lettering are left out of every picture (`CREDITS`).

I worked with an AI assistant (Claude). It cut or redrew the pictures from my mockup, drew new ones where the mockup couldn't be used and wrote the code changes.

Roman Crimson (#10971) changes the same lists. I'll merge main into whichever of the two lands second.

## How it was checked

On my fork, in [this run](https://github.com/Donovanmlynn/NVForever-themes/actions/runs/52864972750). Its commit only adds the workflow and its script to this branch.

- `cargo test --release --locked -p nvf-launcher`: 796 passed, 0 failed, 5 ignored
- `cargo clippy --release --locked -p nvf-launcher --all-targets -- -D warnings`: no warnings
- `cargo check --workspace --all-targets --release --locked`: OK
- The screenshots above, and the smallest window in both themes

Run locally:

- `python -m unittest discover -s tools/release/tests`: 221 tests, OK
- `python tools/release/check_workflows.py`: 0 problems
- The steps of `game-data-guard.yml`: OK, and it still refuses a picture that isn't listed
- A Python port of the launcher's style tests (sizes, seams, words readable in every theme): OK for this style and the three shipped ones

Not run: the engine's tests, since nothing in `engine/` changed, and `settings-launcher-menu`, the one scenario `python tools/smoke plan` lists. Maintainer, please run that one.

## Clean-room checklist
See [CONTRIBUTING.md](https://github.com/LootJunkieAzza/NVForever/blob/main/CONTRIBUTING.md#clean-room-rules).
- [x] No game data, goldens or game-derived dumps are included, and no game content is copied: records are cited by FormID/EditorID, not quoted (no script source, dialogue, message, book or quest text, no record field values; tests use made-up ones).
- [x] Format and behaviour facts are written in `docs/spec-notes/` and tagged `[documented]` (with a source), `[observed]` or `[hypothesis]`.
- [x] Nothing was taken from leaked, decompiled or disassembled Bethesda/Gamebryo code (no Ghidra, IDA or similar on the game or the G.E.C.K.), and nv-rs was not opened.
- [x] Every new constant or behaviour is backed by a cited source or an observation in the original game, or is tagged `[hypothesis]` or `[design]` and listed in "What changed". Text the game shows that is not in its data files is tagged `[observed]` from the running game or is my own wording; none was read out of the game's executable. `[observed: FalloutNV.esm …]` facts say how they were read. Nothing here adds game content (perks, items, minigames, quests) to the engine; that goes in a code mod.
- [x] No parity-lab goldens, scenarios, tolerances or comparators were changed to make a test pass.
- [x] This is my own work (or I have the right to submit it), I license it under GPL-3.0-or-later, and my commits are signed off (`git commit -s`, the [Developer Certificate of Origin](https://developercertificate.org/)).
```

Then post this as a comment there:

```markdown
The test results and screenshots are in the description now. I'm Certified Unlucky on Discord, and I've confirmed there that this account is mine.
```

### 2. Roman Crimson

The same on [pull request #10978](https://github.com/Forever-Engine/NVForever/pull/10978) with this text, and no comment:

```markdown
Fixes #10971

## What changed

A new built-in launcher style, Roman Crimson (id `roman`): crimson marble, fluted columns, aged bronze and a worn mosaic behind the page. It's made after my own mockup (Nano Banana 3) and stays off until a player picks it.

| | Mojave amber | A light theme |
|---|---|---|
| Home | ![Roman Crimson: Home in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/roman-mojave-home.png) | ![Roman Crimson: Home in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/roman-light-home.png) |
| Settings | ![Roman Crimson: Settings in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/roman-mojave-settings.png) | ![Roman Crimson: Settings in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/2dca39b25fdf6337a5c6e5518e678107c03d2b09/real/roman-light-settings.png) |

These are screenshots of the real launcher on Linux. The light theme is a custom one in parchment and crimson.

- `crates/nvf-launcher/skins/roman/`: 36 WebP pictures (349 KB), `skin.json` and `CREDITS`.
- Registered in `STYLES`, named in the allow-list of `game-data-guard.yml`, in `LEGAL.md` and in the docs.
- Tests: `roman_is_there` is new, `every_built_in_style_blends_as_picked` knows the paper colour, and the dropdown tests count four styles.

`[design]` decisions (#6949, Phase 4), for the launcher's owner to agree:

1. The paper colour is `#E2CFAE`.
2. The top bar is 72 points tall to fit the columns. The other styles use 64.
3. The Greek key beside section headings keeps its length and runs out into plain lines.
4. The mockup's bull emblem and motto are left out of every picture (`CREDITS`).

I worked with an AI assistant (Claude). It cut the pictures from my mockup, drew the ones the mockup didn't have and wrote the code changes.

## How it was checked

On my fork, in [this run](https://github.com/Donovanmlynn/NVForever-themes/actions/runs/52873774383). Its commit only adds the workflow and its script to this branch.

- `cargo test --release --locked -p nvf-launcher`: 796 passed, 0 failed, 5 ignored
- `cargo clippy --release --locked -p nvf-launcher --all-targets -- -D warnings`: no warnings
- `cargo check --workspace --all-targets --release --locked`: OK
- The screenshots above, and the smallest window in both themes

Run locally:

- `python -m unittest discover -s tools/release/tests`: 221 tests, OK
- `python tools/release/check_workflows.py`: 0 problems
- The steps of `game-data-guard.yml`: OK, and it still refuses a picture that isn't listed
- A Python port of the launcher's style tests (sizes, seams, words readable in every theme): OK for this style and the three shipped ones

Not run: the engine's tests, since nothing in `engine/` changed, and `settings-launcher-menu`, the one scenario `python tools/smoke plan` lists. Maintainer, please run that one.

## Clean-room checklist
See [CONTRIBUTING.md](https://github.com/LootJunkieAzza/NVForever/blob/main/CONTRIBUTING.md#clean-room-rules).
- [x] No game data, goldens or game-derived dumps are included, and no game content is copied: records are cited by FormID/EditorID, not quoted (no script source, dialogue, message, book or quest text, no record field values; tests use made-up ones).
- [x] Format and behaviour facts are written in `docs/spec-notes/` and tagged `[documented]` (with a source), `[observed]` or `[hypothesis]`.
- [x] Nothing was taken from leaked, decompiled or disassembled Bethesda/Gamebryo code (no Ghidra, IDA or similar on the game or the G.E.C.K.), and nv-rs was not opened.
- [x] Every new constant or behaviour is backed by a cited source or an observation in the original game, or is tagged `[hypothesis]` or `[design]` and listed in "What changed". Text the game shows that is not in its data files is tagged `[observed]` from the running game or is my own wording; none was read out of the game's executable. `[observed: FalloutNV.esm …]` facts say how they were read. Nothing here adds game content (perks, items, minigames, quests) to the engine; that goes in a code mod.
- [x] No parity-lab goldens, scenarios, tolerances or comparators were changed to make a test pass.
- [x] This is my own work (or I have the right to submit it), I license it under GPL-3.0-or-later, and my commits are signed off (`git commit -s`, the [Developer Certificate of Origin](https://developercertificate.org/)).
```

### 3. Hover effects

[Open the filled-in pull request](https://github.com/Forever-Engine/NVForever/compare/main...Donovanmlynn:NVForever-themes:cu/11005-hover-motion?quick_pull=1&title=Launcher:+buttons,+tabs+and+switches+move+under+the+mouse&body=Fixes+%2311005%0A%0A%23%23+What+changed%0A%0AWhat+you+can+click+in+the+launcher+answers+the+mouse+in+a+moment+instead+of+flipping+from+one+look+to+the+next,+in+every+theme,+in+every+style+and+without+one.+It+lights+up+and+its+frame+grows+by+a+point,+sinks+in+while+it%27s+pressed,+and+a+tab+fades+open.%0A%0A!%5BMojave+amber+without+a+style%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/hover-real-plain-mojave.gif)%0A%0A!%5BAtomic+Radio%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/hover-real-atomic.gif)%0A%0ABoth+are+the+real+launcher,+filmed+on+a+GitHub+runner+without+a+graphics+card,+so+they+skip+more+pictures+than+a+PC+would.%0A%0A-+%60src/motion.rs%60+is+new.+It+says+how+far+something+is+on+its+way.+egui+keeps+the+numbers+and+asks+for+new+frames+only+while+one+of+them+moves.%0A-+%60theme::button%60+draws+the+frame+of+a+button+without+a+picture+between+the+looks+egui+has+for+it.+%60button_look::moving%60+does+the+same+with+the+pictures+of+a+style,+and+the+plate+behind+a+label+keeps+4.5:1+on+the+way+too.%0A-+The+side+bar,+Play+and+the+big+buttons,+switches,+the+mod+list%27s+triangles,+a+store+card%27s+edge+and+the+newest+save%27s+picture+use+the+same.%0A-+At+rest+everything+is+drawn+as+before.+Tests+compare+it+with+egui%27s+own+button.%0A%0A%60%5Bdesign%5D%60+decisions,+for+the+launcher%27s+owner+to+agree:%0A%0A1.+0.10+s+to+light+up+and+0.26+s+to+go+dark,+0.05+s+to+sink+in+and+0.16+s+to+come+up,+0.16+s+to+fade+open+and+0.26+s+to+fade+back.%0A2.+One+point+of+growth+at+each+side.%0A3.+Tick+boxes,+round+choices,+dropdowns,+sliders+and+links+are+egui%27s+own+and+stay+as+they+are.%0A%0AI+worked+with+an+AI+assistant+(Claude),+which+wrote+the+code.%0A%0A%2310888+touches+the+same+files.+It+clashes+with+%60main%60+in+three+of+them+already,+and+this+adds+no+further+one.%0A%0A%23%23+How+it+was+checked%0A%0AOn+my+fork,+in+%5Bthis+run%5D(https://github.com/Donovanmlynn/NVForever-themes/actions/runs/52873900773).+Its+commit+only+adds+the+workflow+and+its+script+to+this+branch.%0A%0A-+%60cargo+test+--release+--locked+-p+nvf-launcher%60:+817+passed,+0+failed,+5+ignored%0A-+%60cargo+clippy+--release+--locked+-p+nvf-launcher+--all-targets+--+-D+warnings%60:+no+warnings%0A-+%60cargo+check+--workspace+--all-targets+--release+--locked%60:+OK%0A%0ARun+locally:%0A%0A-+%60python+-m+unittest+discover+-s+tools/release/tests%60+(221+tests)+and+%60-s+tools/smoke/tests%60+(389):+OK%0A-+%60python+tools/release/check_workflows.py%60:+0+problems%0A%0ANot+run:+the+engine%27s+tests,+since+nothing+in+%60engine/%60+changed,+and+the+three+scenarios+%60python+tools/smoke+plan%60+lists+(%60settings-launcher-menu%60,+%60codemod-hello-script%60,+%60android-start-options%60).+Maintainer,+please+run+those.%0A%0A%23%23+Clean-room+checklist%0ASee+%5BCONTRIBUTING.md%5D(https://github.com/LootJunkieAzza/NVForever/blob/main/CONTRIBUTING.md%23clean-room-rules).%0A-+%5B+%5D+No+game+data,+goldens+or+game-derived+dumps+are+included,+and+no+game+content+is+copied:+records+are+cited+by+FormID/EditorID,+not+quoted+(no+script+source,+dialogue,+message,+book+or+quest+text,+no+record+field+values%3B+tests+use+made-up+ones).%0A-+%5B+%5D+Format+and+behaviour+facts+are+written+in+%60docs/spec-notes/%60+and+tagged+%60%5Bdocumented%5D%60+(with+a+source),+%60%5Bobserved%5D%60+or+%60%5Bhypothesis%5D%60.%0A-+%5B+%5D+Nothing+was+taken+from+leaked,+decompiled+or+disassembled+Bethesda/Gamebryo+code+(no+Ghidra,+IDA+or+similar+on+the+game+or+the+G.E.C.K.),+and+nv-rs+was+not+opened.%0A-+%5B+%5D+Every+new+constant+or+behaviour+is+backed+by+a+cited+source+or+an+observation+in+the+original+game,+or+is+tagged+%60%5Bhypothesis%5D%60+or+%60%5Bdesign%5D%60+and+listed+in+%22What+changed%22.+Text+the+game+shows+that+is+not+in+its+data+files+is+tagged+%60%5Bobserved%5D%60+from+the+running+game+or+is+my+own+wording%3B+none+was+read+out+of+the+game%27s+executable.+%60%5Bobserved:+FalloutNV.esm+%E2%80%A6%5D%60+facts+say+how+they+were+read.+Nothing+here+adds+game+content+(perks,+items,+minigames,+quests)+to+the+engine%3B+that+goes+in+a+code+mod.%0A-+%5B+%5D+No+parity-lab+goldens,+scenarios,+tolerances+or+comparators+were+changed+to+make+a+test+pass.%0A-+%5B+%5D+This+is+my+own+work+(or+I+have+the+right+to+submit+it),+I+license+it+under+GPL-3.0-or-later,+and+my+commits+are+signed+off+(%60git+commit+-s%60,+the+%5BDeveloper+Certificate+of+Origin%5D(https://developercertificate.org/)).), press **Create pull request**, then tick the six boxes once you've read them.

## Once Discord has settled who builds the new window

Not ready yet: the theme picker is moving to the top right. The form comes back here with new screenshots.

## Already posted

- **Roman Crimson**: [issue #10971](https://github.com/Forever-Engine/NVForever/issues/10971), [pull request #10978](https://github.com/Forever-Engine/NVForever/pull/10978)
- **Frontier Tan**: [issue #10977](https://github.com/Forever-Engine/NVForever/issues/10977), [pull request #10979](https://github.com/Forever-Engine/NVForever/pull/10979)
- **Hover effects**: [issue #11005](https://github.com/Forever-Engine/NVForever/issues/11005)
- **The fire and the windpump**: comment on [issue #9517](https://github.com/Forever-Engine/NVForever/issues/9517)

## The real launcher

Screenshots and films from the test runs on this fork (Linux).

| | Mojave amber | A light theme |
|---|---|---|
| Roman Crimson | ![Settings in Roman Crimson](real/roman-mojave-settings.png) | ![Settings in Roman Crimson over a light theme](real/roman-light-settings.png) |
| Frontier Tan | ![Settings in Frontier Tan](real/frontier-mojave-settings.png) | ![Settings in Frontier Tan over a light theme](real/frontier-light-settings.png) |

![Hover effects without a style](real/hover-real-plain-mojave.gif)

![Hover effects in Atomic Radio](real/hover-real-atomic.gif)

## Previews

Not screenshots. The issues and pull requests load these pictures from here. Nothing on this branch is part of a pull request.

![Hover effects without a style](hover-plain-themes.gif)

![Hover effects in Atomic Radio](hover-atomic-radio.gif)

![Hover effects in Roman Crimson](hover-roman-crimson.gif)

![Hover effects in Frontier Tan](hover-frontier-tan.gif)

![Roman Crimson's fire](fire-roman-crimson.gif)

![Frontier Tan's windpump](windpump-frontier-tan.gif)

![Roman Crimson](roman-crimson-preview.png)

![Frontier Tan](frontier-tan-preview.png)
