//! A living Arctic weather system.
//!
//! Weather has two layers that stack:
//!   1. **Fronts** — every minute or two a new pattern (clear, fair cumulus,
//!      overcast, snow, blizzard, fog, ice fog) rolls in and the live values
//!      blend toward it over a few seconds.
//!   2. **A diurnal overlay** keyed to the time-of-day clock — dawn brings
//!      radiation fog that burns off after sunrise, midday grows convective
//!      cloud, nights go calm-and-cold with katabatic wind, and when it's cold
//!      and still enough, ice fog whites out the deck.
//!
//! The result drives BOTH the look (sky tint, cloud deck, fog veil, snowfall in
//! `world.rs`) and the flight model (cold dense air, turbulence, crosswind in
//! `game.rs`), and is reported as a faux-METAR line on the HUD. Press Y in-game
//! to force the next pattern.

use crate::config::*;
use crate::sky::Sky;
use macroquad::prelude::Color;
use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq)]
pub enum Condition {
    Clear,       // high pressure, diamond dust, aurora at night
    FairCumulus, // scattered fair-weather cloud, good vis
    Overcast,    // low grey deck, flat light
    Snow,        // steady snowfall, reduced vis
    Blizzard,    // heavy blowing snow, near whiteout, strong wind
    Fog,         // advection/radiation fog bank
    IceFog,      // very cold, dead calm, dense freezing haze
}

