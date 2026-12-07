//! Severomorsk airbase at the world origin: a runway stretching down +Z with
//! centerline dashes and edge stripes, plus a control tower and hangars. Drawn
//! with the same point-projection the enemies use, so it simply recedes as you
//! climb out and fly away — no special-casing per phase.

use crate::config::{ENEMY_RADIUS, GROUND_Y, PX};
use crate::enemy::project;
use crate::game::Game;
use crate::palette as pal;
use macroquad::prelude::*;

const HALF_W: f32 = 42.0; // runway half-width (meters)
const Z_NEAR: f32 = -260.0; // behind the start line
const Z_FAR: f32 = 3600.0;
const SEG: f32 = 90.0; // segment length for the recede-correct fill

fn proj(g: &Game, x: f32, z: f32) -> Option<(f32, f32)> {
    let p = vec3(x, GROUND_Y, z) - g.pos;
    project(p, g.yaw, g.pitch).map(|(sx, sy, _)| (sx, sy))
}

fn quad(a: Option<(f32, f32)>, b: Option<(f32, f32)>, c: Option<(f32, f32)>, d: Option<(f32, f32)>, col: Color) {
    if let (Some(a), Some(b), Some(c), Some(d)) = (a, b, c, d) {
        let a = vec2(a.0, a.1);
        let b = vec2(b.0, b.1);
        let c = vec2(c.0, c.1);
        let d = vec2(d.0, d.1);
        draw_triangle(a, b, c, col);
        draw_triangle(a, c, d, col);
    }
}

pub fn draw(g: &Game) {
    // Skip entirely once we've flown clear of the field (keeps it a one-time sight).
    if (g.pos - vec3(0.0, g.pos.y, 0.0)).length() > 9000.0 {
        return;
    }

    let mut z = Z_NEAR;
    let mut i = 0;
    while z < Z_FAR {
        let z1 = z + SEG;
        // Asphalt slab (near edge -> far edge), only if it's in front of us.
        quad(
            proj(g, -HALF_W, z),
            proj(g, HALF_W, z),
            proj(g, HALF_W, z1),
            proj(g, -HALF_W, z1),
            if i % 2 == 0 { pal::ASPHALT } else { pal::ASPHALT_EDGE },
        );
        // Dashed centerline.
        if i % 2 == 0 {
            quad(
                proj(g, -3.0, z + SEG * 0.15),
                proj(g, 3.0, z + SEG * 0.15),
                proj(g, 3.0, z + SEG * 0.6),
                proj(g, -3.0, z + SEG * 0.6),
                pal::RWY_LINE,
            );
        }
        // Edge stripes.
        quad(proj(g, -HALF_W, z), proj(g, -HALF_W + 3.0, z), proj(g, -HALF_W + 3.0, z1), proj(g, -HALF_W, z1), pal::RWY_LINE);
        quad(proj(g, HALF_W - 3.0, z), proj(g, HALF_W, z), proj(g, HALF_W, z1), proj(g, HALF_W - 3.0, z1), pal::RWY_LINE);
        z = z1;
        i += 1;
    }

    // Threshold bars across the near end.
    for k in -3..=3 {
        let x = k as f32 * 10.0;
        quad(proj(g, x - 3.0, 10.0), proj(g, x + 3.0, 10.0), proj(g, x + 3.0, 60.0), proj(g, x - 3.0, 60.0), pal::RWY_LINE);
    }

    // Buildings alongside the strip: a tall control tower and a row of hangars.
    tower(g, vec3(95.0, GROUND_Y, 420.0));
    hangar(g, vec3(-95.0, GROUND_Y, 300.0));
    hangar(g, vec3(-98.0, GROUND_Y, 560.0));
    hangar(g, vec3(100.0, GROUND_Y, 760.0));
    // Fuel tanks.
    for z in [230.0f32, 270.0] {
        tank(g, vec3(-150.0, GROUND_Y, z));
    }

    // A few Soviet flags around the base itself — the entrance, the control
    // tower and the hangars — rather than lining the active runway (which would
    // be an obstruction). Still the first thing you see on the scramble.
    let light = crate::terrain::day_light(g.clock);
    flag_post(g, vec3(-26.0, GROUND_Y, 44.0), 20.0, 1, light); // entrance gate pair
    flag_post(g, vec3(26.0, GROUND_Y, 44.0), 20.0, 2, light);
    flag_post(g, vec3(78.0, GROUND_Y, 405.0), 26.0, 3, light); // flanking the tower
    flag_post(g, vec3(112.0, GROUND_Y, 405.0), 26.0, 4, light);
    flag_post(g, vec3(-114.0, GROUND_Y, 300.0), 18.0, 5, light); // by the hangars
    flag_post(g, vec3(-118.0, GROUND_Y, 560.0), 18.0, 6, light);
    flag_post(g, vec3(120.0, GROUND_Y, 760.0), 18.0, 7, light);

    // Severomorsk is under attack — US strikes walk across the field while Soviet
    // AAA throws flak and tracers up at them.
    draw_battle(g);
}

