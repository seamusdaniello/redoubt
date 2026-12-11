//! The Arctic surface: a varied pack-ice field drawn in deliberately chunky NES
//! pixels. Two kinds of world-space feature sit on the sea (y = 0) and project
//! like any object, so they scroll with real parallax and recycle into a ring
//! around you:
//!
//!   * **Flat patches** on the water — open-ocean polynyas, thin black leads,
//!     and drifting floes — that break the ice up with dark water and outlines.
//!   * **Tall formations** — tabular bergs, jagged peaks, pinnacle clusters,
//!     ice arches, and dark rocky skerries.
//!
//! Everything is rasterized onto a coarse `CHUNK` grid as flat blocks (diagonals
//! stair-step, nothing is sub-pixel) and tinted by the time of day. Tune shapes
//! here; colors live in `palette.rs`.

use crate::config::*;
use crate::enemy::project;
use crate::palette as pal;
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// The size of one fat "NES pixel" for terrain, in buffer pixels. Bump for even
/// chunkier ground.
const CHUNK: f32 = 3.0 * PX;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Ocean,
    Lead,
    Floe,
    Tabular,
    Peak,
    Pinnacle,
    Arch,
    Rock,
    Flag,
}

impl Kind {
    fn is_flat(self) -> bool {
        matches!(self, Kind::Ocean | Kind::Lead | Kind::Floe)
    }
    fn width_factor(self) -> f32 {
        match self {
            Kind::Tabular => 1.7,
            Kind::Arch => 1.4,
            Kind::Rock => 1.5,
            Kind::Pinnacle => 0.55,
            _ => 1.0,
        }
    }
}

pub struct Feature {
    pub pos: Vec3,
    pub size: f32, // tall: height; flat: radius (meters)
    pub kind: Kind,
    pub seed: u32,
    pub rot: f32,
    pub aspect: f32, // flat: elongation
}

/// Deterministic 0..1 hash for chunky, repeatable per-column/per-row jaggedness.
fn hashf(a: f32, b: f32) -> f32 {
    let v = (a * 127.1 + b * 311.7).sin() * 43758.5;
    v - v.floor()
}

/// Snap a coordinate down to the chunk grid so blocks line up as fat pixels.
fn snap(v: f32) -> f32 {
    (v / CHUNK).floor() * CHUNK
}

/// Is the sea surface at this world (x, z) open water — a lead or polynya — rather
/// than solid pack ice? Big slow lobes of overlapping waves carve open leads across
/// the floe; deterministic, so ditching over water vs ice is consistent with place.
pub fn is_open_water(x: f32, z: f32) -> bool {
    let n = (x * 0.00068).sin() * (z * 0.00091).cos()
        + (x * 0.00130 + 2.0).sin() * 0.5
        + (z * 0.00110 - 1.0).sin() * 0.5
        + (x * 0.00043 + z * 0.00051).sin() * 0.6;
    n > 0.35
}

/// If the player at `pos` has flown into the body of a tall berg or ice structure,
/// return a crash message for it. Flat ice/water and thin flagpoles don't count —
/// this only bites when you're down low among the bergs. The collision cylinder is
/// a little tighter than the drawn silhouette so you don't clip invisible walls.
pub fn struck_feature(features: &[Feature], pos: Vec3) -> Option<&'static str> {
    for f in features {
        if f.kind.is_flat() || f.kind == Kind::Flag {
            continue;
        }
        let top = GROUND_Y + f.size; // features sit on the sea, rising `size` meters
                                     // Only count a hit when you're genuinely down in the lower body of the berg,
                                     // not skimming over its top.
        if pos.y > top * 0.80 {
            continue;
        }
        // A tight collision cylinder around the trunk — well inside the drawn
        // silhouette and capped, so you only crash on a real fly-into, never a
        // near-miss off to the side.
        let radius = (f.size * f.kind.width_factor() * 0.22).clamp(10.0, 55.0);
        let dx = pos.x - f.pos.x;
        let dz = pos.z - f.pos.z;
        if dx * dx + dz * dz < radius * radius {
            return Some(match f.kind {
                Kind::Pinnacle | Kind::Peak => "FLEW INTO AN ICE PEAK",
                Kind::Arch => "CLIPPED AN ICE ARCH",
                Kind::Rock => "SMASHED INTO A ROCK STACK",
                _ => "SLAMMED INTO AN ICEBERG",
            });
        }
    }
    None
}

