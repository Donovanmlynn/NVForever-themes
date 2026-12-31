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
| Home | ![Frontier Tan: Home in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-mojave-home.png) | ![Frontier Tan: Home in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-light-home.png) |
| Settings | ![Frontier Tan: Settings in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-mojave-settings.png) | ![Frontier Tan: Settings in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-light-settings.png) |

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

By hand:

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

### 2. Roman Crimson and the hover effects

Not ready yet: their tests are still running. This page gets both texts as soon as they've passed.

## Once Discord has settled who builds the new window

[Open the filled-in form](https://github.com/Forever-Engine/NVForever/issues/new?template=5-feature.yml&title=%5BFeature%5D+Launcher:+its+own+window+frame,+and+Open+folder+in+the+side+bar&what=The+launcher%27s+window+would+lose+the+system%27s+title+bar+and+border+and+draw+its+frame+itself.+Minimise,+Maximise+and+Close+would+stand+at+the+right+end+of+the+top+bar,+where+%22Open+folder%22+is+now.+%22Open+folder%22+would+become+the+last+entry+of+the+side+bar.+The+idea+came+up+on+Discord.%0A%0A!%5BThe+five+styles+and+Mojave+amber+without+one%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/583147c94af931c3b5b13024b0b3b1d44a24c4df/real/window-styles.png)%0A%0A!%5BThe+base+themes+and+a+light+one%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/583147c94af931c3b5b13024b0b3b1d44a24c4df/real/window-themes.png)%0A%0AThese+are+screenshots+of+the+real+launcher+on+Linux.+Two+of+the+five+styles+are+my+open+pull+requests,+%2310978+and+%2310979.%0A%0A**How+it+works**%0A%0A-+The+three+buttons+wear+the+look+of+the+theme+or+the+style+in+use.+Together+they%27re+as+wide+as+%22Open+folder%22,+so+no+style%27s+top+bar+changes.%0A-+The+top+bar+moves+the+window,+and+a+double+click+on+it+fills+the+screen.+The+window%27s+edges+resize+it.%0A-+All+of+that+still+works+while+a+dialog+is+open.%0A-+Without+a+style,+a+line+in+the+theme%27s+colour+goes+round+the+window.%0A-+Every+built-in+style+gets+an+icon+for+%22Open+folder%22.+All+eleven+entries+of+the+side+bar+still+fit+in+the+smallest+window.%0A%0A**What+it+costs**%0A%0A-+On+Windows+11,+the+layouts+that+show+up+over+Maximise.%0A-+The+menu+on+a+right+click+on+the+title+bar.+winit+can+bring+it+back+on+Windows+(%60show_window_menu%60)+if+anyone+misses+it.%0A%0AmacOS+keeps+the+system%27s+frame,+because+winit+can%27t+resize+a+window+without+one+there.%0A%0A**For+the+launcher%27s+owner+to+agree:**+%22Open+folder%22+goes+under+Introduction,+and+there%27s+no+switch+back+to+the+system%27s+frame.+I+can+add+one+if+you+want+it.%0A%0AI%27m+Certified+Unlucky,+the+artist+of+the+built-in+styles.+I%27m+taking+this+one+myself,+working+with+an+AI+assistant+(Claude),+which+wrote+the+code.+AGENTS.md+keeps+AI+sessions+off+issues+labelled+%60human+contributor%60,+so+this+one+shouldn%27t+get+that+label.+A+draft+pull+request+will+follow.%0A%0ADone+looks+like:+on+Windows+and+Linux+the+window+moves,+resizes,+fills+the+screen+and+closes+as+before,+it+looks+right+in+every+theme+and+style,+and+the+launcher%27s+tests+pass.&why=The+system%27s+title+bar+and+border+sit+around+every+theme+and+style+and+match+none+of+them.+Without+them+the+art+goes+to+the+window%27s+edge.), pick **Other** under "Kind" and submit.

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

![The window without the system's border, in every style](real/window-styles.png)

![The window without the system's border, in the base themes](real/window-themes.png)

![A mouse moving, filling and resizing the new window](real/window-real-mouse.gif)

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
