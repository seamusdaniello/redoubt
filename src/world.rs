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

fn snapc(v: f32, cell: f32) -> f32 {
    (v / cell).floor() * cell
}

fn lc(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Sample the 4 sky keyframe bands at fraction f in [0,1] (top→horizon) with
/// linear interpolation, so the gradient can be drawn as many smooth rows.
fn band_at(bands: &[Color; 4], f: f32) -> Color {
    let p = (f.clamp(0.0, 1.0)) * 3.0;
    let i = (p.floor() as usize).min(2);
    lc(bands[i], bands[i + 1], p - i as f32)
}

pub fn draw_world(g: &Game) {
    let s = g.wx.tint_sky(sky::sample(g.clock));
    let m = RH; // generous margin for the rolled camera

    let horizon = (CY + g.pitch.tan() * FOCAL).clamp(-m, RH + m);

    // Sky: a finely banded atmospheric gradient (SKY_ROWS interpolated rows) so
    // the scattering reads smooth instead of four flat stripes — many more draws.
    let top = -m;
    let span = horizon - top;
    let rows = SKY_ROWS.max(4);
    for r in 0..rows {
        let f0 = r as f32 / rows as f32;
        let f1 = (r as f32 + 1.0) / rows as f32;
        let col = band_at(&s.bands, f0);
        draw_rectangle(
            -m,
            top + span * f0,
            RW + 2.0 * m,
            span * (f1 - f0) + 1.0,
            col,
        );
    }

    // Stars — a dense field (scaled by DETAIL), twinkling in discrete steps.
    if s.night > 0.06 {
        let a = ((s.night - 0.06) * 1.1).clamp(0.0, 0.9);
        let base_star = Color::new(0.95, 0.96, 1.0, a);
        let stars = (STAR_COUNT as f32 * DETAIL) as u32;
        let tw = (get_time() as f32 * 6.0).floor();
        for i in 0..stars {
            // Twinkle: a fraction blink out each discrete step.
            let star = if fract((i as f32 * 2.17 + tw).sin() * 613.0) > 0.85 {
                Color::new(base_star.r, base_star.g, base_star.b, a * 0.35)
            } else {
                base_star
            };
            let fx = fract((i as f32 * 12.9898).sin() * 43758.545);
            let fy = fract((i as f32 * 78.233).sin() * 12543.123);
            let x = -m + fx * (RW + 2.0 * m);
            let y = -m + fy * (horizon + m);
            if y < horizon - 4.0 * PX {
                draw_rectangle(x, y, PX, PX, star);
            }
        }
    }

    // Aurora borealis — big, chunky NES curtains of vertical rays, snapped to a
    // coarse grid (more pixelated), that breathe: mostly a subtle green glow, but
    // slow pulses swell it into dramatic tall curtains crowned in violet. Hard
    // flat color bands stepped on a ~2.5 fps clock, no smooth gradients.
    if s.night > 0.25 && g.wx.cloud < 0.7 {
        let cell = 6.0 * PX; // chunkier blocks = more pixelated
        let t = get_time() as f32;
        let frame = (t * 2.5).floor() as f32; // slower, discrete shimmer
                                              // Cloud cover veils it; a clear cold sky shows it best.
        let clear = (1.0 - g.wx.cloud / 0.7).clamp(0.0, 1.0);
        let night_str = ((s.night - 0.25) * 1.6).clamp(0.0, 1.0);
        // Breathing intensity: usually low (subtle), occasionally surging (drama).
        // Two slow out-of-phase waves multiply so big displays are rare and brief.
        let w1 = ((t * 0.09).sin() * 0.5 + 0.5).powf(2.2);
        let w2 = (t * 0.037 + 1.7).sin() * 0.5 + 0.5;
        let pulse = (0.18 + 0.95 * w1 * w2).min(1.0); // ~0.18 baseline .. 1.0 surge
        let strength = night_str * clear * pulse;
        // Three curtains at different depths; the back ones fainter and taller.
        for layer in 0..3u32 {
            let lf = layer as f32;
            let base = horizon * (0.22 + 0.07 * lf);
            let a = strength * (0.85 - 0.22 * lf) * 0.55; // lower base alpha = subtler
            let tip = Color::new(0.55, 1.0, 0.70, a * 0.9);
            let body = Color::new(0.26, 0.90, 0.48, a * 0.72);
            let foot = Color::new(0.13, 0.58, 0.40, a * 0.42);
            // Violet/magenta crown only shows on strong, tall rays (dramatic surges).
            let crown = Color::new(0.70, 0.45, 0.95, a * 0.8 * (pulse - 0.45).max(0.0) * 1.6);
            let cols = ((RW + 2.0 * m) / cell) as i32;
            for ci in 0..cols {
                let x = -m + ci as f32 * cell;
                let i = ci as f32 + lf * 53.0;
                // Stepped per-column activity so the curtain has ragged, moving gaps.
                let h1 = fract((i * 0.31 + frame * 0.13).sin() * 317.1);
                let h2 = fract((i * 0.11 - frame * 0.05).sin() * 911.7);
                let active = h1 * 0.68 + h2 * 0.32;
                // Higher threshold when subtle -> thinner, sparser curtain; surges fill in.
                if active < 0.5 - 0.3 * pulse {
                    continue;
                }
                let drift = ((i * 0.4 + frame * 0.5).sin() * 3.0).round() * cell;
                let top = base + drift;
                // Rays stretch much taller during a surge — the drama.
                let h = snapc((14.0 + active * (34.0 + 90.0 * pulse)) * PX, cell).max(cell);
                let tip_h = cell;
                let body_h = snapc(h * 0.5, cell).max(cell);
                // Violet crown cell above the bright tip on the tallest surging rays.
                if crown.a > 0.02 && active > 0.72 {
                    draw_rectangle(x, top - cell, cell + 0.6, cell + 0.6, crown);
                }
                draw_rectangle(x, top, cell + 0.6, tip_h + 0.6, tip);
                draw_rectangle(x, top + tip_h, cell + 0.6, body_h + 0.6, body);
                draw_rectangle(
                    x,
                    top + tip_h + body_h,
                    cell + 0.6,
                    (h - tip_h - body_h).max(cell) + 0.6,
                    foot,
                );
            }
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
        draw_rectangle(
            sx - sz * 0.9,
            sy - sz * 0.9,
            sz * 1.8,
            sz * 1.8,
            Color::new(s.sun.r, s.sun.g, s.sun.b, 0.18),
        );
        draw_rectangle(sx - sz * 0.5, sy - sz * 0.5, sz, sz, s.sun);
        // Lens flare: faint discs strung from the sun toward screen center.
        if se > 0.05 {
            for i in 1..5 {
                let f = i as f32 / 5.0;
                let fxp = sx + (CX - sx) * f;
                let fyp = sy + (CY - sy) * f;
                let fsz = (3.0 + i as f32 * 1.5) * PX;
                draw_rectangle(
                    fxp - fsz * 0.5,
                    fyp - fsz * 0.5,
                    fsz,
                    fsz,
                    Color::new(s.sun.r, s.sun.g, s.sun.b, 0.10),
                );
            }
        }
    }
    let me_ = sky::moon_elev(g.clock);
    let moon_a = ((s.night - 0.1) * 1.3).clamp(0.0, 1.0);
    if me_ > -0.25 && moon_a > 0.02 {
        let mx = CX + drift * 0.4;
        let my = horizon - me_ * MOON_ARC * PX;
        let mz = 16.0 * PX;
        draw_rectangle(
            mx - mz * 0.5,
            my - mz * 0.5,
            mz,
            mz,
            Color::new(0.86, 0.88, 0.95, moon_a),
        );
        draw_rectangle(
            mx + 1.0 * PX,
            my - 3.0 * PX,
            6.0 * PX,
            6.0 * PX,
            Color::new(0.0, 0.0, 0.0, 0.16 * moon_a),
        );
    }

    // Snow ground (occludes the below-horizon sun/moon), then the horizon line.
    draw_rectangle(-m, horizon, RW + 2.0 * m, (RH + m) - horizon, s.snow_hi);
    let lo = horizon + ((RH + m) - horizon) * 0.5;
    draw_rectangle(-m, lo, RW + 2.0 * m, (RH + m) - lo, s.snow_lo);
    // Sea swell and wind-driven surface drift (heavy per-cell passes).
    draw_sea_swell(g, &s, horizon, m);
    draw_ground_drift(g, horizon, m);
    draw_rectangle(-m, horizon - PX, RW + 2.0 * m, 2.0 * PX, s.horizon);

    // Fair-weather clouds (fade out as a solid overcast deck takes over).
    let scattered = (1.0 - g.wx.cloud / 0.9).clamp(0.0, 1.0);
    if scattered > 0.05 {
        for (ox, up, w, h) in [
            (-90.0f32, 40.0f32, 34.0f32, 8.0f32),
            (70.0, 64.0, 26.0, 6.0),
            (10.0, 30.0, 20.0, 6.0),
        ] {
            let x = CX + ox * PX + drift;
            let c = Color::new(s.cloud.r, s.cloud.g, s.cloud.b, s.cloud.a * scattered);
            draw_rectangle(x, (horizon - up * PX).max(-m), w * PX, h * PX, c);
        }
    }
    // Overcast / snow deck: a solid grey stratus ceiling filling the sky down to a
    // ragged, drifting underside that hangs a little above the horizon — lower and
    // more opaque as cover increases. (Replaces the old floating grey bars.)
    if g.wx.cloud > 0.45 {
        let cov = ((g.wx.cloud - 0.45) / 0.55).clamp(0.0, 1.0);
        // Underside sits above the horizon, pressing lower as the cover thickens.
        let deck_bottom = horizon - (34.0 - 24.0 * cov) * PX;
        let base = Color::new(0.52, 0.55, 0.61, (0.45 + 0.5 * cov).min(0.96));
        // Solid ceiling filling everything above the underside.
        draw_rectangle(-m, -m, RW + 2.0 * m, (deck_bottom + m).max(0.0), base);
        // Lumpy stratus underbelly: chunky cells hanging below the ceiling and
        // drifting on the wind, so the edge scallops like cloud instead of a line.
        let lumps = 22;
        for i in 0..lumps {
            let fi = i as f32;
            let fx = fract((fi * 29.7).sin() * 6131.0);
            let x = (-m + fx * (RW + 2.0 * m) + drift * 0.5).rem_euclid(RW + 2.0 * m) - m;
            let w = (10.0 + 14.0 * fract((fi * 13.3).cos() * 211.0)) * PX;
            let hang = (2.0 + (6.0 + 8.0 * cov) * fract((fi * 7.1).sin() * 97.0)) * PX;
            draw_rectangle(
                x,
                deck_bottom,
                w,
                hang,
                Color::new(base.r * 0.90, base.g * 0.90, base.b * 0.95, base.a),
            );
        }
        // Soft haze fading from the underside down toward the horizon, so the deck
        // melts into the distance rather than ending on a hard edge.
        for r in 0..5 {
            let rf = r as f32 / 5.0;
            let y = deck_bottom + rf * 14.0 * PX;
            let a = base.a * 0.4 * (1.0 - rf);
            draw_rectangle(
                -m,
                y,
                RW + 2.0 * m,
                14.0 * PX / 5.0 + 1.0,
                Color::new(base.r, base.g, base.b, a),
            );
        }
    }

    // Snowfall: intensity and streak angle come from the weather. Clear skies get
    // nothing; a blizzard gets a dense, near-horizontal sheet driven by the wind.
    let t = get_time() as f32;
    let snow = g.wx.snow;
    if snow > 0.02 {
        let count = (30.0 + 230.0 * snow) as u32;
        let wind = g.wx.wind_now();
        let drift_px = 20.0 + 120.0 * wind; // lateral speed grows with wind
        let a = (0.35 + 0.5 * snow).min(0.9);
        let flake = Color::new(0.95, 0.97, 1.0, a);
        let span = RH + 2.0 * m;
        for i in 0..count {
            let fx = fract((i as f32 * 41.17).sin() * 7919.0);
            let fz = (i % 4) as f32; // depth layer -> speed
            let fall = 60.0 + fz * 55.0 + 120.0 * snow;
            let y = ((t * fall + i as f32 * 53.0) % span) - m;
            let x = (-m + fx * (RW + 2.0 * m) + t * (drift_px + fz * 20.0))
                .rem_euclid(RW + 2.0 * m)
                - m;
            // Harder wind shears the flake into a longer, slanted streak.
            let len = (2.0 + fz + 3.0 * snow) * PX;
            let lean = (wind * 4.0 * PX).min(len);
            draw_rectangle(x, y, PX, len, flake);
            if wind > 0.3 {
                // A trailing streak to one side sells the wind shear.
                draw_rectangle(x + lean * 0.5, y + len * 0.5, PX, PX, flake);
            }
        }
    }

    // Diamond dust: tiny ice crystals glittering in clear, cold sunlight.
    let dust = g.wx.diamond_dust(g.clock);
    if dust > 0.05 {
        let frame = (t * 8.0).floor();
        for i in 0..40u32 {
            if fract((i as f32 * 7.3 + frame).sin() * 9311.0) > dust {
                continue;
            }
            let x = -m + fract((i as f32 * 12.9).sin() * 4733.0) * (RW + 2.0 * m);
            let y = horizon + fract((i as f32 * 5.1).sin() * 1877.0) * ((RH + m) - horizon);
            draw_rectangle(x, y, PX, PX, Color::new(1.0, 1.0, 1.0, 0.8 * dust));
        }
    }
}

/// A fog/whiteout veil drawn over the finished world (after terrain and enemies)
/// so distance greys out and heavy weather genuinely obscures the fight. Called
/// from the world pass in `main.rs`, before the cockpit is laid over the top.
pub fn draw_weather_veil(g: &Game) {
    let m = RH;
    let s = sky::sample(g.clock);
    // Distance haze: a flat wash tinted to the horizon, strongest low where the
    // air column is thickest.
    let fog = g.wx.fog;
    if fog > 0.02 {
        let veil = Color::new(
            s.horizon.r * 0.6 + 0.4,
            s.horizon.g * 0.6 + 0.4,
            s.horizon.b * 0.6 + 0.4,
            fog * 0.85,
        );
        draw_rectangle(-m, -m, RW + 2.0 * m, RH + 2.0 * m, veil);
    }
    // Whiteout: a snowy overcast over the white deck erases the horizon entirely.
    let white = g.wx.whiteout();
    if white > 0.35 {
        let a = ((white - 0.35) / 0.65).clamp(0.0, 1.0) * 0.6;
        draw_rectangle(
            -m,
            -m,
            RW + 2.0 * m,
            RH + 2.0 * m,
            Color::new(0.90, 0.92, 0.95, a),
        );
    }
}

/// Animated sea swell shimmering over the surface: a perspective grid of cells
/// (WAVE_CELLS × rows, scaled by DETAIL) whose crests scroll with the wind and
/// break into whitecaps when it blows. A deliberately heavy per-cell pass.
fn draw_sea_swell(g: &Game, s: &sky::Sky, horizon: f32, m: f32) {
    let t = get_time() as f32;
    let cols = ((WAVE_CELLS as f32 * DETAIL) as i32).max(8);
    let rows = 22;
    let bottom = RH + m;
    let wind = g.wx.wind_now();
    let cw = (RW + 2.0 * m) / cols as f32;
    // Blend the swell toward the current snow/ice tone so it reads as sea sheen.
    let sea = lc(s.snow_lo, Color::new(0.10, 0.22, 0.32, 1.0), 0.5);
    for ry in 0..rows {
        let f0 = ry as f32 / rows as f32;
        let f1 = (ry as f32 + 1.0) / rows as f32;
        // Perspective: rows bunch near the horizon, stretch toward the bottom.
        let y0 = horizon + (bottom - horizon) * (f0 * f0);
        let y1 = horizon + (bottom - horizon) * (f1 * f1);
        let depth = f0;
        for cx in 0..cols {
            let x = -m + cx as f32 * cw;
            let ph = (x * 0.06 + depth * 3.0 + t * (0.6 + wind * 2.2)).sin()
                + (x * 0.021 - t * 0.8).sin() * 0.5;
            if ph > 1.15 && wind > 0.22 {
                // Whitecap crest.
                let a = (0.25 + 0.4 * wind) * (0.4 + depth);
                draw_rectangle(
                    x,
                    y0,
                    cw + 0.6,
                    (y1 - y0) + 0.6,
                    Color::new(0.92, 0.96, 1.0, a.min(0.7)),
                );
            } else {
                let a = (0.05 + 0.12 * depth) * (0.6 + 0.4 * (ph.abs()));
                draw_rectangle(
                    x,
                    y0,
                    cw + 0.6,
                    (y1 - y0) + 0.6,
                    Color::new(sea.r, sea.g, sea.b, a),
                );
            }
        }
    }
}

/// Blowing snow and sastrugi: streaks of spindrift racing across the deck, denser
/// and faster the harder the wind blows (a ground blizzard). Scaled by DETAIL.
fn draw_ground_drift(g: &Game, horizon: f32, m: f32) {
    let t = get_time() as f32;
    let n = (GROUND_DRIFT as f32 * DETAIL) as u32;
    let wind = g.wx.wind_now();
    let drift_speed = 40.0 + 280.0 * wind;
    let bottom = RH + m;
    let band = bottom - horizon;
    let col = Color::new(0.96, 0.98, 1.0, 0.14 + 0.28 * wind);
    for i in 0..n {
        let fi = i as f32;
        let depth = fract((fi * 1.7).sin() * 51.0);
        let y = horizon + band * (0.08 + 0.92 * depth * depth);
        let speed = drift_speed * (0.4 + depth);
        let x = (-m + fract((fi * 12.9).sin() * 4733.0) * (RW + 2.0 * m) + t * speed)
            .rem_euclid(RW + 2.0 * m)
            - m;
        let len = (2.0 + depth * 7.0) * PX;
        draw_rectangle(x, y, len, PX, col);
    }
}