fn spawn(center: Vec3, kind: Kind, r_min: f32, r_max: f32) -> Feature {
    let a = rand::gen_range(0.0, TAU);
    let r = rand::gen_range(r_min, r_max);
    let (size, aspect) = match kind {
        Kind::Ocean => (rand::gen_range(260.0, 760.0), rand::gen_range(0.8, 1.7)),
        Kind::Lead => (rand::gen_range(70.0, 180.0), rand::gen_range(2.6, 5.0)),
        Kind::Floe => (rand::gen_range(120.0, 420.0), rand::gen_range(0.7, 1.4)),
        Kind::Tabular => (rand::gen_range(120.0, ICEBERG_MAX_SIZE), 1.0),
        Kind::Rock => (rand::gen_range(ICEBERG_MIN_SIZE, 90.0), 1.0),
        Kind::Flag => (rand::gen_range(FLAG_HEIGHT_MIN, FLAG_HEIGHT_MAX), 1.0),
        _ => (rand::gen_range(ICEBERG_MIN_SIZE, ICEBERG_MAX_SIZE), 1.0),
    };
    Feature {
        pos: vec3(center.x + a.cos() * r, GROUND_Y, center.z + a.sin() * r),
        size,
        kind,
        seed: rand::gen_range(0u32, 100_000u32),
        rot: rand::gen_range(0.0, TAU),
        aspect,
    }
}

fn rand_berg() -> Kind {
    match rand::gen_range(0.0, 1.0) {
        x if x < 0.34 => Kind::Peak,
        x if x < 0.60 => Kind::Tabular,
        x if x < 0.78 => Kind::Pinnacle,
        x if x < 0.89 => Kind::Arch,
        _ => Kind::Rock,
    }
}

fn rand_patch() -> Kind {
    match rand::gen_range(0.0, 1.0) {
        x if x < 0.45 => Kind::Ocean,
        x if x < 0.67 => Kind::Lead,
        _ => Kind::Floe,
    }
}

pub fn field(player: Vec3) -> Vec<Feature> {
    let mut v = Vec::with_capacity(ICEBERG_COUNT + PATCH_COUNT);
    for _ in 0..ICEBERG_COUNT {
        v.push(spawn(
            player,
            rand_berg(),
            ICEBERG_FIELD_MIN,
            ICEBERG_RING_MAX,
        ));
    }
    for _ in 0..PATCH_COUNT {
        v.push(spawn(player, rand_patch(), PATCH_RING_MIN, PATCH_RING_MAX));
    }
    for _ in 0..FLAG_COUNT {
        v.push(spawn(player, Kind::Flag, FLAG_FIELD_MIN, ICEBERG_RING_MAX));
    }
    v
}

pub fn update(features: &mut [Feature], player: Vec3) {
    for f in features.iter_mut() {
        let dx = f.pos.x - player.x;
        let dz = f.pos.z - player.z;
        let d = (dx * dx + dz * dz).sqrt();
        let recycle = if f.kind.is_flat() {
            PATCH_RECYCLE_DIST
        } else {
            ICEBERG_RECYCLE_DIST
        };
        if d > recycle {
            let (rmin, rmax) = if f.kind.is_flat() {
                (PATCH_RING_MIN, PATCH_RING_MAX)
            } else {
                (ICEBERG_RING_MIN, ICEBERG_RING_MAX)
            };
            *f = spawn(player, f.kind, rmin, rmax);
        }
    }
}

fn shade(c: Color, k: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, c.a)
}

