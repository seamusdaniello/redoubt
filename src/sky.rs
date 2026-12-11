//! Time-of-day lighting. A clock in [0,1) (one 24h cycle) samples keyframes for
//! the flat sky/ground colors, and continuous arcs place the sun and moon so
//! they rise and set smoothly (and from *behind* the horizon).
//!
//! EDIT THE LOOK HERE: tweak the KEYFRAMES; the game interpolates between them.

use crate::palette::rgb;
use macroquad::prelude::Color;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy)]
pub struct Sky {
    pub bands: [Color; 4], // sky, top -> horizon
    pub snow_hi: Color,
    pub snow_lo: Color,
    pub horizon: Color,
    pub sun: Color,
    pub cloud: Color,
    pub night: f32, // 0 = full day, 1 = deep night (stars + moon)
}

#[rustfmt::skip]
const KEYFRAMES: [(f32, Sky); 7] = [
    (0.00, Sky { // midnight
        bands: [rgb(6, 8, 20), rgb(10, 14, 34), rgb(16, 22, 50), rgb(26, 34, 66)],
        snow_hi: rgb(40, 46, 70), snow_lo: rgb(24, 30, 52), horizon: rgb(50, 60, 92),
        sun: rgb(255, 240, 180), cloud: rgb(40, 46, 70), night: 1.0,
    }),
    (0.22, Sky { // pre-dawn
        bands: [rgb(20, 22, 52), rgb(40, 40, 78), rgb(78, 66, 96), rgb(120, 92, 96)],
        snow_hi: rgb(120, 120, 150), snow_lo: rgb(80, 84, 116), horizon: rgb(150, 120, 120),
        sun: rgb(255, 200, 120), cloud: rgb(120, 110, 130), night: 0.6,
    }),
    (0.28, Sky { // sunrise
        bands: [rgb(40, 44, 96), rgb(120, 96, 120), rgb(220, 130, 90), rgb(250, 180, 110)],
        snow_hi: rgb(214, 202, 200), snow_lo: rgb(160, 160, 182), horizon: rgb(252, 200, 150),
        sun: rgb(252, 180, 90), cloud: rgb(240, 190, 170), night: 0.22,
    }),
    (0.40, Sky { // morning
        bands: [rgb(36, 70, 150), rgb(70, 120, 200), rgb(140, 180, 230), rgb(200, 220, 240)],
        snow_hi: rgb(230, 236, 248), snow_lo: rgb(190, 205, 232), horizon: rgb(200, 220, 236),
        sun: rgb(252, 236, 170), cloud: rgb(240, 246, 252), night: 0.04,
    }),
    (0.60, Sky { // midday
        bands: [rgb(24, 32, 80), rgb(44, 72, 140), rgb(92, 148, 216), rgb(152, 196, 236)],
        snow_hi: rgb(224, 232, 248), snow_lo: rgb(188, 204, 232), horizon: rgb(120, 160, 200),
        sun: rgb(255, 250, 212), cloud: rgb(236, 244, 252), night: 0.0,
    }),
    (0.78, Sky { // sunset
        bands: [rgb(40, 40, 96), rgb(140, 90, 140), rgb(230, 120, 80), rgb(250, 170, 90)],
        snow_hi: rgb(210, 195, 195), snow_lo: rgb(150, 150, 172), horizon: rgb(252, 180, 120),
        sun: rgb(252, 150, 70), cloud: rgb(240, 185, 160), night: 0.28,
    }),
    (0.88, Sky { // twilight
        bands: [rgb(16, 18, 46), rgb(40, 38, 78), rgb(70, 60, 100), rgb(110, 84, 100)],
        snow_hi: rgb(90, 96, 124), snow_lo: rgb(60, 66, 96), horizon: rgb(120, 100, 110),
        sun: rgb(255, 170, 110), cloud: rgb(80, 84, 110), night: 0.78,
    }),
];

fn lf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn lc(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        lf(a.r, b.r, t),
        lf(a.g, b.g, t),
        lf(a.b, b.b, t),
        lf(a.a, b.a, t),
    )
}
fn lerp_sky(a: &Sky, b: &Sky, t: f32) -> Sky {
    let mut bands = a.bands;
    for (i, band) in bands.iter_mut().enumerate() {
        *band = lc(a.bands[i], b.bands[i], t);
    }
    Sky {
        bands,
        snow_hi: lc(a.snow_hi, b.snow_hi, t),
        snow_lo: lc(a.snow_lo, b.snow_lo, t),
        horizon: lc(a.horizon, b.horizon, t),
        sun: lc(a.sun, b.sun, t),
        cloud: lc(a.cloud, b.cloud, t),
        night: lf(a.night, b.night, t),
    }
}

/// Sample the sky for a clock value in [0,1) (wraps).
pub fn sample(clock: f32) -> Sky {
    let c = clock.rem_euclid(1.0);
    let n = KEYFRAMES.len();
    for (w, (t0, a)) in KEYFRAMES.iter().enumerate() {
        let next = (w + 1) % n;
        let t1 = if next == 0 { 1.0 } else { KEYFRAMES[next].0 };
        if c >= *t0 && c < t1 {
            let f = (c - t0) / (t1 - t0);
            return lerp_sky(a, &KEYFRAMES[next].1, f);
        }
    }
    KEYFRAMES[0].1
}

/// Sun elevation as a fraction of its arc height: 1 at midday, 0 on the horizon,
/// negative below it (so it rises out from behind the horizon). Smooth and
/// continuous across the whole day.
pub fn sun_elev(clock: f32) -> f32 {
    let x = (clock.rem_euclid(1.0) - 0.525) / 0.30; // -1 at ~dawn, +1 at ~dusk
    (x * FRAC_PI_2).cos()
}

/// Moon elevation, same scale but centered on midnight — up while the sun is down.
pub fn moon_elev(clock: f32) -> f32 {
    let mut d = clock.rem_euclid(1.0);
    if d > 0.5 {
        d -= 1.0;
    }
    let x = d / 0.30;
    (x * FRAC_PI_2).cos()
}

/// Format a clock value as 24-hour HH:MM for the HUD.
pub fn clock_hhmm(clock: f32) -> String {
    let mins = (clock.rem_euclid(1.0) * 24.0 * 60.0) as i32;
    format!("{:02}:{:02}", mins / 60, mins % 60)
}
