# Themes, scenes and the pet

How the looks of the bar are made, where they live, how to add one, and where every picture comes from.

## What a theme is

A theme is one line of data, a `ThemeSpec` in [`crates/core/src/themes.rs`](../crates/core/src/themes.rs): a name, a description and a group, what
the dock is made of (`fill`), how round it is (`radius`), how icons are drawn (`icons`), how much moves (`motion`), what the pointer does
(`pointer`), how far the user may still tune the colours (`tuning`), the name of what is painted on the bar (`art`), and whether the islands keep
a card of their own on it (`cards`). Its colours are made by
`ThemeId::palette`. The user chooses one under *Settings → Appearance*; it is kept in `[look] preset` and an unknown or wrongly typed value falls
back to the original look without losing the rest of the settings.

There are 45: the original look and 44 more, in the groups *Simple backgrounds* (Glass, Clear glass, Frost, Ink, Halo), *Materials* (Slate, Wood
tray, Encaustic tile, Lacquer, Graphite, Filament, Sound system), *Scenes* (Riverside, Aquarium, Morning dew, Savanna, Morning coffee,
Reunification train), *Festive* (Lunar New Year, Christmas sweater), *Pixel* (old quarter, rice field), *Places* (Hanoi, Saigon, Hoi An, Ha Long,
Paris, London, Tokyo, New York), *Worlds* (Cyberpunk, Outer space, Empire, Dinosaurs) and *History* (ten themes from the history of Viet Nam).

## Cards

Every theme that paints a body (all of them but the *Simple backgrounds*) has `cards: true`: each island keeps a glass card on the painted body
instead of lying bare on it. The body can then be as rich as it likes, with grain, stones, water or fire, and the text still stands on a plain
card. For these themes the palette is made for the card: `palette().solid` is the colour of the card, and the test checks the text against that and
not against the body. A theme without art is only glass, and what tells the five of them apart is the tint, the rim and the glow in `palette`.
The shell draws a card where `ThemeSpec::cards` is set and a skin is on (`overlay.rs`, mirrored in `render.rs`); in a contrast theme, or with the
body off, the cards go with the skin.

## Where things live

| | |
|---|---|
| `core/themes.rs` | the data, the palettes, and the tests that every palette is readable and every theme is listed once |
| `shell/skin.rs` | what is painted: the body of the bar (one painter for each material, scene ground, place and period, in `Pattern`), the still scenes, the pixel art |
| `shell/places.rs` | the places, worlds and history: the scene of each, what passes in front of it, the rain and the lights that blink |
| `shell/hanoi.rs` | Hanoi alone: a low frieze of small landmarks, trees, houses and people along the whole width, and a dragon above it, over a jade body; its scene is a little higher than the others |
| `shell/stage.rs` | what moves: it is given the hour, the pointer, whether music plays and whether it may move at all |
| `shell/pet.rs`, `core/pet.rs` | the pet: what it is seen as, and what it does next, decided from numbers alone and tested |
| `shell/overlay.rs` | puts the body, the scene, the stage and the pet on the band of glass of each screen |

Everything is painted once into a layer and kept, so nothing is drawn again while the dock stands still. What moves is started in the compositor,
which runs it on its own thread; the program is woken only when something it started is over. A stage is not alive while power is saved, with
animations off, while the bar is out of sight or behind a full-screen window, or in a contrast theme of Windows, which no theme overrides.
Scenes and the pet stand in the part of the showing window that takes no clicks, so they can never be in the way of anything. For now they are for a
bottom edge only.

## Adding a theme

1. Add a `ThemeId` and a `ThemeSpec` line (with `cards: true` if it has a body), the colours of its card in `palette`, and the middle colour of the
   body in `ThemeId::body`. Config names are the kebab-case
   of the variant (`ThemeId::HoiAn` is `hoi-an`).
2. Paint it: for a place, add a `Place`, its scene, what passes (`vehicles`), whether it rains (`rainy`) and where lights blink (`lights`), and its
   body in `skin::place_skin`. For anything else, a `Skin` in `skin::named` and, if it moves, a `Kind` and an arm in `Stage::new`.
3. The tests say what is missing: the text of the palette must be readable on the card (4.5 : 1), or on **both ends** of the painted body for a
   theme without cards, the painted body must be what `core` checked the palette against, and every name must be known to the shell.
4. Texts go through `tr("…")` with English as the key; every new key goes in all language files. The name "Space" is taken (it is the space bar), so
   the theme is "Outer space".
5. Look at it: `smooth --render bar out.png "set=[look]\npreset='hoi-an'"`. Try `scale=1.25`, `scale=1.5`, `scale=2`, `screen=1366x768`, `light`, and
   `hour=21` for scenes that follow the hour. `smooth --render settings-look out.png` is the page with the pictures, `smooth --render pet out.png` the pet.

## Where the pictures come from

All of it is drawn in code, with the painter of this program, for this program: the patterns, the buildings, the animals, the vehicles, the pixel
art (written out as rows of characters in `skin.rs`), the cat, and the frieze of Hanoi (`hanoi.rs`). No picture, font, sound or piece of code was
taken from another program, and nothing is downloaded. The subjects (a drum, a bridge, a tower, a battle) are history, places and common things;
the names of the themes are those. If a picture is ever taken from somewhere else, its author and licence belong in this table before it is used.

| What | Source | Licence |
|---|---|---|
| Every theme, scene, vehicle, animal, pattern and the pet | drawn in code for Smooth (`skin.rs`, `places.rs`, `hanoi.rs`, `pet.rs`) | GPL-3.0, as the program |
| Ideas of what a dock theme can be (materials, cards, scenes) | seen in the screenshots and descriptions of [Dock Studio](https://github.com/kiichingo/dock-studio) | not copied: the repository has no licence, so nothing of it was taken, no code, no image, no colour table |
| Pixel art | rows of characters in `skin.rs`, drawn for Smooth | GPL-3.0 |
| Names of places, people and periods | the names themselves, in plain use | not a work |

## What has been looked at, and what has not

Looked at, with `--render`, at 1, 1.5 and 2 times, and on a 1366×768 screen: all 44 themes, group by group, and each group's pictures in *Settings →
Appearance*. Tested: palettes, the middle of
every body, the readability of the text at both ends of it, the names, the pet's walks. Measured: a stage that is alive costs the program no
measurable processor time over a bar without one, and going through all 44 themes twice in a row (config rewritten every two seconds) leaves the
program with the memory it began with and the same number of handles; the pictures of a look that was left are given back five seconds after the
last change.
Not yet looked at on a real bar: the cards and bodies in the live overlay (only the render path was seen), the glass of Windows behind the *Simple
backgrounds*, the movement itself (only still pictures were seen), sleep and wake, a program in full screen, several screens with
different scalings at the same time, and the docks at the top and the sides, where scenes are not drawn at all.