pub fn day_light(clock: f32) -> f32 {
    (0.45 + 0.55 * crate::sky::sun_elev(clock).clamp(0.0, 1.0)).clamp(0.42, 1.0)
}

pub fn draw(features: &[Feature], player: Vec3, yaw: f32, pitch: f32, clock: f32) {
    let light = day_light(clock);
    let mut sorted: Vec<(f32, &Feature)> = features
        .iter()
        .map(|f| ((f.pos - player).length(), f))
        .collect();
    sorted.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

    for (_d, f) in sorted {
        if f.kind.is_flat() {
            draw_flat(f, player, yaw, pitch, light);
            continue;
        }
        if let Some((bx, by, r)) = project(f.pos - player, yaw, pitch) {
            let scale = r / ENEMY_RADIUS;
            let h = f.size * scale;
            let w = f.size * f.kind.width_factor() * scale;
            if h < CHUNK || !(-RH..=2.0 * RH).contains(&by) {
                continue;
            }
            match f.kind {
                Kind::Tabular => draw_tabular(bx, by, w, h, f.seed, light),
                Kind::Peak => draw_peak(bx, by, w, h, f.seed, light),
                Kind::Pinnacle => draw_pinnacle(bx, by, w, h, light),
                Kind::Arch => draw_arch(bx, by, w, h, light),
                Kind::Rock => draw_rock(bx, by, w, h, f.seed, light),
                Kind::Flag => draw_flag(bx, by, h, f.seed, light),
                _ => {}
            }
        }
    }
}

// ---- Flat water features: chunky stair-stepped blobs -----------------------

fn draw_flat(f: &Feature, player: Vec3, yaw: f32, pitch: f32, light: f32) {
    let (fill, outline) = match f.kind {
        Kind::Ocean => (pal::OCEAN_DEEP, pal::OCEAN_MID),
        Kind::Lead => (pal::LEAD_DARK, pal::OCEAN_DEEP),
        Kind::Floe => (
            if f.seed.is_multiple_of(2) {
                pal::FLOE_HI
            } else {
                pal::FLOE_MID
            },
            pal::ICE_OUTLINE,
        ),
        _ => return,
    };
    // Project center + extent points to get a screen ellipse (foreshortened).
    let center = project(f.pos - player, yaw, pitch);
    let right = project(
        f.pos + vec3(f.size * f.aspect, 0.0, 0.0) - player,
        yaw,
        pitch,
    );
    let near = project(f.pos + vec3(0.0, 0.0, -f.size) - player, yaw, pitch);
    let far = project(f.pos + vec3(0.0, 0.0, f.size) - player, yaw, pitch);
    let (cx, _cyp) = match center {
        Some((x, y, _)) => (x, y),
        None => return,
    };
    let (rx, top, bot) = match (right, near, far) {
        (Some(r), Some(n), Some(fr)) => ((r.0 - cx).abs().max(CHUNK), fr.1.min(n.1), fr.1.max(n.1)),
        _ => return,
    };
    let cy = (top + bot) * 0.5;
    let ry = ((bot - top) * 0.5).max(CHUNK);
    let shear = f.rot.sin() * 0.45; // lopsided so floes/leads aren't tidy ellipses
    let fillc = shade(fill, light);
    let outc = shade(outline, light);

    let mut yy = snap(top);
    let mut row = 0i32;
    while yy < bot {
        let fy = ((yy - cy) / ry).clamp(-1.0, 1.0);
        let jitter = 0.72 + 0.4 * hashf(f.seed as f32, row as f32);
        let hw = rx * (1.0 - fy * fy).max(0.0).sqrt() * jitter;
        let rowcx = cx + (yy - cy) * shear;
        if hw >= CHUNK {
            let x0 = snap(rowcx - hw);
            let wdt = (snap(hw * 2.0)).max(CHUNK);
            draw_rectangle(x0, yy, wdt + 0.6, CHUNK + 0.6, fillc);
            // Chunky outline on the left/right edge of each row.
            draw_rectangle(x0, yy, CHUNK + 0.6, CHUNK + 0.6, outc);
            draw_rectangle(x0 + wdt - CHUNK, yy, CHUNK + 0.6, CHUNK + 0.6, outc);
        }
        yy += CHUNK;
        row += 1;
    }
}

