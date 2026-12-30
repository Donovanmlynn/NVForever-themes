# Launcher styles and hover effects for NVForever

## To post

1. **Hover effects:** [open the filled-in form](https://github.com/Forever-Engine/NVForever/issues/new?template=5-feature.yml&title=%5BFeature%5D+Launcher:+buttons,+tabs+and+switches+move+under+the+mouse&what=Buttons,+tabs+and+switches+in+the+launcher+would+answer+the+mouse+in+a+moment+instead+of+flipping+from+one+look+to+the+next.+They+light+up+and+grow+by+a+point,+sink+in+while+they%27re+pressed,+and+a+tab+fades+open.+It+works+in+every+theme,+in+every+style+and+without+one.%0A%0A!%5BWithout+a+style:+Classic,+Mojave+amber+and+Phosphor+green%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/abab7a7e4ceb54018cc47b14441cd624b2b9f6c7/hover-plain-themes.gif)%0A%0A!%5BIn+a+style:+Atomic+Radio%5D(https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/abab7a7e4ceb54018cc47b14441cd624b2b9f6c7/hover-atomic-radio.gif)%0A%0AThese+are+previews,+not+screenshots:+the+new+button+code,+drawing+on+a+stand-in+for+egui.%0A%0A**What+moves:**+every+button,+the+side+bar,+the+Settings+tabs,+Play+and+the+big+buttons+beside+it,+switches,+the+fold+triangles+in+the+mod+list,+a+store+card%27s+edge+and+the+newest+save%27s+picture.+Tick+boxes,+round+choices,+dropdowns,+sliders+and+links+are+egui%27s+own+and+stay+as+they+are.%0A%0A**What+stays:**%0A%0A-+At+rest+everything+is+drawn+as+before.%0A-+Words+don%27t+move,+and+no+button+takes+more+room.%0A-+A+label+on+a+picture+keeps+4.5:1+on+the+way+too.%0A-+A+launcher+nobody+touches+draws+no+more+often+than+today.+A+fade+lasts+0.26+s+at+most,+and+new+frames+are+asked+for+only+until+it%27s+done.%0A%0A**How+it+goes+with+%239517:**+that+one+is+about+art+that+moves+by+itself.+This+one+adds+no+pictures+and+leaves+%2310888%27s+code+alone.+The+%60Animations%60+switch+planned+there+can+turn+this+off+as+well,+by+setting+egui%27s+%60animation_time%60+to+0.%0A%0AFor+the+launcher%27s+owner+to+agree:+0.10+s+to+light+up+and+0.26+s+to+go+dark,+0.05+s+to+sink+in+and+0.16+s+to+come+up,+0.16+s+to+fade+open+and+0.26+s+to+fade+back,+and+one+point+of+growth.%0A%0AI%27m+Certified+Unlucky,+the+artist+of+the+built-in+styles.+I%27m+taking+this+one+myself,+working+with+an+AI+assistant+(Claude),+which+wrote+the+code.+AGENTS.md+keeps+AI+sessions+off+issues+labelled+%60human+contributor%60,+so+this+one+shouldn%27t+get+that+label.+A+draft+pull+request+will+follow.%0A%0ADone+looks+like:+it+works+in+every+theme+and+style,+the+launcher%27s+tests+pass,+and+real+screenshots+are+on+the+pull+request.&why=Today+a+button+changes+its+look+in+a+single+frame,+and+tabs+and+gold+buttons+barely+react+to+the+mouse.), pick **Other** under "Kind" and submit.
2. **The fire and the windpump:** copy the text below and post it as a comment on [issue #9517](https://github.com/Forever-Engine/NVForever/issues/9517).

```markdown
I'm Certified Unlucky, the artist of the built-in styles. I'd like to make moving art for my two new ones, on top of #10888 once it's merged. It goes past what was agreed for 6a (small glows and lamps at up to 2 Hz), so I'm asking before writing any code:

- **Roman Crimson** (#10971): a fire in a bronze brazier at the foot of the side bar.
- **Frontier Tan** (#10977): the windpump's wheel turns.

![Roman Crimson's fire](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/abab7a7e4ceb54018cc47b14441cd624b2b9f6c7/fire-roman-crimson.gif)

![Frontier Tan's windpump](https://raw.githubusercontent.com/Donovanmlynn/NVForever-themes/abab7a7e4ceb54018cc47b14441cd624b2b9f6c7/windpump-frontier-tan.gif)

These are previews, not screenshots. Both would come after the styles' own pull requests, #10978 and #10979.

They need one thing #10888 doesn't have, a third kind of `anim`: one sheet of pictures, played over one spot of a part at up to 20 a second. The first picture stands still whenever animations are off or stopped, so the rules for stopping stay as they are.

| | Pictures | File | Texture |
|---|---|---|---|
| Fire | 40, a loop of 2 s | 119 KB | 2.5 MB |
| Wheel | 10, a loop of 0.5 s | 18 KB | 0.1 MB |

While the launcher has the focus it would draw 20 times a second, as often as #10888's pulse does. The fire's light on the wall doesn't change. I'd measure the idle cost the way 6a asks before it's on by default.

Two questions:

1. For the maintainer: are a whipping fire and a turning wheel at 20 pictures a second all right in built-in styles?
2. @MrWomp, would you like to add the sheet to #10888 yourself, or should I do it in a pull request after yours?

Two things from reading #10888, in case they help. I haven't run it:

- `centre()` and `readout()` draw `top_bar_centre` through `columns()`, which doesn't look at `anim`. An animated centre, such as Atomic Radio's tubes, would stay still.
- A style that has only `frames` repaints every 500 ms, so of 4 frames at 1 Hz only two show while nothing else redraws the window.

I work with an AI assistant (Claude), which drew these two and read the code.
```

## Already posted

- **Roman Crimson**: [issue #10971](https://github.com/Forever-Engine/NVForever/issues/10971), [pull request #10978](https://github.com/Forever-Engine/NVForever/pull/10978)
- **Frontier Tan**: [issue #10977](https://github.com/Forever-Engine/NVForever/issues/10977), [pull request #10979](https://github.com/Forever-Engine/NVForever/pull/10979)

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