impl Condition {
    pub fn label(self) -> &'static str {
        match self {
            Condition::Clear => "CLEAR",
            Condition::FairCumulus => "FAIR",
            Condition::Overcast => "OVERCAST",
            Condition::Snow => "SNOW",
            Condition::Blizzard => "BLIZZARD",
            Condition::Fog => "FOG",
            Condition::IceFog => "ICE FOG",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Condition::Clear => Condition::FairCumulus,
            Condition::FairCumulus => Condition::Overcast,
            Condition::Overcast => Condition::Snow,
            Condition::Snow => Condition::Blizzard,
            Condition::Blizzard => Condition::Fog,
            Condition::Fog => Condition::IceFog,
            Condition::IceFog => Condition::Clear,
        }
    }

    /// Nominal steady-state targets for this pattern: (cloud, fog, snow, wind, turb).
    fn target(self) -> Target {
        match self {
            Condition::Clear => Target {
                cloud: 0.05,
                fog: 0.0,
                snow: 0.0,
                wind: 0.12,
                turb: 0.04,
            },
            Condition::FairCumulus => Target {
                cloud: 0.30,
                fog: 0.02,
                snow: 0.0,
                wind: 0.28,
                turb: 0.18,
            },
            Condition::Overcast => Target {
                cloud: 0.92,
                fog: 0.08,
                snow: 0.0,
                wind: 0.40,
                turb: 0.22,
            },
            Condition::Snow => Target {
                cloud: 0.85,
                fog: 0.22,
                snow: 0.55,
                wind: 0.45,
                turb: 0.30,
            },
            Condition::Blizzard => Target {
                cloud: 1.0,
                fog: 0.55,
                snow: 1.0,
                wind: 0.95,
                turb: 0.75,
            },
            Condition::Fog => Target {
                cloud: 0.55,
                fog: 0.80,
                snow: 0.0,
                wind: 0.10,
                turb: 0.08,
            },
            Condition::IceFog => Target {
                cloud: 0.35,
                fog: 0.92,
                snow: 0.05,
                wind: 0.03,
                turb: 0.03,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Target {
    cloud: f32,
    fog: f32,
    snow: f32,
    wind: f32,
    turb: f32,
}

impl Target {
    fn lerp(a: Target, b: Target, t: f32) -> Target {
        let l = |x: f32, y: f32| x + (y - x) * t;
        Target {
            cloud: l(a.cloud, b.cloud),
            fog: l(a.fog, b.fog),
            snow: l(a.snow, b.snow),
            wind: l(a.wind, b.wind),
            turb: l(a.turb, b.turb),
        }
    }
}

pub struct Weather {
    cond: Condition,
    prev: Condition,
    blend: f32,   // 0..1 across a frontal transition (prev -> cond)
    front_t: f32, // seconds until the next front
    // Smoothed live values (what the game actually reads).
    pub cloud: f32,
    pub fog: f32,
    pub snow: f32,
    pub wind: f32,     // 0..1 strength
    pub wind_dir: f32, // radians, direction the wind blows FROM
    pub gust: f32,     // 0..1 instantaneous gust on top of `wind`
    pub turb: f32,     // 0..1 turbulence (drives buffet)
    pub temp_c: f32,
    pub qnh: f32, // barometric pressure, hPa
    pub vis: f32, // meters
    t: f32,       // internal time accumulator (gusts, diamond dust)
}

impl Weather {
    pub fn new() -> Self {
        let cond = Condition::FairCumulus;
        let tg = cond.target();
        Weather {
            cond,
            prev: cond,
            blend: 1.0,
            front_t: gen_range(WX_FRONT_SECS_MIN, WX_FRONT_SECS_MAX),
            cloud: tg.cloud,
            fog: tg.fog,
            snow: tg.snow,
            wind: tg.wind,
            wind_dir: gen_range(0.0, std::f32::consts::TAU),
            gust: 0.0,
            turb: tg.turb,
            temp_c: WX_TEMP_DAY,
            qnh: 1013.0,
            vis: WX_VIS_CLEAR,
            t: 0.0,
        }
    }

    /// Force the next weather pattern (Y key), beginning a fresh transition.
    pub fn cycle(&mut self) {
        self.prev = self.cond;
        self.cond = self.cond.next();
        self.blend = 0.0;
        self.front_t = gen_range(WX_FRONT_SECS_MIN, WX_FRONT_SECS_MAX);
    }

    pub fn update(&mut self, dt: f32, clock: f32) {
        self.t += dt;

        // --- Fronts: roll in a new pattern on a timer. ---
        self.front_t -= dt;
        if self.front_t <= 0.0 {
            self.prev = self.cond;
            self.cond = weighted_next(self.cond);
            self.blend = 0.0;
            self.front_t = gen_range(WX_FRONT_SECS_MIN, WX_FRONT_SECS_MAX);
            // Each new front tends to swing the surface wind around.
            self.wind_dir += gen_range(-1.2, 1.2);
        }
        self.blend = (self.blend + dt / WX_TRANSITION).min(1.0);
        let mut tg = Target::lerp(self.prev.target(), self.cond.target(), smooth(self.blend));

        // --- Diurnal overlay (time-of-day). ---
        // Day factor: 0 in the cold pre-dawn (~clock 0.15), 1 at the midday peak
        // (~clock 0.6), falling back through the evening.
        let day = diurnal(clock);
        self.temp_c = WX_TEMP_NIGHT + (WX_TEMP_DAY - WX_TEMP_NIGHT) * day;

        // Dawn radiation fog: on calmer patterns, fog pools overnight and burns off
        // a couple of hours after sunrise. Peaks around first light (clock ~0.26).
        let dawn = bump(clock, 0.26, 0.09) * (1.0 - tg.wind).clamp(0.0, 1.0);
        tg.fog = (tg.fog + dawn * 0.6).min(1.0);

        // Midday convective cloud: fair weather grows a few more cumulus when warm.
        if matches!(self.cond, Condition::FairCumulus | Condition::Clear) {
            tg.cloud = (tg.cloud + day * 0.18).min(1.0);
        }

        // Night katabatic wind: cold air drains off the ice, so it's breezier and
        // more turbulent down low after dark.
        let night = (1.0 - day).clamp(0.0, 1.0);
        tg.wind = (tg.wind + night * 0.10).min(1.0);
        tg.turb = (tg.turb + night * 0.06).min(1.0);

        // Ice fog: when it's cold enough and nearly calm, a dense freezing haze
        // settles on the deck regardless of the frontal pattern.
        if self.temp_c < WX_ICE_FOG_TEMP && tg.wind < 0.18 {
            let cold = ((WX_ICE_FOG_TEMP - self.temp_c) / 6.0).clamp(0.0, 1.0);
            tg.fog = tg.fog.max(0.45 + 0.4 * cold);
        }

        // --- Smooth the live values toward the (overlaid) targets. ---
        let k = (dt * 0.8).min(1.0);
        self.cloud += (tg.cloud - self.cloud) * k;
        self.fog += (tg.fog - self.fog) * k;
        self.snow += (tg.snow - self.snow) * k;
        self.wind += (tg.wind - self.wind) * k;
        self.turb += (tg.turb - self.turb) * k;
        self.wind_dir += dt * 0.02; // slow continuous veer

        // Gusts: a pulsing overshoot on top of the mean wind, bigger in rough air.
        let pulse = ((self.t * WX_GUST_HZ * std::f32::consts::TAU).sin() * 0.5 + 0.5)
            * ((self.t * WX_GUST_HZ * 2.7).sin() * 0.5 + 0.5);
        self.gust = pulse * self.turb;

        // Visibility: fog dominates, snow reduces, heavy cloud dims a touch.
        let obscure = self.fog.max(self.snow * 0.8).max(self.cloud * 0.15);
        self.vis = WX_VIS_CLEAR + (WX_VIS_MIN - WX_VIS_CLEAR) * obscure.clamp(0.0, 1.0);

        // Pressure: storminess (cloud + snow + fog) rides a low; clear skies a high.
        let storm = (self.cloud * 0.5 + self.snow * 0.3 + self.fog * 0.2).clamp(0.0, 1.0);
        let q_target = WX_QNH_HIGH + (WX_QNH_LOW - WX_QNH_HIGH) * storm;
        self.qnh += (q_target - self.qnh) * k;
    }

    /// Air-density multiplier from temperature and pressure: cold, high-pressure
    /// air is denser (better thrust/lift down low); a warm storm low is thinner.
    pub fn density_mult(&self) -> f32 {
        let cold = ((WX_TEMP_DAY - self.temp_c) / (WX_TEMP_DAY - WX_TEMP_NIGHT)).clamp(0.0, 1.0);
        let press = ((self.qnh - WX_QNH_LOW) / (WX_QNH_HIGH - WX_QNH_LOW)).clamp(0.0, 1.0);
        (1.0 + WX_DENSITY_SPAN * ((cold - 0.5) + (press - 0.5))).clamp(0.78, 1.22)
    }

    /// Instantaneous wind including gust, 0..~1.3.
    pub fn wind_now(&self) -> f32 {
        self.wind + self.gust * 0.4
    }

    /// Whiteout factor: when a snowy overcast meets a white deck the horizon is
    /// lost. Drives the full-screen veil and the cockpit warning.
    pub fn whiteout(&self) -> f32 {
        (self.fog.max(self.snow) * (0.5 + 0.5 * self.cloud)).clamp(0.0, 1.0)
    }

    /// Faux-METAR line for the HUD: wind dir/speed, temperature, QNH, visibility.
    pub fn metar(&self) -> String {
        let dir = (self.wind_dir.to_degrees().rem_euclid(360.0)) as i32;
        let kt = (self.wind_now() * 45.0) as i32; // map 0..1 -> gusty knots
        let vis_km = self.vis / 1000.0;
        let vis = if self.vis < 1000.0 {
            format!("{:03}M", (self.vis / 50.0).round() as i32 * 50)
        } else {
            format!("{:.0}KM", vis_km.min(99.0))
        };
        format!(
            "{} {:03}/{:02}KT {:+}C Q{:.0} VIS {}",
            self.cond.label(),
            dir,
            kt,
            self.temp_c.round() as i32,
            self.qnh,
            vis,
        )
    }

    /// Diamond dust: tiny sparkling ice crystals, only in clear, cold daylight.
    pub fn diamond_dust(&self, clock: f32) -> f32 {
        if self.cloud > 0.25 || self.fog > 0.2 {
            return 0.0;
        }
        let cold = ((WX_TEMP_DAY - self.temp_c) / 14.0).clamp(0.0, 1.0);
        cold * diurnal(clock)
    }

    /// Tint a time-of-day Sky by the weather: overcast flattens and greys the
    /// bands and dims the sun; fog lifts the horizon toward a pale haze.
    pub fn tint_sky(&self, mut s: Sky) -> Sky {
        let grey = Color::new(0.62, 0.65, 0.70, 1.0);
        for b in s.bands.iter_mut() {
            *b = desat_toward(*b, grey, self.cloud * 0.72);
        }
        // Fog washes the whole scene toward a flat near-white/grey haze.
        let haze = Color::new(0.80, 0.83, 0.86, 1.0);
        let f = self.fog * 0.6;
        for b in s.bands.iter_mut() {
            *b = lc(*b, haze, f);
        }
        s.horizon = lc(s.horizon, haze, self.fog * 0.8);
        s.cloud = lc(s.cloud, grey, self.cloud * 0.5);
        s.snow_lo = lc(s.snow_lo, haze, self.fog * 0.5);
        s.snow_hi = lc(s.snow_hi, haze, self.fog * 0.5);
        // Heavy cloud hides the night sky's depth a touch (and the aurora).
        s.night *= 1.0 - self.cloud * 0.35;
        s
    }
}

/// Weighted pick of the next front, biased toward realistic sequences (clear
/// breaks down into cloud into snow; fog follows calm cold spells).
fn weighted_next(cur: Condition) -> Condition {
    use Condition::*;
    let menu: &[Condition] = match cur {
        Clear => &[FairCumulus, FairCumulus, Clear, IceFog],
        FairCumulus => &[Clear, Overcast, Overcast, Snow],
        Overcast => &[Snow, Snow, Fog, FairCumulus, Blizzard],
        Snow => &[Blizzard, Overcast, Snow, Fog],
        Blizzard => &[Snow, Overcast, Fog],
        Fog => &[IceFog, Overcast, Clear, Fog],
        IceFog => &[Clear, Fog, FairCumulus],
    };
    menu[gen_range(0, menu.len())]
}

/// Day factor in 0..1: coldest/darkest around clock 0.15, warmest at ~0.6.
fn diurnal(clock: f32) -> f32 {
    let c = clock.rem_euclid(1.0);
    // Cosine hump centered on 0.6 (midday), zero near 0.1 and 1.1.
    let x = (c - 0.6) * std::f32::consts::TAU;
    (x.cos() * 0.5 + 0.5).powf(1.3)
}

/// A soft bump of height 1 centered on `c0` with half-width `w` (for dawn fog).
fn bump(clock: f32, c0: f32, w: f32) -> f32 {
    let d = (clock.rem_euclid(1.0) - c0) / w;
    (-d * d).exp()
}

/// Smoothstep for nicer transitions.
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn lc(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a,
    )
}

/// Pull a color toward a grey of the same brightness, desaturating it.
fn desat_toward(a: Color, grey: Color, t: f32) -> Color {
    let lum = a.r * 0.3 + a.g * 0.59 + a.b * 0.11;
    let g = Color::new(
        grey.r * (0.4 + lum),
        grey.g * (0.4 + lum),
        grey.b * (0.4 + lum),
        a.a,
    );
    lc(a, g, t)
}
