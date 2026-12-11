//! Enemy pixel-art sprites, drawn from the correct angle.
//!
//! An enemy is drawn with a sprite chosen by its *aspect* to you — the angle
//! between the jet's heading and your line of sight. Flying at you shows the
//! FRONT; crossing shows the SIDE; fleeing shows the REAR; above/below shows TOP
//! or BOTTOM; with 3/4 QUARTER views in between. Left/right is handled by
//! mirroring, so we only store one side.
//!
//! EDIT THE ART HERE. Each view is a grid of characters; every row in a grid must
//! be the same width. `sprite_color` maps characters to colors. These are rough
//! placeholders of an F-84 — redraw each in tools/sprite-editor.html and swap it
//! in. `K`/`M`/`L` = dark/mid/light metal, `C` = canopy, `E` = exhaust glow,
//! `I` = insignia, `.` = transparent.

use crate::config::{ENEMY_HP, ENEMY_RADIUS, MISSILE_RANGE, PX};
use crate::enemy::{forward, project};
use crate::game::Game;
use crate::palette as pal;
use macroquad::prelude::*;

// ---- View grids (placeholders — redraw in the editor) ----------------------

#[rustfmt::skip]
pub const TOP: [&str; 17] = [
    "......KMMK......", "......MLLM......", "......MCCM......", "......MLLM......",
    "......MLLM......", "......MLLM......", "MLLLLLLLLLLLLLLM", "MLLLLLLLLLLLLLLM",
    "......MLLM......", "......MLLM......", "......MLLM......", "......MLLM......",
    ".....MMLLMM.....", "...MMLLLLLLMM...", "...MMLLLLLLMM...", "......MLLM......",
    "......MKKM......",
];

#[rustfmt::skip]
pub const BOTTOM: [&str; 17] = [
    "......KMMK......", "......MMMM......", "......MMMM......", "......MMMM......",
    "......MMMM......", "......MMMM......", "MMMLLLLLLLLLLMMM", "MMMLLLLLLLLLLMMM",
    "......MMMM......", "......KMMK......", "......MMMM......", "......MMMM......",
    ".....MMMMMM.....", "...MMMMMMMMMM...", "...MMMMMMMMMM...", "......MMMM......",
    "......MKKM......",
];

#[rustfmt::skip]
pub const FRONT: [&str; 10] = [
    ".......KK.......", ".......MM.......", "......MLLM......", "LLLLLLLLLLLLLLLL",
    "LLLLLLLLLLLLLLLL", "......MLLM......", ".....KMLLMK.....", ".....KCCCCK.....",
    ".....KKKKKK.....", "......KKKK......",
];

#[rustfmt::skip]
pub const REAR: [&str; 10] = [
    ".......KK.......", ".......MM.......", "......MLLM......", "MMLLLLLLLLLLLLMM",
    "MMLLLLLLLLLLLLMM", "......MLLM......", ".....MKEEKM.....", ".....KEEEEK.....",
    ".....KKEEKK.....", "......KKKK......",
];

#[rustfmt::skip]
pub const SIDE: [&str; 7] = [
    "..KMM...........", "..MMMM..........", ".MMLLLLLLLLLLMK.", ".MLLCCLLLLLLLMK.",
    ".MMLLLLLLLLLLMK.", "..MMM....MMM....", "...M........M...",
];

#[rustfmt::skip]
pub const QUARTER: [&str; 9] = [
    ".....KMM........", "....MMLLM.......", "...MMLLLLLM.....", "..MMLLCCLLLM....",
    ".MMLLLLLLLLLM...", "MMLLLLLLLLLLLM..", ".MMMLLLLMMLLM...", "...MMM....MM....",
    ".....K..........",
];

/// Map a sprite character to a color. `.` is transparent.
pub fn sprite_color(ch: char) -> Option<Color> {
    match ch {
        'K' => Some(pal::JET_DARK),
        'M' => Some(pal::JET_MID),
        'L' => Some(pal::JET_LIGHT),
        'C' => Some(pal::CANOPY),
        'I' => Some(pal::INSIGNIA),
        'E' => Some(pal::EXP_OUTER),
        _ => None,
    }
}

