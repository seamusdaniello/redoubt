# Redoubt

A 2-D first-person cockpit fighter. You command a **MiG-15** over the Arctic
circle and work to shoot down incoming US fighter jets before they slip past
your canopy and breach the redoubt.

Named for the Borodino Redoubt in *War and Peace* — a last line of defense.

Built in Rust with [macroquad](https://macroquad.rs).

## Run it

```sh
cargo run            # dev build, fast to compile
cargo run --release  # smooth, optimized build
```

## Controls

The game opens on a title screen (the menu is in Russian, with English
subtitles, as a gag). Use the **arrow keys** to pick an item and **Enter** to
confirm: **В БОЙ** scrambles you off the runway at Severomorsk, **УПРАВЛЕНИЕ**
shows the controls, **ВЫХОД** quits.

The jet flies **bank-to-turn**, like a real aircraft: roll into the direction you
want and the nose comes round. Pitch is **inverted** (pull back to climb), as in a
real stick.

| Key | Action |
| --- | --- |
| `↑` / `↓` + `Enter` | Navigate the menu / confirm |
| `A` / `←` · `D` / `→` | Roll (bank) left / right — banking turns the jet |
| `W` / `↑` | Nose down (stick forward) |
| `S` / `↓` | Nose up (stick back, climb) — pitch is inverted |
| `Shift` | Full throttle (surge toward Vmax) |
| `Ctrl` / `B` | Air brakes (bleed speed to break a gun lead) |
| `Q` / `E` | Barrel roll left / right (dodge fire — but it builds vertigo) |
| `Space` | Fire guns (they overheat if you hold the trigger) |
| `M` | Fire a missile (one-shot kill; earned every few kills) |
| `T` / `Y` | Cycle time of day / weather |
| `-` / `=` | Lower / raise steering sensitivity (any time) |
| `F` | Toggle fullscreen |
| `R` | Scramble again (after you go down) |
| `Esc` | Back to the menu |

### Gamepad (PS5 DualSense)

Plug in over USB-C or pair over Bluetooth. **Left stick** rolls/pitches, **L1/R1**
also roll, **Circle/Square** are throttle/air-brake, **D-pad ←/→** barrel-roll,
**R2/Cross** fire guns, **L2/Triangle** fire a missile, **Options** opens the menu.

**The scramble:** every sortie begins on the runway at **Severomorsk** — you
roll out, rotate, and climb away past the control tower and hangars before the
US jets come up to meet you.

**Going down:** when your hull fails you don't just stop — you lose control and
**spiral into the Barents Sea**. The nose drops toward a steep, near-vertical
dive so you're staring down at the water coming up, and *how* you tumble depends
on where you were hit worst: an engine out drops you into a flatter spin; a
sheared wing snaps you into a hard roll to that side; a cockpit hit tips the nose
right over. When you finally hit, the **cockpit is destroyed** — a blinding
blast, then a charred shell with shattered, cracked dials and a roaring fire
filling the windscreen, belching smoke. Fly into the ice or ram a jet and the
impact is instant.

**Survival mode:** a couple of jets to start, with more joining over time. The
sun rises gradually from behind the horizon. Below you is a varied Arctic
**pack-ice field** — stretches of open ocean and thin black leads breaking up the
ice, drifting floes with crisp outlines, rocky skerries, and icebergs of many
shapes and sizes (tabular slabs, jagged peaks, pinnacle clusters, ice arches),
all tinted by the time of day. Take hits and your jet shakes, dials fail, smoke
pours, warning lamps light, and location-based damage bites — a shot-out canopy
ices over the glass, a wing hit drags you into a bank you must fight, an engine
hit costs you speed. Down 5 jets to load a **missile** (`M`) that kills an F-84
outright.

Enemies **shoot back** (dodge their tracers by jinking) and show a **health bar**
once hit. Your jet is a cross of wings + fuselage: a jet lined up to ram you hits
whatever your silhouette covers, so **roll (`A`/`D`) to slip your wings off an
incoming jet**, or **barrel-roll (`Q`/`E`) to duck a burst of fire** — though lean
on the barrel roll too hard and vertigo sets in, swimming and blurring the view
while the controls go sluggish. After dark, enemies run blinking red/green wingtip
navigation lights so you can still spot them.

**The panel is live.** The left cluster is a working flight group — airspeed
indicator, artificial horizon (pitch + bank), altimeter, turn-and-bank with a
slip ball, gyro compass, and vertical-speed — all reading your real state. The
right cluster is engine instruments that *fail* (red rim, dropped needle) as the
jet is shot up. The bottom-right HUD shows a **top-view damage silhouette** whose
surfaces redden as each part (wings, canopy, engine) takes hits, alongside your
kills, survival time and current wave. A **missile lock bracket** frames the
nearest target ahead — dim while tracking, solid with `LOCK` once a missile is
loaded and it's in range.

Enemies fly real attack passes, so you see them from every angle — head-on,
banking, from the side, above and below. The game opens at a dynamic sunrise
that lightens into day. It renders into a 512×480 internal buffer (`RES_SCALE`
in `config.rs` — bump it for even more pixels) scaled up with hard NES pixels.

You fly through a true 3-D world: dive into the ground and you crash, fly into a
jet and you collide. Watch your altitude (top-left) and airspeed (top-right).

Line an enemy jet up in the gunsight at the center of your canopy and fire.
Watch the heading-up **radar scope** (bottom-center) for contacts all the way
around you: you're the arrow at the center, forward is up, and a jet on your
tail shows at the bottom. Close contacts blink red, a tick above/below each blip
says whether it's higher or lower than you, and a jet sliding onto your six
trips a **THREAT ON YOUR SIX** alert. Enemy pilots now try hard *not* to ram
you — they bank away to slice past close rather than fly through you — so a
collision is usually you steering into them, which rolling still saves you from.

## How the view works

There's no real 3-D flight model. Enemies live in a simple 3-D space relative
to the player (who sits at the origin). Each frame we rotate them into the
cockpit's view frame by the current yaw and pitch, then project them to the
screen with perspective — closer jets render larger. Steering pans the world;
the horizon, sun and clouds slide to sell the turn. This is the same trick the
Top Gun NES cockpit used, and it keeps the art and physics tractable.

## The NES look

The whole game is drawn into a **512×480** internal buffer — think "NES if the
NES had 16 GB of RAM": flat color bands (no gradients), a small palette, and
sprites built from axis-aligned rectangles, but at a high enough resolution to
carry real detail. That buffer is then scaled up to the window with
**nearest-neighbour** filtering (integer scale, letterboxed), which is what gives
you the fat, hard-edged pixels instead of smooth vector shapes. A proper bitmap
font with real Cyrillic glyphs is on the roadmap.

## Roadmap

Done so far: steering, true-3-D flight with ground/midair collisions,
range-scaled enemy sprites seen from every angle, dogfight AI, guns + hit
detection, enemy return-fire, missiles with a lock bracket, location-based
battle damage, a live instrument panel, survival waves, a gradual sunrise, and
the radar. Next up, roughly in order:

- [ ] Sound: engine drone, cannon, lock tone, explosions
- [ ] Real sprite art for the jets (the current grids are placeholders)
- [ ] A win condition / mission structure beyond endless survival
- [ ] Fuel and ammo limits
- [ ] A proper bitmap font with real Cyrillic labels
- [ ] WASM build so it runs in the browser (`rustup target add wasm32-unknown-unknown`)

## Layout — where to edit what

The code is split so the art and feel are easy to make your own:

| File | What's in it | Edit it to… |
| --- | --- | --- |
| `src/palette.rs` | Every color, named, in one place | Retint the whole game |
| `src/config.rs` | Resolution + gameplay tuning numbers | Change flight feel, FOV, difficulty |
| `src/sprites.rs` | The enemy jet as an ASCII pixel grid | Redraw / recolor the jet (edit the rows) |
| `src/sky.rs` | Time-of-day keyframes + interpolation | Retime or recolor the day/night cycle |
| `src/world.rs` | Sky bands, snow, sun, clouds, aurora | Restyle the backdrop |
| `src/weather.rs` | Fronts, wind, cloud/fog/snow, faux-METAR | Tune the weather system |
| `src/terrain.rs` | Pack ice, bergs, flags + their collision | Change the world below you |
| `src/airfield.rs` | Severomorsk runway + buildings (the scramble) | Redesign the airbase |
| `src/menu.rs` | Title screen, pixel font, hammer-and-sickle | Reword the menu / retitle |
| `src/cockpit.rs` | MiG-15 canopy, panel, gauges, gunsight | Reshape the cockpit (layout consts up top) |
| `src/hud.rs` | Score, hull bar, radar, warnings | Change the readouts |
| `src/enemy.rs` | Enemy data + 3-D→2-D projection | Change how enemies move/appear |
| `src/pad.rs` | Gamepad (gilrs) polling + button map | Remap the controller |
| `src/game.rs` | State + per-frame update (flight, combat, damage) | Change rules, flight model, gunnery, damage |
| `src/main.rs` | Game loop + the pixel-scaling blit | Rarely |

**Redrawing the enemy jet** is the fun one: open `src/sprites.rs` and edit the
view grids — `FRONT`, `QUARTER`, `SIDE`, `REAR`, `TOP`, `BOTTOM`. The game picks
one per frame from the angle you're seeing the jet at (and mirrors left/right),
so you can draw each silhouette by hand. Each character is one fat pixel —
`K`/`M`/`L` are dark/mid/light metal, `C` is canopy glass, `I` is insignia, `E`
is exhaust glow, `.` is transparent. Keep every row in a grid the same width.

## Sprite editor tool

`tools/sprite-editor.html` is a standalone pixel-art editor for making game
objects — jets, icebergs, explosions. Open it in a browser:

```sh
open tools/sprite-editor.html   # macOS
```

Paint on the grid with the Redoubt palette (add your own colors for new
objects), preview at game scale, then **Generate Rust snippet** to get a
ready-to-paste `[&str; N]` sprite plus the matching `sprite_color` arms. It can
also **import** an existing sprite (paste the rows) so you can edit `SABRE`. Hand
the generated snippet back and I'll wire the object into the game.