/// Deterministic 0..1 hash for staggering the battle effects.
fn bhash(a: f32, b: f32) -> f32 {
    let v = (a * 127.1 + b * 311.7).sin() * 43758.5;
    v - v.floor()
}

/// A chunky NES fireball/puff: nested fat-pixel discs, optionally translucent.
fn blocky_disc(x: f32, y: f32, r: f32, col: Color, a: f32) {
    if r < PX || a <= 0.01 {
        return;
    }
    let c = 4.0 * PX;
    let n = ((r / c).ceil() as i32).max(1);
    let col = Color::new(col.r, col.g, col.b, a.clamp(0.0, 1.0));
    for gy in -n..=n {
        for gx in -n..=n {
            if (gx * gx + gy * gy) as f32 <= (n * n) as f32 + 0.5 {
                draw_rectangle(x + gx as f32 * c - c * 0.5, y + gy as f32 * c - c * 0.5, c + 0.6, c + 0.6, col);
            }
        }
    }
}

/// One ground burst: a white flash, then a layered red/orange/yellow fireball
/// that blooms and fades over its window (p = 0..1).
fn fireball(sx: f32, sy: f32, rad: f32, p: f32) {
    let grow = (p * 1.8).min(1.0);
    let r = rad * (0.35 + 0.65 * grow);
    let cy = sy - r * 0.5; // sit the ball on the ground
    let fade = (1.0 - (p - 0.5).max(0.0) / 0.5).clamp(0.0, 1.0);
    if p < 0.16 {
        blocky_disc(sx, cy, r * 1.15, pal::RWY_LINE, 0.9); // flash
    }
    blocky_disc(sx, cy, r, pal::EXP_OUTER, fade);
    blocky_disc(sx, cy, r * 0.66, pal::EXP_MID, fade);
    if p < 0.7 {
        blocky_disc(sx, cy, r * 0.34, pal::EXP_CORE, fade);
    }
}

/// Smoke rising from a spent impact, in discrete stepped puffs.
fn smoke_column(sx: f32, by: f32, rad: f32, p: f32) {
    let steps = 5;
    for k in 0..steps {
        let f = k as f32 / steps as f32;
        let yy = by - rad * 0.5 - (f + p * 0.8) * rad * 2.4;
        let sz = rad * (0.6 + f * 0.6);
        let a = (1.0 - p) * (1.0 - f) * 0.55;
        let c = if k % 2 == 0 { pal::SMOKE_DARK } else { pal::SMOKE_LIGHT };
        draw_rectangle(sx - sz * 0.5, yy, sz + 0.6, sz + 0.6, Color::new(c.r, c.g, c.b, a));
    }
}

/// A flak airburst: a dark puff with a brief hot center, up in the sky.
fn flak(sx: f32, sy: f32, rad: f32, p: f32) {
    let r = rad * (0.4 + 0.6 * (p * 2.0).min(1.0));
    if p < 0.3 {
        blocky_disc(sx, sy, r * 0.55, pal::EXP_MID, (1.0 - p) * 0.9);
    }
    blocky_disc(sx, sy, r, pal::SMOKE_DARK, (1.0 - p) * 0.7);
}