/// Elevation (radians) above/below which we show the top or bottom view.
const EL_THRESHOLD: f32 = 0.6;

/// Choose the view grid and whether to mirror it, from the aspect angles.
/// `az`: azimuth (0 = nose-on/front, ±pi = tail-on/rear, ±pi/2 = side).
/// `el`: elevation (+ = we're above the jet → top, - = below → bottom).
fn pick_view(az: f32, el: f32) -> (&'static [&'static str], bool) {
    if el.abs() > EL_THRESHOLD {
        return (if el > 0.0 { &TOP } else { &BOTTOM }, false);
    }
    let flip = az < 0.0;
    let deg = az.abs().to_degrees();
    let grid: &[&str] = if deg < 25.0 {
        &FRONT
    } else if deg < 65.0 {
        &QUARTER
    } else if deg < 115.0 {
        &SIDE
    } else if deg < 155.0 {
        &QUARTER // rear-quarter reuses the quarter view for now
    } else {
        &REAR
    };
    (grid, flip)
}

/// Draw a character-grid sprite centered at (x, y); one cell is `cell` pixels.
/// `flip` mirrors it horizontally. Rows in a grid must be equal width.
pub fn draw_sprite(rows: &[&str], x: f32, y: f32, cell: f32, flip: bool) {
    let cols = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let ox = x - cols as f32 * cell * 0.5;
    let oy = y - rows.len() as f32 * cell * 0.5;
    for (ry, line) in rows.iter().enumerate() {
        for (cx, ch) in line.chars().enumerate() {
            if let Some(c) = sprite_color(ch) {
                let col = if flip { cols - 1 - cx } else { cx };
                draw_rectangle(
                    ox + col as f32 * cell,
                    oy + ry as f32 * cell,
                    cell + 0.6,
                    cell + 0.6,
                    c,
                );
            }
        }
    }
}

/// Stepped flat explosion rings + flying debris — very NES.
pub fn draw_explosion(x: f32, y: f32, r: f32, t: f32) {
    let f = (t / 0.6).clamp(0.0, 1.0);
    let s = r * (1.0 + f * 2.5);
    if f < 0.8 {
        draw_rectangle(x - s, y - s, s * 2.0, s * 2.0, pal::EXP_OUTER);
    }
    if f < 0.6 {
        draw_rectangle(x - s * 0.6, y - s * 0.6, s * 1.2, s * 1.2, pal::EXP_MID);
    }
    if f < 0.35 {
        draw_rectangle(x - s * 0.3, y - s * 0.3, s * 0.6, s * 0.6, pal::EXP_CORE);
    }
    // Tumbling debris thrown outward.
    for k in 0..8u32 {
        let a = k as f32 * 0.785;
        let dd = r * (0.6 + f * 3.0);
        let col = if k % 2 == 0 {
            pal::EXP_OUTER
        } else {
            pal::JET_DARK
        };
        draw_rectangle(
            x + a.cos() * dd - PX,
            y + a.sin() * dd + f * r - PX,
            2.0 * PX,
            2.0 * PX,
            col,
        );
    }
}

/// Oily smoke trailing a damaged jet.
fn draw_enemy_smoke(g: &Game, pos: Vec3, fwd: Vec3, sev: f32) {
    let t = get_time() as f32;
    for k in 0..5u32 {
        let ph = (t * 2.0 + k as f32 * 0.6).rem_euclid(1.0);
        let back = (k as f32 + ph) * 11.0;
        let wp = pos - fwd * back + Vec3::Y * (back * 0.12);
        if let Some((px, py, pr)) = project(wp - g.pos, g.yaw, g.pitch) {
            let s = (pr * 2.0 / ENEMY_RADIUS * (1.0 + k as f32 * 0.3)).max(PX);
            let a = (1.0 - k as f32 / 5.0) * 0.4 * sev;
            let c = if k % 2 == 0 {
                pal::SMOKE_DARK
            } else {
                pal::SMOKE_LIGHT
            };
            draw_rectangle(
                px - s * 0.5,
                py - s * 0.5,
                s,
                s,
                Color::new(c.r, c.g, c.b, a),
            );
        }
    }
}

