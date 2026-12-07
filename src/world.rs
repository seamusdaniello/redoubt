//! The world seen through the canopy: time-of-day sky, Arctic snow, sun/moon on
//! smooth arcs, stars and clouds. Flat-shaded, resolution-independent, drawn
//! oversized so a rolled camera never reveals black corners.

use crate::config::*;
use crate::game::Game;
use crate::sky;
use macroquad::prelude::*;

const SUN_ARC: f32 = 95.0; // peak sun height above the horizon (NES px)
const MOON_ARC: f32 = 85.0;

fn fract(v: f32) -> f32 {
    v - v.floor()
}

pub fn draw_world(g: &Game) {
    let s = sky::sample(g.clock);
    let m = RH; // generous margin for the rolled camera

    let horizon = (CY + g.pitch.tan() * FOCAL).clamp(-m, RH + m);

    // Sky bands.
    let top = -m;
    let span = horizon - top;
    let n = s.bands.len() as f32;
    for (i, c) in s.bands.iter().enumerate() {
        let y0 = top + span * (i as f32) / n;
        let y1 = top + span * (i as f32 + 1.0) / n;
        draw_rectangle(-m, y0, RW + 2.0 * m, y1 - y0 + 1.0, *c);
    }

    // Stars.
    if s.night > 0.06 {
        let a = ((s.night - 0.06) * 1.1).clamp(0.0, 0.9);
        let star = Color::new(0.95, 0.96, 1.0, a);
        for i in 0..150u32 {
            let fx = fract((i as f32 * 12.9898).sin() * 43758.545);
            let fy = fract((i as f32 * 78.233).sin() * 12543.123);
            let x = -m + fx * (RW + 2.0 * m);
            let y = -m + fy * (horizon + m);
            if y < horizon - 4.0 * PX {
                draw_rectangle(x, y, PX, PX, star);
            }
        }
    }

    // Aurora borealis — shimmering green curtains high in the night sky.
    if s.night > 0.25 {
        let t = get_time() as f32;
        let base = horizon * 0.35;
        let strength = ((s.night - 0.25) * 1.6).clamp(0.0, 0.6);
        let step = 6.0 * PX;
        let mut x = -m;
        while x < RW + m {
            let wave = ((x * 0.03) + t * 0.6).sin() + ((x * 0.07) - t * 0.9).sin() * 0.5;
            let top = base + wave * 18.0 * PX;
            let h = (40.0 + ((x * 0.05) + t * 1.3).sin() * 22.0) * PX;
            let a = strength * (0.22 + 0.2 * wave.abs());
            draw_rectangle(x, top, step + 1.0, h, Color::new(0.25, 0.85, 0.45, a * 0.5));
            draw_rectangle(x, top, step + 1.0, h * 0.4, Color::new(0.45, 0.95, 0.6, a * 0.35));
            x += step;
        }
    }

    // Sun and moon — drawn BEFORE the ground so the horizon occludes them as they
    // rise or set. Both slide a little with heading so turning reads.
    let drift = -g.yaw * FOCAL * 0.15;
    let se = sky::sun_elev(g.clock);
    if se > -0.35 {
        let sx = CX + drift * 0.6;
        let sy = horizon - se * SUN_ARC * PX;
        let sz = 22.0 * PX;
        // soft glow then disc
        draw_rectangle(sx - sz * 0.9, sy - sz * 0.9, sz * 1.8, sz * 1.8, Color::new(s.sun.r, s.sun.g, s.sun.b, 0.18));
        draw_rectangle(sx - sz * 0.5, sy - sz * 0.5, sz, sz, s.sun);
        // Lens flare: faint discs strung from the sun toward screen center.
        if se > 0.05 {
            for i in 1..5 {
                let f = i as f32 / 5.0;
                let fxp = sx + (CX - sx) * f;
                let fyp = sy + (CY - sy) * f;
                let fsz = (3.0 + i as f32 * 1.5) * PX;
                draw_rectangle(fxp - fsz * 0.5, fyp - fsz * 0.5, fsz, fsz, Color::new(s.sun.r, s.sun.g, s.sun.b, 0.10));
            }
        }
    }
    let me_ = sky::moon_elev(g.clock);
    let moon_a = ((s.night - 0.1) * 1.3).clamp(0.0, 1.0);
    if me_ > -0.25 && moon_a > 0.02 {
        let mx = CX + drift * 0.4;
        let my = horizon - me_ * MOON_ARC * PX;
        let mz = 16.0 * PX;
        draw_rectangle(mx - mz * 0.5, my - mz * 0.5, mz, mz, Color::new(0.86, 0.88, 0.95, moon_a));
        draw_rectangle(mx + 1.0 * PX, my - 3.0 * PX, 6.0 * PX, 6.0 * PX, Color::new(0.0, 0.0, 0.0, 0.16 * moon_a));
    }

    // Snow ground (occludes the below-horizon sun/moon), then the horizon line.
    draw_rectangle(-m, horizon, RW + 2.0 * m, (RH + m) - horizon, s.snow_hi);
    let lo = horizon + ((RH + m) - horizon) * 0.5;
    draw_rectangle(-m, lo, RW + 2.0 * m, (RH + m) - lo, s.snow_lo);
    draw_rectangle(-m, horizon - PX, RW + 2.0 * m, 2.0 * PX, s.horizon);

    // Clouds.
    for (ox, up, w, h) in [(-90.0f32, 40.0f32, 34.0f32, 8.0f32), (70.0, 64.0, 26.0, 6.0), (10.0, 30.0, 20.0, 6.0)] {
        let x = CX + ox * PX + drift;
        draw_rectangle(x, (horizon - up * PX).max(-m), w * PX, h * PX, s.cloud);
    }

    // Drifting snow flurries streaking across the view (wind from the left).
    let t = get_time() as f32;
    let flake = Color::new(0.95, 0.97, 1.0, 0.55);
    let span = RH + 2.0 * m;
    for i in 0..80u32 {
        let fx = fract((i as f32 * 41.17).sin() * 7919.0);
        let fz = (i % 4) as f32; // depth layer -> speed
        let speed = 60.0 + fz * 55.0;
        let y = ((t * speed + i as f32 * 53.0) % span) - m;
        let x = (-m + fx * (RW + 2.0 * m) + t * (30.0 + fz * 20.0)).rem_euclid(RW + 2.0 * m) - m;
        let len = (2.0 + fz) * PX;
        draw_rectangle(x, y, PX, len, flake);
    }
}