// ---- Tall formations: column rasterizer ------------------------------------

/// Rasterize a formation as fat vertical columns whose heights follow `profile`
/// (u in -1..1 across the width → height fraction 0..1). Diagonals stair-step.
///
/// Takes the geometry, lighting and full shading palette as flat parameters — for a
/// low-level rasterizer these read more clearly inline than wrapped in a struct.
#[allow(clippy::too_many_arguments)]
fn columns<F: Fn(f32) -> f32>(
    bx: f32,
    by: f32,
    w: f32,
    h: f32,
    light: f32,
    body: Color,
    hi: Color,
    shadow: Color,
    out: Color,
    waterline: Option<Color>,
    profile: F,
) {
    let left = bx - w * 0.5;
    let n = ((w / CHUNK).ceil() as i32).max(1);
    for c in 0..n {
        let x = snap(left + c as f32 * CHUNK);
        let u = (((x + CHUNK * 0.5) - bx) / (w * 0.5 + 0.001)).clamp(-1.0, 1.0);
        let hf = profile(u);
        if hf <= 0.02 {
            continue;
        }
        let colh = ((h * hf / CHUNK).round() * CHUNK).max(CHUNK);
        let top = by - colh;
        let base = if u > 0.18 { shadow } else { body };
        draw_rectangle(x, top, CHUNK + 0.6, colh + 0.6, shade(base, light));
        if u < -0.1 {
            draw_rectangle(x, top, CHUNK + 0.6, CHUNK, shade(hi, light)); // sunlit upper-left
        }
        draw_rectangle(x, top, CHUNK + 0.6, PX, shade(out, light)); // dark top rim = outline
    }
    if let Some(wl) = waterline {
        draw_rectangle(
            snap(left) - CHUNK,
            by - 2.0 * PX,
            w + 2.0 * CHUNK,
            3.0 * PX,
            shade(wl, light),
        );
    }
}

fn draw_peak(bx: f32, by: f32, w: f32, h: f32, seed: u32, light: f32) {
    let s = seed as f32;
    columns(
        bx,
        by,
        w,
        h,
        light,
        pal::ICE_MID,
        pal::ICE_HI,
        pal::ICE_SHADOW,
        pal::ICE_OUTLINE,
        Some(pal::ICE_BLUE),
        |u| {
            let a = (hashf(s, 1.0) - 0.5) * 0.3;
            let main = (1.0 - (u - a).abs()).clamp(0.0, 1.0);
            let shoulder = (0.62 - (u + 0.4).abs() * 1.8).clamp(0.0, 1.0);
            main.max(shoulder) * (0.86 + 0.14 * hashf(s, (u * 9.0).floor()))
        },
    );
}

fn draw_pinnacle(bx: f32, by: f32, w: f32, h: f32, light: f32) {
    columns(
        bx,
        by,
        w,
        h,
        light,
        pal::ICE_MID,
        pal::ICE_HI,
        pal::ICE_SHADOW,
        pal::ICE_OUTLINE,
        Some(pal::ICE_BLUE),
        |u| {
            let spike =
                |center: f32, ht: f32| (1.0 - ((u - center).abs() / 0.28)).clamp(0.0, 1.0) * ht;
            spike(0.0, 1.0)
                .max(spike(-0.5, 0.62))
                .max(spike(0.55, 0.75))
        },
    );
}

fn draw_rock(bx: f32, by: f32, w: f32, h: f32, seed: u32, light: f32) {
    let s = seed as f32;
    columns(
        bx,
        by,
        w,
        h * 0.7,
        light,
        pal::ROCK,
        pal::ROCK_HI,
        pal::ROCK_DK,
        pal::ROCK_DK,
        None,
        |u| {
            let base = (1.0 - u.abs() * 0.9).clamp(0.0, 1.0);
            base * (0.65 + 0.35 * hashf(s, (u * 7.0).floor()))
        },
    );
}

