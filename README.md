# Sacred Geometry

Ten compass-and-ruler figures for the [Precursor](https://precursor.dev) handheld, drawn in front of you: the compass goes round, the ruler is laid down, and when the last line is there ink spreads from the middle.

Not tested on a real device. Checked with the Xous image in an emulator, clippy, lint and host tests; `capture.py` has not been run.

## Figures

Up and Down change what each is made of.

| Figure | What is drawn | More or fewer |
|--------|---------------|---------------|
| Seed of Life | one circle and six on its edge | 3 to 12 petals |
| Flower of Life | nineteen circles on a lattice | 1 to 6 rings (127 circles) |
| Metatron's Cube | thirteen circles that touch, all 78 lines between their middles | 7, 13 or 19 circles (171 lines) |
| Sri Yantra | nine interlocking triangles, set out by the traditional rule on 48 parts of the diameter, in 8 and 16 petals | petals and the square with four gates, on or off |
| Vesica Piscis | two circles, each through the other's middle, and the line between their crossings | 2 to 7 circles in a row |
| Torus | sixteen equal circles through one point | 5 to 48 |
| Hexagram | two triangles in a circle | stars with 6 to 18 points |
| Pentagram | a pentagon and its star | 1 to 5 stars in each other |
| Golden Spiral | ten Fibonacci squares with a quarter circle in each | 4 to 12 squares |
| Enneagram | the {9/4} star (not the Gurdjieff enneagram) | stars with 5 to 19 points |

## Features

- **Drawing.** It starts slowly, so that you can see how it is done, and gets faster. Space stops it at any moment.
- **Ink.** A dot is dark where an odd number of circles and shapes lie on each other, so circles turn into petals and checks. F shows the bare lines.
- A note under every figure says how it is made.
- Left alone it draws one figure after another; the words go away until a key is pressed. After about ten minutes everything rests to save the battery, and the first key wakes it.
- Every figure is measured first and made as large as the screen allows.
- All trigonometry is `precursor_appkit_core::fixed` (Q16.16); there is no float maths at runtime. Only dots that changed are painted.

## Keys

| Keys | |
|---|---|
| Left/Right | last and next figure |
| Up/Down | more or fewer |
| Enter | finish at once; when finished, draw it again |
| Space | stop, go on |
| F | ink or lines |
| Backspace or F4 | leave |

The `∴` menu key belongs to the OS.

## Storage

Nothing is saved.

## Layout

```
core/src/figures.rs  the ten figures as strokes and shapes
core/src/spiral.rs   Fibonacci squares and their quarter circles
core/src/tools.rs    compass, ruler, pencil
core/src/raster.rs   one-bit picture, filling, what is different between two
core/src/model.rs    drawing step by step, the show, keys
src/main.rs          registration, pump, message routing
src/app.rs           drawing
```

Building: `bin/integrate --xous-root <xous-core> --grade <this repo>` from [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit). Host tests: `cd core && cargo test`. Manifest: `manifest-fragment.json`, key `sacred` (GAM app name `gam::APP_NAME_SACRED`).

## Limitations

- Figures can no longer be enlarged beyond the screen.
- When many short lines follow each other the tools are left out, because nobody could follow them.

## Author

Made by Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Apache-2.0, see [LICENSE](LICENSE).
