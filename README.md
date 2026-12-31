# Launcher work for NVForever

## To post

1. **Hover effects:** [open the filled-in form](https://github.com/Forever-Engine/NVForever/issues/new?template=5-feature.yml&title=%5BFeature%5D+Launcher:+buttons,+tabs+and+switches+move+under+the+mouse&what=Buttons,+tabs+and+switches+in+the+launcher+would+answer+the+mouse+in+a+moment+instead+of+flipping+from+one+look+to+the+next.+They+light+up+and+grow+by+a+point,+sink+in+while+they%27re+pressed,+and+a+tab+fades+open.+It+works+in+every+theme,+in+every+style+and+without+one.%0A%0A!%5BWithout+a+style:+Classic,+Mojave+amber+and+Phosphor+green%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/abab7a7e4ceb54018cc47b14441cd624b2b9f6c7/hover-plain-themes.gif)%0A%0A!%5BIn+a+style:+Atomic+Radio%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/abab7a7e4ceb54018cc47b14441cd624b2b9f6c7/hover-atomic-radio.gif)%0A%0AThese+are+previews,+not+screenshots:+the+new+button+code,+drawing+on+a+stand-in+for+egui.%0A%0A**What+moves:**+every+button,+the+side+bar,+the+Settings+tabs,+Play+and+the+big+buttons+beside+it,+switches,+the+fold+triangles+in+the+mod+list,+a+store+card%27s+edge+and+the+newest+save%27s+picture.+Tick+boxes,+round+choices,+dropdowns,+sliders+and+links+are+egui%27s+own+and+stay+as+they+are.%0A%0A**What+stays:**%0A%0A-+At+rest+everything+is+drawn+as+before.%0A-+Words+don%27t+move,+and+no+button+takes+more+room.%0A-+A+label+on+a+picture+keeps+4.5:1+on+the+way+too.%0A-+A+launcher+nobody+touches+draws+no+more+often+than+today.+A+fade+lasts+0.26+s+at+most,+and+new+frames+are+asked+for+only+until+it%27s+done.%0A%0A**How+it+goes+with+%239517:**+that+one+is+about+art+that+moves+by+itself.+This+one+adds+no+pictures+and+leaves+%2310888%27s+code+alone.+The+%60Animations%60+switch+planned+there+can+turn+this+off+as+well,+by+setting+egui%27s+%60animation_time%60+to+0.%0A%0AFor+the+launcher%27s+owner+to+agree:+0.10+s+to+light+up+and+0.26+s+to+go+dark,+0.05+s+to+sink+in+and+0.16+s+to+come+up,+0.16+s+to+fade+open+and+0.26+s+to+fade+back,+and+one+point+of+growth.%0A%0AI%27m+Certified+Unlucky,+the+artist+of+the+built-in+styles.+I%27m+taking+this+one+myself,+working+with+an+AI+assistant+(Claude),+which+wrote+the+code.+AGENTS.md+keeps+AI+sessions+off+issues+labelled+%60human+contributor%60,+so+this+one+shouldn%27t+get+that+label.+A+draft+pull+request+will+follow.%0A%0ADone+looks+like:+it+works+in+every+theme+and+style,+the+launcher%27s+tests+pass,+and+real+screenshots+are+on+the+pull+request.&why=Today+a+button+changes+its+look+in+a+single+frame,+and+tabs+and+gold+buttons+barely+react+to+the+mouse.), pick **Other** under "Kind" and submit.
2. **Roman Crimson, reply to the review:** copy this into a comment on [pull request #10978](https://github.com/Forever-Engine/NVForever/pull/10978).

```markdown
Thanks for looking so closely. Here's what was missing.

**The specks** in the laurel are gone (39c82d144a).

**Tests**, [run on my fork](https://github.com/Donovanmlynn/NVForever-themes/actions/runs/52864973110). Its commit only adds the workflow and its script to this branch.

- `cargo test --release --locked -p nvf-launcher`: 796 passed, 0 failed, 5 ignored
- `cargo clippy --release --locked -p nvf-launcher --all-targets -- -D warnings`: no warnings

**Screenshots** of the real launcher, from the same run on Linux. The light theme is a custom one in parchment and crimson.

| | Mojave amber | Light theme |
|---|---|---|
| Home | ![Roman Crimson: Home in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/roman-mojave-home.png) | ![Roman Crimson: Home in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/roman-light-home.png) |
| Settings | ![Roman Crimson: Settings in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/roman-mojave-settings.png) | ![Roman Crimson: Settings in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/roman-light-settings.png) |
| Smallest window | ![Roman Crimson: The smallest window in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/roman-mojave-small.png) | ![Roman Crimson: The smallest window in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/roman-light-small.png) |

I'm Certified Unlucky on Discord, and I've confirmed there that this account is mine.
```

3. **Frontier Tan, reply to the review:** copy this into a comment on [pull request #10979](https://github.com/Forever-Engine/NVForever/pull/10979).

```markdown
Thanks for the review. Here's what was missing.

**Tests**, [run on my fork](https://github.com/Donovanmlynn/NVForever-themes/actions/runs/52864972750). Its commit only adds the workflow and its script to this branch.

- `cargo test --release --locked -p nvf-launcher`: 796 passed, 0 failed, 5 ignored
- `cargo clippy --release --locked -p nvf-launcher --all-targets -- -D warnings`: no warnings

**Screenshots** of the real launcher, from the same run on Linux. The light theme is a custom one in the colours of the mockup's page.

| | Mojave amber | Light theme |
|---|---|---|
| Home | ![Frontier Tan: Home in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-mojave-home.png) | ![Frontier Tan: Home in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-light-home.png) |
| Settings | ![Frontier Tan: Settings in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-mojave-settings.png) | ![Frontier Tan: Settings in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-light-settings.png) |
| Smallest window | ![Frontier Tan: The smallest window in Mojave amber](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-mojave-small.png) | ![Frontier Tan: The smallest window in a light theme](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/7205fe9a935e29a42072e9eea562d3432fa731d2/real/frontier-light-small.png) |

I'm Certified Unlucky on Discord, and I've confirmed there that this account is mine.
```

## Once Discord has settled who builds the new window

[Open the filled-in form](https://github.com/Forever-Engine/NVForever/issues/new?template=5-feature.yml&title=%5BFeature%5D+Launcher:+its+own+window+frame,+and+Open+folder+in+the+side+bar&what=The+launcher%27s+window+would+lose+the+system%27s+title+bar+and+border+and+draw+its+frame+itself.+Minimise,+Maximise+and+Close+would+stand+at+the+right+end+of+the+top+bar,+where+%22Open+folder%22+is+now.+%22Open+folder%22+would+become+the+last+entry+of+the+side+bar.+The+idea+came+up+on+Discord.%0A%0A!%5BThe+five+styles+and+Mojave+amber+without+one%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/583147c94af931c3b5b13024b0b3b1d44a24c4df/real/window-styles.png)%0A%0A!%5BThe+base+themes+and+a+light+one%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/583147c94af931c3b5b13024b0b3b1d44a24c4df/real/window-themes.png)%0A%0AThese+are+screenshots+of+the+real+launcher+on+Linux.+Two+of+the+five+styles+are+my+open+pull+requests,+%2310978+and+%2310979.%0A%0A**How+it+works**%0A%0A-+The+three+buttons+wear+the+look+of+the+theme+or+the+style+in+use.+Together+they%27re+as+wide+as+%22Open+folder%22,+so+no+style%27s+top+bar+changes.%0A-+The+top+bar+moves+the+window,+and+a+double+click+on+it+fills+the+screen.+The+window%27s+edges+resize+it.%0A-+All+of+that+still+works+while+a+dialog+is+open.%0A-+Without+a+style,+a+line+in+the+theme%27s+colour+goes+round+the+window.%0A-+Every+built-in+style+gets+an+icon+for+%22Open+folder%22.+All+eleven+entries+of+the+side+bar+still+fit+in+the+smallest+window.%0A%0A**What+it+costs**%0A%0A-+On+Windows+11,+the+layouts+that+show+up+over+Maximise.%0A-+The+menu+on+a+right+click+on+the+title+bar.+winit+can+bring+it+back+on+Windows+(%60show_window_menu%60)+if+anyone+misses+it.%0A%0AmacOS+keeps+the+system%27s+frame,+because+winit+can%27t+resize+a+window+without+one+there.%0A%0A**For+the+launcher%27s+owner+to+agree:**+%22Open+folder%22+goes+under+Introduction,+and+there%27s+no+switch+back+to+the+system%27s+frame.+I+can+add+one+if+you+want+it.%0A%0AI%27m+Certified+Unlucky,+the+artist+of+the+built-in+styles.+I%27m+taking+this+one+myself,+working+with+an+AI+assistant+(Claude),+which+wrote+the+code.+AGENTS.md+keeps+AI+sessions+off+issues+labelled+%60human+contributor%60,+so+this+one+shouldn%27t+get+that+label.+A+draft+pull+request+will+follow.%0A%0ADone+looks+like:+on+Windows+and+Linux+the+window+moves,+resizes,+fills+the+screen+and+closes+as+before,+it+looks+right+in+every+theme+and+style,+and+the+launcher%27s+tests+pass.&why=The+system%27s+title+bar+and+border+sit+around+every+theme+and+style+and+match+none+of+them.+Without+them+the+art+goes+to+the+window%27s+edge.), pick **Other** under "Kind" and submit.

## Already posted

- **Roman Crimson**: [issue #10971](https://github.com/Forever-Engine/NVForever/issues/10971), [pull request #10978](https://github.com/Forever-Engine/NVForever/pull/10978)
- **Frontier Tan**: [issue #10977](https://github.com/Forever-Engine/NVForever/issues/10977), [pull request #10979](https://github.com/Forever-Engine/NVForever/pull/10979)
- **The fire and the windpump**: comment on [issue #9517](https://github.com/Forever-Engine/NVForever/issues/9517)

## The real launcher

Screenshots and films from the test runs on this fork (Linux).

| | Mojave amber | A light theme |
|---|---|---|
| Roman Crimson | ![Settings in Roman Crimson](real/roman-mojave-settings.png) | ![Settings in Roman Crimson over a light theme](real/roman-light-settings.png) |
| Frontier Tan | ![Settings in Frontier Tan](real/frontier-mojave-settings.png) | ![Settings in Frontier Tan over a light theme](real/frontier-light-settings.png) |

![The window without the system's border, in every style](real/window-styles.png)

![The window without the system's border, in the base themes](real/window-themes.png)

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