fn draw_tabular(bx: f32, by: f32, w: f32, h: f32, seed: u32, light: f32) {
    let body = shade(pal::ICE_MID, light);
    let hi = shade(pal::ICE_HI, light);
    let sh = shade(pal::ICE_SHADOW, light);
    let out = shade(pal::ICE_OUTLINE, light);
    let strata = shade(pal::BERG_STRATA, light);
    let left = snap(bx - w * 0.5);
    let w2 = (snap(w)).max(CHUNK);
    let h2 = ((h / CHUNK).round() * CHUNK).max(CHUNK);
    let top = by - h2;
    draw_rectangle(left, top, w2 + 0.6, h2 + 0.6, body);
    draw_rectangle(left, top, w2 + 0.6, (CHUNK * 1.5).min(h2), hi); // sunlit flat top
    draw_rectangle(snap(bx + w * 0.15), top, snap(w * 0.34) + 0.6, h2 + 0.6, sh); // shadow face
    let mut yy = top + CHUNK * 2.0;
    let mut r = 0;
    while yy < by - CHUNK {
        if r % 2 == 0 {
            draw_rectangle(left, snap(yy), w2 + 0.6, PX, strata); // compression bands
        }
        yy += CHUNK * 2.0;
        r += 1;
    }
    draw_rectangle(left, top, w2 + 0.6, PX, out); // top outline
    draw_rectangle(left, top, PX, h2, hi); // bright left edge
    draw_rectangle(left + w2 - PX, top, PX, h2, out); // right outline
    let _ = seed;
    draw_rectangle(
        left - CHUNK,
        by - 2.0 * PX,
        w2 + 2.0 * CHUNK,
        3.0 * PX,
        shade(pal::ICE_BLUE, light),
    );
}

// ---- Soviet flag on a pole -------------------------------------------------

/// A red banner on a pole planted on the ground at projected point (bx, by) with
/// pole height `h` in buffer pixels. The banner flutters in chunky NES steps and,
/// when big enough on screen, shows a gold star and hammer-and-sickle at the hoist.
pub fn draw_flag(bx: f32, by: f32, h: f32, seed: u32, light: f32) {
    if h < 3.0 * CHUNK {
        return;
    }
    let pole_x = snap(bx);
    let pole_top = snap(by - h);
    let pw = (snap(h * 0.05)).max(PX);

    // Pole + a gold finial ball on top.
    draw_rectangle(
        pole_x - pw * 0.5,
        pole_top,
        pw + 0.6,
        snap(h) + 0.6,
        shade(pal::FLAG_POLE, light),
    );
    draw_rectangle(
        pole_x - pw * 0.5,
        pole_top,
        PX,
        snap(h) + 0.6,
        shade(pal::FLAG_POLE_HI, light),
    );
    draw_rectangle(
        pole_x - CHUNK * 0.5,
        pole_top - CHUNK,
        CHUNK + 0.6,
        CHUNK + 0.6,
        shade(pal::GOLD, light),
    );

    // Banner at the top third of the pole, built as a grid of fat cells that
    // flutter more toward the free edge.
    let bw = h * 0.46;
    let bh = h * 0.3;
    let hoist = pole_x + pw * 0.5;
    let cols = ((bw / CHUNK).ceil() as i32).max(1);
    let rows = ((bh / CHUNK).ceil() as i32).max(1);
    let frame = (get_time() * 6.0).floor() as f32;
    let red = shade(pal::FLAG_RED, light);
    let reddk = shade(pal::FLAG_RED_DK, light);
    let gold = shade(pal::GOLD, light);

    // Per-column flutter offset, snapped to the chunk grid (discrete NES motion).
    let wave = |c: i32| -> f32 {
        let fcol = c as f32 / cols.max(1) as f32;
        let w = (frame * 0.9 + fcol * 6.0 + seed as f32).sin() * (bh * 0.22) * fcol;
        (w / CHUNK).round() * CHUNK
    };

    for c in 0..cols {
        let x = hoist + c as f32 * CHUNK;
        let off = wave(c);
        for r in 0..rows {
            let y = pole_top + r as f32 * CHUNK + off;
            // A few folds: darker cells along diagonals and the trailing edge.
            let fold = (c + r) % 5 == 0 || c == cols - 1;
            draw_rectangle(
                x,
                y,
                CHUNK + 0.6,
                CHUNK + 0.6,
                if fold { reddk } else { red },
            );
        }
    }

    // Emblem at the hoist (its columns barely flutter, so place it statically).
    let eoff = wave(1);
    let ex = hoist + CHUNK;
    let ey = pole_top + CHUNK + eoff;
    if cols >= 6 && rows >= 7 {
        flag_emblem_full(ex, ey, gold);
    } else if cols >= 3 && rows >= 3 {
        flag_star(ex, ey, gold);
    }
}