/// Draw every enemy far-to-near with its correct view, plus muzzle flash, hit
/// sparks, a damage smoke trail, and a health bar once hit.
pub fn draw_enemies(g: &Game) {
    let mut order: Vec<(f32, usize)> = g
        .enemies
        .iter()
        .enumerate()
        .map(|(i, e)| ((e.pos - g.pos).length(), i))
        .collect();
    order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

    let night = crate::sky::sample(g.clock).night;

    for (_d, i) in order {
        let e = &g.enemies[i];
        let (sx, sy, r) = match project(e.pos - g.pos, g.yaw, g.pitch) {
            Some(p) => p,
            None => continue,
        };

        if let Some(t) = e.exploding {
            draw_explosion(sx, sy, r.max(4.0 * PX), t);
            continue;
        }
        if r < 2.5 {
            draw_rectangle(sx - PX, sy - PX, 2.0 * PX, 2.0 * PX, pal::JET_DARK);
            continue;
        }

        let fwd = e.heading();

        // Trailing smoke if it's wounded (drawn behind the jet).
        if e.hp < ENEMY_HP {
            draw_enemy_smoke(g, e.pos, fwd, 1.0 - e.hp / ENEMY_HP);
        }

        // Aspect-correct sprite.
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(fwd).normalize_or_zero();
        let v = (g.pos - e.pos).normalize_or_zero();
        let az = v.dot(right).atan2(v.dot(fwd));
        let el = v.dot(up).clamp(-1.0, 1.0).asin();
        let (grid, flip) = pick_view(az, el);
        let max_dim = grid.len().max(grid[0].chars().count()) as f32;
        let cell = (r * 2.6 / max_dim).max(1.0);
        draw_sprite(grid, sx, sy, cell, flip);

        // Blinking red/green wingtip navigation lights after dark.
        if night > 0.3 {
            let a = (night.min(1.0))
                * if (get_time() * 1.5) as i32 % 2 == 0 {
                    1.0
                } else {
                    0.25
                };
            let off = (max_dim * cell * 0.5).max(4.0 * PX);
            let ls = 1.4 * PX;
            draw_rectangle(sx - off, sy, ls, ls, Color::new(1.0, 0.2, 0.2, a)); // port = red
            draw_rectangle(sx + off - ls, sy, ls, ls, Color::new(0.2, 1.0, 0.3, a));
            // stbd = green
        }

        // Muzzle flash when it shoots.
        if e.flash > 0.0 {
            draw_rectangle(
                sx - 2.0 * PX,
                sy - 2.0 * PX,
                4.0 * PX,
                4.0 * PX,
                pal::MUZZLE,
            );
        }
        // Sparks when your rounds strike it.
        if e.spark > 0.0 {
            let rr = cell * 4.0;
            for k in 0..5u32 {
                let a = k as f32 * 1.3;
                draw_rectangle(
                    sx + a.cos() * rr,
                    sy + a.sin() * rr,
                    1.5 * PX,
                    1.5 * PX,
                    pal::EXP_CORE,
                );
            }
        }

        // Health bar once hit.
        if e.hp < ENEMY_HP {
            let sprite_h = grid.len() as f32 * cell;
            let bw = (max_dim * cell * 0.8).max(14.0 * PX);
            let by = sy - sprite_h * 0.5 - 6.0 * PX;
            let frac = (e.hp / ENEMY_HP).clamp(0.0, 1.0);
            draw_rectangle(sx - bw * 0.5, by, bw, 2.5 * PX, pal::HULL_BAD);
            draw_rectangle(sx - bw * 0.5, by, bw * frac, 2.5 * PX, pal::HULL_GOOD);
        }
    }
}