fn draw_battle(g: &Game) {
    let t = get_time() as f32;

    // Ground strikes walking across the field.
    for i in 0..10 {
        let fi = i as f32;
        let period = 2.4 + bhash(fi, 1.0) * 3.2;
        let phase = bhash(fi, 2.0) * period;
        let local = ((t - phase) / period).rem_euclid(1.0);
        let cyc = ((t - phase) / period).floor();
        let x = (bhash(fi, cyc + 3.0) - 0.5) * 540.0;
        let z = 120.0 + bhash(fi, cyc + 7.0) * 1150.0;
        let base = vec3(x, GROUND_Y, z);
        if local < 0.3 {
            if let Some((bx, by, sr)) = width_at(base, g, 60.0) {
                fireball(bx, by, sr.max(3.0 * PX), local / 0.3);
            }
        } else if local < 0.9 {
            if let Some((bx, by, sr)) = width_at(base, g, 42.0) {
                smoke_column(bx, by, sr.max(2.0 * PX), (local - 0.3) / 0.6);
            }
        }
    }

    // Flak airbursts over the base.
    for i in 0..7 {
        let fi = i as f32;
        let period = 1.6 + bhash(fi, 11.0) * 2.2;
        let phase = bhash(fi, 12.0) * period;
        let local = ((t - phase) / period).rem_euclid(1.0);
        let cyc = ((t - phase) / period).floor();
        if local < 0.28 {
            let x = (bhash(fi, cyc + 5.0) - 0.5) * 760.0;
            let z = 200.0 + bhash(fi, cyc + 9.0) * 1500.0;
            let y = 420.0 + bhash(fi, cyc + 13.0) * 1000.0;
            if let Some((bx, by, sr)) = width_at(vec3(x, y, z), g, 24.0) {
                flak(bx, by, sr.max(2.0 * PX), local / 0.28);
            }
        }
    }

    // Soviet AAA tracers climbing from the field into the sky.
    for i in 0..4 {
        let fi = i as f32;
        let gx = (bhash(fi, 21.0) - 0.5) * 320.0;
        let gz = 220.0 + bhash(fi, 22.0) * 900.0;
        let ax = gx + (bhash(fi, 23.0) - 0.5) * 240.0;
        let ground = vec3(gx, GROUND_Y + 4.0, gz);
        let top = vec3(ax, 1500.0, gz);
        for s in 0..6 {
            let frac = (t * 0.9 + fi * 0.37 + s as f32 / 6.0).rem_euclid(1.0);
            let wp = ground + (top - ground) * frac;
            if let Some((sx, sy, _)) = project(wp - g.pos, g.yaw, g.pitch) {
                let col = if frac < 0.5 { pal::MUZZLE } else { pal::EMBER };
                draw_rectangle(sx - PX, sy - 1.5 * PX, 2.0 * PX, 3.0 * PX, col);
            }
        }
    }
}

/// Plant one flag on the ground and draw it with the shared terrain renderer.
fn flag_post(g: &Game, base: Vec3, height_m: f32, seed: u32, light: f32) {
    if let Some((bx, by, r)) = project(base - g.pos, g.yaw, g.pitch) {
        let h = height_m * (r / ENEMY_RADIUS);
        crate::terrain::draw_flag(bx, by, h, seed, light);
    }
}

/// Screen width (buffer px) of `meters` at a projected point of radius-scale `r`.
fn width_at(base: Vec3, g: &Game, meters: f32) -> Option<(f32, f32, f32)> {
    project(base - g.pos, g.yaw, g.pitch).map(|(bx, by, r)| (bx, by, r * meters / ENEMY_RADIUS))
}

fn box_billboard(g: &Game, base: Vec3, w: f32, h: f32, body: Color, roof: Color) -> Option<(f32, f32, f32, f32)> {
    let (bx, by, sw) = width_at(base, g, w)?;
    let (_tx, ty, _) = project((base + Vec3::Y * h) - g.pos, g.yaw, g.pitch)?;
    let top = ty.min(by);
    let sh = (by - top).max(2.0 * PX);
    draw_rectangle(bx - sw * 0.5, top, sw, sh, body);
    draw_rectangle(bx - sw * 0.5, top, sw, (sh * 0.18).max(PX), roof); // roof band
    Some((bx, top, sw, sh))
}

fn tower(g: &Game, base: Vec3) {
    if let Some((bx, top, sw, sh)) = box_billboard(g, base, 16.0, 58.0, pal::BLDG, pal::BLDG_DK) {
        // Glassed cab: a wider, lit block near the top.
        let cab_w = sw * 1.5;
        let cab_h = (sh * 0.22).max(2.0 * PX);
        draw_rectangle(bx - cab_w * 0.5, top, cab_w, cab_h, pal::BLDG_DK);
        draw_rectangle(bx - cab_w * 0.5 + PX, top + PX, cab_w - 2.0 * PX, (cab_h - 2.0 * PX).max(PX), pal::BLDG_LIT);
    }
}

fn hangar(g: &Game, base: Vec3) {
    if let Some((bx, top, sw, sh)) = box_billboard(g, base, 46.0, 24.0, pal::BLDG, pal::BLDG_DK) {
        // A big door and a couple windows.
        draw_rectangle(bx - sw * 0.22, top + sh * 0.35, sw * 0.44, sh * 0.6, pal::BLDG_DK);
        for k in 0..2 {
            let wx = bx - sw * 0.38 + k as f32 * sw * 0.76;
            draw_rectangle(wx, top + sh * 0.3, (sw * 0.08).max(PX), (sh * 0.18).max(PX), pal::BLDG_LIT);
        }
    }
}

fn tank(g: &Game, base: Vec3) {
    if let Some((bx, by, sw)) = width_at(base, g, 20.0) {
        if let Some((_, ty, _)) = project((base + Vec3::Y * 16.0) - g.pos, g.yaw, g.pitch) {
            let top = ty.min(by);
            let sh = (by - top).max(2.0 * PX);
            draw_rectangle(bx - sw * 0.5, top, sw, sh, pal::ICE_MID);
            draw_rectangle(bx - sw * 0.5, top, sw, (sh * 0.15).max(PX), pal::ICE_HI);
        }
    }
}