/// A small gold star (chunky plus/diamond).
fn flag_star(x0: f32, y0: f32, gold: Color) {
    for &(c, r) in &[(1i32, 0i32), (0, 1), (1, 1), (2, 1), (1, 2)] {
        draw_rectangle(
            x0 + c as f32 * CHUNK,
            y0 + r as f32 * CHUNK,
            CHUNK + 0.6,
            CHUNK + 0.6,
            gold,
        );
    }
}

/// Gold star over a hammer-and-sickle, in fat cells (needs a large banner).
fn flag_emblem_full(x0: f32, y0: f32, gold: Color) {
    // (col, row) cells. Star on top; sickle arc + hammer below.
    let cells: &[(i32, i32)] = &[
        // star
        (2, 0),
        (1, 1),
        (2, 1),
        (3, 1),
        (2, 2),
        // sickle (an arc opening up-right)
        (1, 4),
        (1, 5),
        (2, 6),
        (3, 6),
        (4, 5),
        (4, 4),
        // hammer (handle + head crossing the sickle)
        (2, 4),
        (3, 3),
        (4, 2),
        (3, 2),
        (4, 3),
    ];
    for &(c, r) in cells {
        draw_rectangle(
            x0 + c as f32 * CHUNK,
            y0 + r as f32 * CHUNK,
            CHUNK + 0.6,
            CHUNK + 0.6,
            gold,
        );
    }
}

fn draw_arch(bx: f32, by: f32, w: f32, h: f32, light: f32) {
    let body = shade(pal::ICE_MID, light);
    let hi = shade(pal::ICE_HI, light);
    let out = shade(pal::ICE_OUTLINE, light);
    let left = snap(bx - w * 0.5);
    let w2 = (snap(w)).max(CHUNK);
    let legw = (snap(w * 0.24)).max(CHUNK);
    let legh = (snap(h * 0.72)).max(CHUNK);
    let spanh = (snap(h * 0.32)).max(CHUNK);
    let top = by - ((h / CHUNK).round() * CHUNK);
    // Two legs and a spanning top; sky shows through the gap.
    draw_rectangle(left, by - legh, legw + 0.6, legh + 0.6, body);
    draw_rectangle(left + w2 - legw, by - legh, legw + 0.6, legh + 0.6, body);
    draw_rectangle(left, top, w2 + 0.6, spanh + 0.6, body);
    draw_rectangle(left, by - legh, PX, legh, hi);
    draw_rectangle(left, top, w2 + 0.6, PX, out);
    draw_rectangle(left, top, PX, spanh, hi);
    draw_rectangle(left + w2 - PX, by - legh, PX, legh, out);
    draw_rectangle(
        left - CHUNK,
        by - 2.0 * PX,
        w2 + 2.0 * CHUNK,
        3.0 * PX,
        shade(pal::ICE_BLUE, light),
    );
}