/// A target-tracking reticle: corner brackets that lock onto the nearest enemy
/// ahead. Dim while you have no missile loaded (a passive track box); a solid,
/// pulsing bracket with "LOCK" once a missile is ready to fire at it.
pub fn draw_lock(g: &Game) {
    if g.over {
        return;
    }
    let fwd = forward(g.yaw, g.pitch);
    // Nearest alive enemy ahead and in range — mirrors game::lock_target.
    let mut best: Option<(f32, usize)> = None;
    for (i, e) in g.enemies.iter().enumerate() {
        if e.exploding.is_some() {
            continue;
        }
        let rel = e.pos - g.pos;
        let dist = rel.length();
        if dist > MISSILE_RANGE {
            continue;
        }
        if rel.normalize_or_zero().dot(fwd) < 0.3 {
            continue;
        }
        if best.is_none_or(|(d, _)| dist < d) {
            best = Some((dist, i));
        }
    }
    let (_dist, i) = match best {
        Some(v) => v,
        None => return,
    };
    let (sx, sy, r) = match project(g.enemies[i].pos - g.pos, g.yaw, g.pitch) {
        Some(p) => p,
        None => return,
    };

    let armed = g.ammo_missiles > 0;
    let s = (r + 6.0 * PX).max(9.0 * PX); // half-size of the box
    let len = s * 0.5; // bracket arm length
    let col = if armed { pal::RETICLE } else { pal::HUD_DIM };
    let th = if armed { PX } else { PX * 0.8 };
    // Four corner brackets.
    for &(cx, cy) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let x = sx + cx * s;
        let y = sy + cy * s;
        draw_line(x, y, x - cx * len, y, th, col);
        draw_line(x, y, x, y - cy * len, th, col);
    }
    if armed {
        // Pulsing center tick + label when we can actually shoot it.
        if (get_time() * 6.0) as i32 % 2 == 0 {
            draw_rectangle(sx - PX, sy - PX, 2.0 * PX, 2.0 * PX, pal::RETICLE);
        }
        draw_text("LOCK", sx - s, sy + s + 8.0 * PX, 8.0 * PX, pal::RETICLE);
    }
}

/// Draw your missiles streaking out toward their target, with a smoke trail.
pub fn draw_missiles(g: &Game) {
    for m in &g.missiles {
        let rel = m.pos - g.pos;
        if let Some((sx, sy, r)) = project(rel, g.yaw, g.pitch) {
            let size = (r * 2.2 / ENEMY_RADIUS).max(PX);
            let tail = m.pos - m.vel * 0.05 - g.pos;
            if let Some((tx, ty, _)) = project(tail, g.yaw, g.pitch) {
                draw_line(tx, ty, sx, sy, size, pal::SMOKE_LIGHT);
            }
            draw_rectangle(sx - size, sy - size, size * 2.0, size * 2.0, pal::EXP_MID);
            draw_rectangle(sx - size * 0.5, sy - size * 0.5, size, size, pal::EXP_CORE);
        }
    }
}

/// Draw enemy tracers coming at you, growing as they approach.
pub fn draw_bullets(g: &Game) {
    for b in &g.bullets {
        let rel = b.pos - g.pos;
        if let Some((sx, sy, r)) = project(rel, g.yaw, g.pitch) {
            let size = (r * 1.6 / ENEMY_RADIUS).max(PX);
            // Short tracer tail toward where it came from.
            let tail = b.pos - b.vel * 0.025 - g.pos;
            if let Some((tx, ty, _)) = project(tail, g.yaw, g.pitch) {
                draw_line(tx, ty, sx, sy, size, pal::MUZZLE);
            }
            draw_rectangle(sx - size, sy - size, size * 2.0, size * 2.0, pal::EXP_CORE);
        }
    }
}
