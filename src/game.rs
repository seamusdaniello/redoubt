//! Game state and per-frame update: input, true-3-D flight, enemy flight,
//! gunnery, and the crashes (into the ground or into enemy jets).

use crate::config::*;
use crate::enemy::{forward, project, AiState, Enemy};
use crate::pad::{Btn, PadState};
use macroquad::prelude::*;

use crate::terrain::Feature;

/// An enemy tracer travelling through the world.
pub struct Bullet {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
}

/// Your air-to-air missile, homing on the locked enemy.
pub struct Missile {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
}

/// Which parts of your jet are damaged (0 = fine, 1 = wrecked).
#[derive(Default)]
pub struct Damage {
    pub left_wing: f32, // swept wing: roll bite + unwanted bank
    pub right_wing: f32,
    pub canopy: f32, // armored glass shatters -> ice + wind blast, pilot exposed
    pub engine: f32, // Klimov VK-1 in the tail: smoke + lost thrust
    pub tail: f32,   // stabilizer / rudder: pitch & yaw authority + the nose hunts
    pub fuel: f32,   // tanks: ongoing fire that bleeds the hull, heavy smoke
    pub guns: f32,   // NR-23 / N-37 nose cannons degrade and jam
    pub pilot: f32,  // wounded: bleeds out, controls go sluggish, vision reddens
}

/// What part of a sortie we're in: the scramble climb out of Severomorsk, free
/// flight, the out-of-control death dive, or the final rest on the seabed.
#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Liftoff,
    Flying,
    Crashing,
    Dead,    // the burning wreck (went down on the ice, or rammed a jet)
    Ditched, // plunged into open water: sinking + flooding + freezing
}

/// Time-of-day: a dynamic sunrise, or one of four fixed presets (cycle with T).
#[derive(Clone, Copy, PartialEq)]
pub enum TimeMode {
    Sunrise,
    Dawn,
    Day,
    Dusk,
    Night,
}

impl TimeMode {
    pub fn next(self) -> Self {
        match self {
            TimeMode::Sunrise => TimeMode::Dawn,
            TimeMode::Dawn => TimeMode::Day,
            TimeMode::Day => TimeMode::Dusk,
            TimeMode::Dusk => TimeMode::Night,
            TimeMode::Night => TimeMode::Sunrise,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            TimeMode::Sunrise => "SUNRISE",
            TimeMode::Dawn => "DAWN",
            TimeMode::Day => "DAY",
            TimeMode::Dusk => "DUSK",
            TimeMode::Night => "NIGHT",
        }
    }
    /// Fixed clock position for a preset (ignored for Sunrise, which animates).
    pub fn fixed_clock(self) -> f32 {
        match self {
            TimeMode::Sunrise => SUNRISE_FROM,
            TimeMode::Dawn => 0.26,
            TimeMode::Day => 0.60,
            TimeMode::Dusk => 0.78,
            TimeMode::Night => 0.00,
        }
    }
}

pub struct Game {
    pub pos: Vec3, // player world position (meters); altitude is pos.y
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub speed: f32,     // airspeed in km/h (drives the readout and world motion)
    pub thrust: f32,    // current spooled engine thrust (km/h/s), lags the throttle setting
    pub gload: f32,     // smoothed load factor in g's (+ pulling, − pushing)
    pub stalling: bool, // wing is stalled this frame (too slow for the g being pulled)
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,   // enemy tracers in flight
    pub missiles: Vec<Missile>, // your missiles in flight
    pub icebergs: Vec<Feature>,
    pub score: i32,
    pub kills: i32,
    pub ammo_missiles: i32,    // loaded missiles ready to fire
    pub awarded_missiles: i32, // how many we've granted so far
    pub hp: f32,
    pub dmg: Damage,
    pub ice: f32,     // cockpit icing, 0..1 — grows over time once the glass is shot
    pub hypoxia: f32, // oxygen starvation at altitude, 0..1 (grays out the pilot)
    pub blacked_out: bool, // passed out from hypoxia — no control until you come to
    pub flameout: bool, // engine flamed out in the thin air up high (relights on descent)
    pub hit_grace: f32, // i-frames after a hit
    pub shake: f32,   // current camera-shake intensity
    pub fire_cooldown: f32,
    pub muzzle: f32,
    pub firing: bool, // guns held this frame (keyboard or pad) — drives the trigger
    pub airbrake: bool, // air brakes deployed this frame (bleeds speed fast)
    pub boost: bool,  // throttle firewalled this frame (surges toward Vmax)
    pub barrel_t: f32, // time left in the current barrel roll (0 = not rolling; i-frames while >0)
    pub barrel_dir: f32, // +1 / -1 roll direction
    pub barrel_roll: f32, // extra view-roll angle from the maneuver (rad), on top of the bank
    pub dizzy: f32,   // disorientation from over-rolling, 0..1
    pub gun_heat: f32, // 0..1 barrel heat; holding the trigger down cooks it
    pub gun_overheated: bool, // barrels cooked — locked out until they cool back down
    pub stick_x: f32, // combined lateral stick input (-1..1), for the cockpit stick
    pub stick_y: f32, // combined pitch stick input (-1..1, + = pull back / climb)
    pub missile_t: f32, // thumb-press timer after firing a missile
    pub over: bool,
    pub reason: &'static str, // why the run ended
    pub time_mode: TimeMode,
    pub clock: f32,                  // 0..1 over a full day
    pub wx: crate::weather::Weather, // living Arctic weather
    pub elapsed: f32,                // seconds survived
    pub wave: i32,                   // current round, 1-based (0 before the first scramble)
    pub wave_to_spawn: i32,          // jets of this round not yet scrambled
    pub wave_break: f32,             // intermission timer between cleared rounds (0 = fighting)
    pub sensitivity: f32,            // steering sensitivity multiplier (set from the app)
    pub phase: Phase,
    pub liftoff_t: f32,  // seconds into the scramble climb
    pub crash_t: f32,    // seconds into the death dive
    pub death_t: f32,    // seconds since the final impact (drives the cockpit fire)
    pub crash_roll: f32, // spin rate while going down (rad/sec)
    pub crash_yaw: f32,
    pub crash_pitch: f32, // how hard the nose drops
}

impl Game {
    pub fn new() -> Self {
        // Start on the Severomorsk runway (origin, on the deck, stationary), nose
        // down the strip (+Z). Enemies only scramble once we're airborne.
        let pos = vec3(0.0, GROUND_Y, 0.0);
        Game {
            pos,
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            speed: 0.0,
            thrust: THRUST_CRUISE,
            gload: 1.0,
            stalling: false,
            enemies: Vec::new(),
            bullets: Vec::new(),
            missiles: Vec::new(),
            icebergs: crate::terrain::field(pos),
            score: 0,
            kills: 0,
            ammo_missiles: 0,
            awarded_missiles: 0,
            hp: 100.0,
            dmg: Damage::default(),
            ice: 0.0,
            hypoxia: 0.0,
            blacked_out: false,
            flameout: false,
            hit_grace: 0.0,
            shake: 0.0,
            fire_cooldown: 0.0,
            muzzle: 0.0,
            firing: false,
            airbrake: false,
            boost: false,
            barrel_t: 0.0,
            barrel_dir: 1.0,
            barrel_roll: 0.0,
            dizzy: 0.0,
            gun_heat: 0.0,
            gun_overheated: false,
            stick_x: 0.0,
            stick_y: 0.0,
            missile_t: 0.0,
            over: false,
            reason: "",
            time_mode: TimeMode::Sunrise,
            clock: SUNRISE_FROM,
            wx: crate::weather::Weather::new(),
            elapsed: 0.0,
            wave: 0,
            wave_to_spawn: 0,
            wave_break: 0.0,
            sensitivity: SENS_DEFAULT,
            phase: Phase::Liftoff,
            liftoff_t: 0.0,
            crash_t: 0.0,
            death_t: 0.0,
            crash_roll: 0.0,
            crash_yaw: 0.0,
            crash_pitch: 0.0,
        }
    }

    pub fn altitude(&self) -> f32 {
        self.pos.y
    }

    /// Total roll the world camera should bank by: the flight bank plus any
    /// in-progress barrel-roll spin.
    pub fn view_roll(&self) -> f32 {
        self.roll + self.barrel_roll
    }

    /// Air density as a fraction of sea level (1.0 at the deck, thinning upward).
    pub fn air_density(&self) -> f32 {
        air_density(self.pos.y)
    }

    /// Speed of sound at the current altitude (km/h) — it drops as the air cools.
    pub fn sound_speed(&self) -> f32 {
        let f = (self.pos.y / CEILING_Y).clamp(0.0, 1.0);
        MACH_KMH_SL + (MACH_KMH_ALT - MACH_KMH_SL) * f
    }

    /// Current Mach number (airspeed / local speed of sound).
    pub fn mach(&self) -> f32 {
        self.speed / self.sound_speed()
    }

    /// Stall speed (km/h), which rises with altitude as the wing bites less air.
    pub fn stall_speed(&self) -> f32 {
        let f = (self.pos.y / CEILING_Y).clamp(0.0, 1.0);
        STALL_SPEED_SL + STALL_ALT_GAIN * f
    }

    pub fn dead(&self) -> bool {
        self.phase == Phase::Dead
    }

    /// Sinking into the sea (a distinct, non-fiery end).
    pub fn ditched(&self) -> bool {
        self.phase == Phase::Ditched
    }

    /// Freeze progress 0..1 once ditched — drives the ice creeping over everything.
    pub fn freeze(&self) -> f32 {
        if self.phase == Phase::Ditched {
            (self.death_t / DITCH_FREEZE_SECS).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// How deep under the surface you've sunk (meters, >=0).
    pub fn sink_depth(&self) -> f32 {
        (GROUND_Y - self.pos.y).max(0.0)
    }

    pub fn airborne_combat(&self) -> bool {
        self.phase == Phase::Flying
    }
}

/// Air density as a fraction of sea level, floored so controls never fully die.
fn air_density(alt: f32) -> f32 {
    (-alt / SCALE_HEIGHT).exp().clamp(DENSITY_MIN, 1.0)
}

fn approach(cur: f32, target: f32, max_step: f32) -> f32 {
    if cur < target {
        (cur + max_step).min(target)
    } else {
        (cur - max_step).max(target)
    }
}

pub fn update(g: &mut Game, dt: f32, pad: &PadState) {
    // Time of day: cycle presets with T (or D-pad left / Select); Sunrise animates.
    // Runs in every phase so the sunrise keeps advancing through the scramble.
    if is_key_pressed(KeyCode::T) || pad.pressed(Btn::Left) || pad.pressed(Btn::Select) {
        g.time_mode = g.time_mode.next();
        g.clock = g.time_mode.fixed_clock();
    }
    if g.time_mode == TimeMode::Sunrise {
        let speed = (SUNRISE_TO - SUNRISE_FROM) / SUNRISE_SECS;
        g.clock = (g.clock + speed * dt).min(SUNRISE_TO);
    }
    // Weather evolves continuously (every phase); Y (or D-pad right) forces the next.
    if is_key_pressed(KeyCode::Y) || pad.pressed(Btn::Right) {
        g.wx.cycle();
    }
    g.wx.update(dt, g.clock);
    // Once the glass is breached, ice keeps creeping over the cockpit (any phase).
    if g.dmg.canopy > 0.0 {
        g.ice = (g.ice + ICE_GROWTH * (0.5 + g.dmg.canopy) * dt).min(1.0);
    }

    match g.phase {
        Phase::Liftoff => return update_liftoff(g, dt),
        Phase::Crashing => return update_crash(g, dt),
        Phase::Dead => {
            g.death_t += dt; // the wreck burns
            g.shake = (CRASH_SHAKE * 0.6 * (1.0 - g.death_t).max(0.0)).max(0.0);
            return;
        }
        Phase::Ditched => return update_ditch(g, dt),
        Phase::Flying => {}
    }

    g.elapsed += dt;
    g.hit_grace = (g.hit_grace - dt).max(0.0);

    // Ongoing battle damage: a fuel fire and a wounded pilot bleed the hull out.
    g.hp -= (FUEL_FIRE_DPS * g.dmg.fuel + PILOT_BLEED_DPS * g.dmg.pilot) * dt;

    // --- Flying too high: hypoxia and engine flameout ---
    let alt = g.pos.y;
    // Above the onset altitude the thin air starves the pilot; it builds faster the
    // higher you go and only clears once you descend back below the onset.
    if alt > HYPOXIA_ALT {
        let f = ((alt - HYPOXIA_ALT) / 2000.0).clamp(0.0, 1.0);
        let rate = HYPOXIA_RATE + (HYPOXIA_RATE_MAX - HYPOXIA_RATE) * f;
        g.hypoxia = (g.hypoxia + rate * dt).min(1.0);
    } else {
        g.hypoxia = (g.hypoxia - HYPOXIA_RECOVER * dt).max(0.0);
    }
    // Pass out at full hypoxia; only come to once it has cleared well down.
    if g.hypoxia >= 1.0 {
        g.blacked_out = true;
    } else if g.blacked_out && g.hypoxia < 0.45 {
        g.blacked_out = false;
    }
    // The VK-1 flames out in air too thin to sustain combustion, and windmill-
    // relights once you've dived back into denser air (hysteresis between the two).
    if alt > FLAMEOUT_ALT {
        g.flameout = true;
    } else if g.flameout && alt < RELIGHT_ALT {
        g.flameout = false;
    }

    // --- Altitude effects: the air thins as you climb ---
    // Thinner air = less lift, so turns widen and go mushy up high; less thrust,
    // so sustained speed and climb fall off toward the service ceiling.
    // Cold, high-pressure air is denser (better bite down low); a warm storm low
    // is thinner. The weather multiplier rides on top of the altitude density.
    let rho = (g.air_density() * g.wx.density_mult()).clamp(DENSITY_MIN, 1.0);
    let norm_rho = ((rho - DENSITY_MIN) / (1.0 - DENSITY_MIN)).clamp(0.0, 1.0);
    let mut turn_fac = TURN_ALT_FLOOR + (1.0 - TURN_ALT_FLOOR) * norm_rho;
    // (Thrust falloff with altitude is handled directly in the energy model below;
    // a flameout zeroes the commanded thrust there.)
    let sos = g.sound_speed();
    let mach = g.speed / sos;
    let stall = g.stall_speed();
    // Compressibility stiffens the controls near the Mach limit...
    if mach > MACH_BUFFET {
        let m = ((mach - MACH_BUFFET) / (MACH_LIMIT - MACH_BUFFET)).clamp(0.0, 1.0);
        turn_fac *= 1.0 - 0.6 * m;
    }
    // ...and a stall mushes them too.
    if g.speed < stall {
        turn_fac *= (g.speed / stall).clamp(0.4, 1.0);
    }

    // --- Bank-to-turn controls (keyboard + DualSense) ---
    // Lateral input ROLLS (banks) the wings; pitch is back/forward stick. A banked
    // wing turns the jet, and pulling back in the bank tightens the turn — so you
    // turn by rolling the direction you want and pulling, like a real aeroplane.
    let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
    let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);

    // Roll (bank) command: keyboard L/R, left-stick X, and the shoulder buttons.
    let mut roll_in = pad.lx;
    if left {
        roll_in -= 1.0;
    }
    if right {
        roll_in += 1.0;
    }
    if pad.down(Btn::L1) {
        roll_in -= 1.0;
    }
    if pad.down(Btn::R1) {
        roll_in += 1.0;
    }
    let roll_in = roll_in.clamp(-1.0, 1.0);

    // Pitch command: W/S or stick. Inverted (push down = nose up) when configured.
    let mut pitch_in = pad.ly;
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        pitch_in += 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        pitch_in -= 1.0;
    }
    let pitch_in = pitch_in.clamp(-1.0, 1.0) * if INVERT_PITCH { -1.0 } else { 1.0 };

    // Passed out from hypoxia: hands off the controls entirely.
    let (roll_in, pitch_in) = if g.blacked_out {
        (0.0, 0.0)
    } else {
        (roll_in, pitch_in)
    };

    // Cockpit stick reflects the command: lateral = bank, + pitch = pulled back.
    g.stick_x = roll_in;
    g.stick_y = pitch_in;

    // --- Barrel roll (dodge) --------------------------------------------------
    // Q / D-pad-left snaps a roll to the left, E / D-pad-right to the right. One
    // full 360° aileron roll ducks incoming rounds (i-frames while barrel_t > 0),
    // but each roll piles on disorientation that swims the view and dulls the
    // controls; it only bleeds off while you fly straight.
    let roll_left = is_key_pressed(KeyCode::Q) || pad.pressed(Btn::Left);
    let roll_right = is_key_pressed(KeyCode::E) || pad.pressed(Btn::Right);
    if g.barrel_t <= 0.0 && !g.blacked_out && (roll_left || roll_right) {
        g.barrel_t = BARREL_ROLL_SECS;
        g.barrel_dir = if roll_right { 1.0 } else { -1.0 };
        g.dizzy = (g.dizzy + BARREL_DIZZY_ADD).min(1.0);
    }
    if g.barrel_t > 0.0 {
        g.barrel_t -= dt;
        g.barrel_roll += g.barrel_dir * (std::f32::consts::TAU / BARREL_ROLL_SECS) * dt;
        if g.barrel_t <= 0.0 {
            g.barrel_t = 0.0;
            g.barrel_roll = 0.0; // snap back to level once the roll completes
        }
    }
    g.dizzy = (g.dizzy - DIZZY_DECAY * dt).max(0.0);

    // Battle-damage + hypoxia + disorientation control authority.
    let wing_dmg = g.dmg.left_wing.max(g.dmg.right_wing);
    let roll_auth = 1.0 - WING_ROLL_LOSS * wing_dmg;
    let pitch_auth = 1.0 - TAIL_PITCH_LOSS * g.dmg.tail;
    let yaw_auth = 1.0 - TAIL_YAW_LOSS * g.dmg.tail;
    let pilot_auth = (1.0 - PILOT_SENS_LOSS * g.dmg.pilot)
        * (1.0 - HYPOXIA_AUTH_LOSS * g.hypoxia)
        * (1.0 - DIZZY_CTRL_LOSS * g.dizzy);

    // Roll the wings toward a held bank angle in the input direction, auto-levelling
    // (more gently) when hands-off. Banking right holds the jet banked right until you
    // centre the stick; limited to BANK_LIMIT.
    // (Negative so the jet banks INTO the turn — left stick drops the left wing.)
    let target_bank = -roll_in * BANK_LIMIT;
    let bank_rate = if roll_in.abs() < 0.01 {
        ROLL_LEVEL
    } else {
        ROLL_RATE
    };
    g.roll = approach(g.roll, target_bank, bank_rate * roll_auth * pilot_auth * dt);
    // A damaged wing drags you into an unwanted bank you must fight.
    g.roll += (g.dmg.right_wing - g.dmg.left_wing) * ROLL_BIAS_K * dt;
    g.roll = g.roll.clamp(-BANK_LIMIT, BANK_LIMIT);

    // Bank-to-turn: banking right turns the jet right, immediately and in proportion
    // to how hard you bank — so you steer left/right by rolling that way. Pulling back
    // while banked tightens the turn, like hauling a real fighter around.
    let bank = g.roll;
    let turn = roll_in * (1.0 + pitch_in.max(0.0) * PULL_TURN_GAIN);
    g.yaw += turn * BANK_TURN_BASE * g.sensitivity * turn_fac * yaw_auth * pilot_auth * dt;

    // Pitch: a pull's vertical component climbs (less as you bank away from level);
    // pushing forward always dives, bank or no bank.
    let climb = if pitch_in >= 0.0 {
        pitch_in * bank.cos()
    } else {
        pitch_in
    };
    g.pitch += climb * PITCH_RATE * g.sensitivity * turn_fac * pitch_auth * pilot_auth * dt;

    // A shot-up stabilizer makes the nose hunt in yaw and porpoise in pitch.
    if g.dmg.tail > 0.0 {
        g.yaw += (g.elapsed * 3.1).sin() * TAIL_WANDER * g.dmg.tail * dt;
        g.pitch += (g.elapsed * 2.3).cos() * TAIL_WANDER * 0.5 * g.dmg.tail * dt;
    }
    // Slumped unconscious: the jet falls off into a nose-low spiral until you come to.
    if g.blacked_out {
        g.pitch = approach(g.pitch, -0.5, 0.5 * dt);
        g.roll += 0.5 * dt;
    }
    g.pitch = g.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);

    // Throttle & air brakes: the player can firewall the throttle (surge toward
    // Vmax) or pop the fuselage air brakes (bleed back toward a crawl) to break an
    // enemy's gun lead. Brakes win if both are somehow held; neither works out cold
    // (blacked out) and the throttle can't push with the engine flamed out.
    let brake = !g.blacked_out
        && (is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_down(KeyCode::B)
            || pad.down(Btn::Square));
    let boost = !g.blacked_out
        && !g.flameout
        && !brake
        && (is_key_down(KeyCode::LeftShift)
            || is_key_down(KeyCode::RightShift)
            || pad.down(Btn::Circle));
    g.airbrake = brake;
    g.boost = boost;

    // === Energy airspeed: thrust vs drag vs gravity ===========================
    // Speed is the running balance of engine thrust, aerodynamic drag (climbing
    // with V², spiking near the Mach limit, and growing when you pull g or pop the
    // boards) and gravity along the flight path. A natural top speed falls out of
    // thrust = drag; hard turns bleed energy, climbs cost speed, dives pay it back.
    let eng = 1.0 - g.dmg.engine * ENGINE_SPEED_LOSS;

    // Load factor (g's). What you *command* with the stick (lateral turn + back
    // pull) is capped by the airframe's structural limit — but the wing can only
    // actually deliver as much g as there is lift for at the current speed
    // (n_lift ≈ (V / stall)²). You stall when you demand more than that, or when
    // you're simply below the 1-g stall speed.
    let pull = pitch_in; // + pull (positive g), − push (negative g)
    let n_cmd = (1.0 + TURN_G_GAIN * (roll_in.abs() + pull.max(0.0))).min(G_MAX);
    let n_lift = (g.speed / stall).powi(2).max(1.0); // most g the wing can pull now
    let n = n_cmd.min(n_lift); // g actually sustained
    let n_signed = if pull < 0.0 {
        (1.0 + TURN_G_GAIN * pull).max(-G_MAX)
    } else {
        n
    };
    g.gload = approach(g.gload, n_signed, 10.0 * dt);

    // Stall when you can't make the speed the commanded g demands (√n · stall).
    let stall_need = stall * n_cmd.max(1.0).sqrt();
    let stall_deficit = (stall_need - g.speed).max(0.0);
    g.stalling = stall_deficit > 0.0;

    // Commanded thrust from the throttle, with the VK-1 spooling toward it (lag).
    let thrust_cmd = if g.flameout {
        THRUST_IDLE * 0.1 // windmilling only
    } else if brake {
        THRUST_IDLE
    } else if boost {
        THRUST_MAX
    } else {
        THRUST_CRUISE
    };
    g.thrust = approach(g.thrust, thrust_cmd, SPOOL_RATE * dt);
    let accel_thrust = g.thrust * eng * (0.35 + 0.65 * norm_rho); // jet thrust falls in thin air

    // Drag (km/h per sec).
    let vref = (g.speed / DRAG_REF_V).max(0.05);
    let mut drag = DRAG_K * rho * vref * vref; // parasite ~ rho·V²
    if mach > MACH_BUFFET {
        // Compressibility / wave drag climbs steeply toward the Mach limit.
        let md = ((mach - MACH_BUFFET) / (MACH_LIMIT - MACH_BUFFET).max(0.01)).max(0.0);
        drag += WAVE_DRAG * md * md;
    }
    drag += INDUCED_K * n * n / (rho * vref.max(0.3)); // induced drag: turning/pulling scrubs energy
    if brake {
        drag += AIRBRAKE_DRAG * rho;
    }

    // Gravity along the flight path: climbing (nose up) bleeds speed, diving builds it.
    let accel_grav = -G_ACCEL * g.pitch.sin();

    g.speed += (accel_thrust - drag + accel_grav) * dt;
    g.speed = g.speed.clamp(SPEED_HARD_MIN, SPEED_MAX * eng);

    // Air brakes bite the airstream — the whole airframe judders while they're out.
    if brake {
        g.shake = (g.shake + AIRBRAKE_BUFFET * 6.0 * dt).min(SHAKE_MAX * 0.6);
    }

    // Fly the jet forward through the world, with altitude-aware vertical motion.
    // Integrated in several sub-steps per frame (finer physics) and nudged by the
    // wind aloft, so a stiff breeze pushes your ground track like the real thing.
    let fwd = forward(g.yaw, g.pitch);
    let subs = FLIGHT_SUBSTEPS.max(1);
    let sdt = dt / subs as f32;
    // Wind blows FROM wind_dir, so it pushes you toward the opposite bearing.
    let wto = g.wx.wind_dir + std::f32::consts::PI;
    let wind_push = vec3(wto.sin(), 0.0, wto.cos()) * (g.wx.wind_now() * WX_WIND_DRIFT);
    for _ in 0..subs {
        let step = fwd * (g.speed * SPEED_TO_UNITS) * sdt;
        g.pos.x += step.x + wind_push.x * sdt;
        g.pos.z += step.z + wind_push.z * sdt;
        let mut dy = step.y;
        // Service ceiling: powered climb withers above it, fading to nothing by the
        // climb ceiling (a zoom climb can still creep higher, into the danger zone).
        if dy > 0.0 && g.pos.y > SERVICE_CEILING {
            let over =
                ((g.pos.y - SERVICE_CEILING) / (CLIMB_CEILING - SERVICE_CEILING)).clamp(0.0, 1.0);
            dy *= 1.0 - over;
        }
        // Stall: too slow (for the g you're pulling) to hold the air up, so you sink,
        // the more so the deeper into the stall you are.
        if stall_deficit > 0.0 {
            dy -= (stall_deficit / stall_need) * STALL_SINK * SPEED_TO_UNITS * sdt;
        }
        g.pos.y += dy;
    }

    // Ground / ceiling. Over open water you ditch and sink; over pack ice you
    // slam and the wreck burns.
    if g.pos.y <= GROUND_Y {
        if crate::terrain::is_open_water(g.pos.x, g.pos.z) {
            begin_ditch(g, "DITCHED IN THE FREEZING SEA");
        } else {
            g.pos.y = GROUND_Y;
            end_run(g, "SLAMMED INTO THE ICE");
        }
    }
    // Fly into a berg or ice structure while down among them and you pile straight
    // into it (only matters low, since you clear them all at altitude).
    if g.phase == Phase::Flying {
        if let Some(reason) = crate::terrain::struck_feature(&g.icebergs, g.pos) {
            g.pos.y = g.pos.y.max(GROUND_Y);
            end_run(g, reason);
        }
    }
    // Absolute altitude cap (you'll flame out and black out long before this).
    if g.pos.y > ABS_CEILING_Y {
        g.pos.y = ABS_CEILING_Y;
    }

    g.fire_cooldown = (g.fire_cooldown - dt).max(0.0);
    g.muzzle = (g.muzzle - dt).max(0.0);
    g.missile_t = (g.missile_t - dt).max(0.0);
    // Guns: Space, or the right trigger / Cross on the pad. Battle-damaged cannons
    // fire slower, and jam solid once they're badly shot up.
    let trigger = is_key_down(KeyCode::Space) || pad.down(Btn::R2) || pad.down(Btn::Cross);
    let jammed = g.dmg.guns >= GUNS_JAM_AT;
    // Overheat: the barrels can't fire while cooked, so fire in bursts.
    g.firing = trigger && !jammed && !g.gun_overheated;
    if g.firing && g.fire_cooldown <= 0.0 {
        g.fire_cooldown = FIRE_COOLDOWN * (1.0 + GUNS_RATE_LOSS * g.dmg.guns);
        g.muzzle = 0.05;
        g.shake = (g.shake + GUN_RECOIL).min(SHAKE_MAX); // cannon recoil kick
        fire_guns(g);
    }
    // Barrel heat: climbs while actually firing, dissipates otherwise. Cook it to 1.0
    // and the guns lock out until they cool back below GUN_COOLED — so a held trigger
    // buys you a long dead stretch mid-fight.
    if g.firing {
        g.gun_heat = (g.gun_heat + GUN_HEAT_RISE * dt).min(1.0);
    } else {
        g.gun_heat = (g.gun_heat - GUN_HEAT_COOL * dt).max(0.0);
    }
    if g.gun_heat >= 1.0 {
        g.gun_overheated = true;
    } else if g.gun_overheated && g.gun_heat <= GUN_COOLED {
        g.gun_overheated = false;
    }
    // Missiles: M, or the left trigger / Triangle on the pad.
    let fire_missile =
        is_key_pressed(KeyCode::M) || pad.pressed(Btn::L2) || pad.pressed(Btn::Triangle);
    if fire_missile && g.ammo_missiles > 0 {
        if let Some(dir) = lock_target(g, fwd) {
            g.ammo_missiles -= 1;
            g.missile_t = 0.3; // thumb punches the launch button
            g.missiles.push(Missile {
                pos: g.pos + fwd * 6.0,
                vel: dir * MISSILE_SPEED,
                life: MISSILE_LIFE,
            });
        }
    }

    // Player collision silhouette axes (rolled) and velocity, for ramming and
    // for leading enemy shots.
    let (r_ax, u_ax) = player_axes(fwd, g.roll);
    let player_vel = fwd * (g.speed * SPEED_TO_UNITS);
    let new_bullets = update_enemies(g, dt, fwd, r_ax, u_ax, player_vel);
    g.bullets.extend(new_bullets);
    update_bullets(g, dt);
    update_missiles(g, dt);

    // Survival rounds: each wave is a fixed pack of jets you must clear. The air
    // holds up to ENEMY_CAP at once and tops back up as they fall, until this
    // round's quota is spent. Clear them all -> a short breather -> the next,
    // bigger round scrambles.
    if g.wave_break > 0.0 {
        g.wave_break -= dt;
        if g.wave_break <= 0.0 {
            g.wave += 1;
            g.wave_to_spawn = wave_size(g.wave);
        }
    } else if g.wave_to_spawn == 0 && g.enemies.is_empty() {
        // Round cleared (all scrambled and all shot down) — take a breather.
        g.wave_break = WAVE_BREAK_SECS;
    } else {
        // Top the sky up toward the cap, but never beyond what this round still owes.
        let room = (ENEMY_CAP as i32 - g.enemies.len() as i32).max(0);
        let n = room.min(g.wave_to_spawn);
        for _ in 0..n {
            g.enemies.push(Enemy::spawn(g.pos, fwd));
            g.wave_to_spawn -= 1;
        }
    }

    // Earn a missile every few kills.
    let earned = g.kills / MISSILE_PER_KILLS;
    while g.awarded_missiles < earned {
        g.ammo_missiles = (g.ammo_missiles + 1).min(MISSILE_MAX);
        g.awarded_missiles += 1;
    }

    // Terrain drift + camera shake settling (with a baseline when badly hurt).
    crate::terrain::update(&mut g.icebergs, g.pos);
    // Engine rumble is always present (a touch more at speed), with extra buffet
    // as the hull and engine take damage.
    let speed_buzz = IDLE_SHAKE * (0.6 + 0.4 * (g.speed / CRUISE_SPEED));
    // Airframe buffet in the coffin corner: shuddering as you stall or hit the
    // compressibility onset near the Mach limit.
    let mut buffet = 0.0;
    if g.speed < stall {
        buffet += (stall - g.speed) / stall;
    }
    if mach > MACH_BUFFET {
        buffet += (mach - MACH_BUFFET) / (MACH_LIMIT - MACH_BUFFET).max(0.01);
    }
    buffet = buffet.clamp(0.0, 1.5);
    // Turbulence from rough weather and gusts rattles the airframe too.
    let wx_turb = (g.wx.turb + g.wx.gust * 0.5).clamp(0.0, 1.0);
    let base_shake = speed_buzz
        + ((40.0 - g.hp).max(0.0) / 40.0) * 3.0
        + g.dmg.engine * 2.0
        + g.dmg.canopy * CANOPY_WIND_SHAKE // wind howling through the shattered glass
        + buffet * 4.5
        + wx_turb * WX_TURB_SHAKE;
    g.shake = (g.shake - SHAKE_DECAY * dt).max(base_shake).min(SHAKE_MAX);

    if g.hp <= 0.0 {
        enter_crash(g);
    }
}

/// The scramble climb out of Severomorsk: a ground roll, rotation, then a steady
/// climb to altitude, at which point the fight is on.
fn update_liftoff(g: &mut Game, dt: f32) {
    g.liftoff_t += dt;
    let t = g.liftoff_t;
    let horiz = forward(g.yaw, 0.0); // thrust along the runway, climb added separately
    if t < LIFTOFF_ROLL_SECS {
        // Gathering speed down the strip, wheels on the deck (eye just above it).
        g.speed = (t / LIFTOFF_ROLL_SECS) * CRUISE_SPEED;
        g.pitch = 0.0;
        g.pos.y = GROUND_Y + LIFTOFF_EYE;
        g.pos += horiz * (g.speed * SPEED_TO_UNITS) * dt;
        g.shake = 1.5 + (g.speed / CRUISE_SPEED) * 2.8; // runway rumble
    } else {
        // Rotate the nose up and climb away.
        let ct = t - LIFTOFF_ROLL_SECS;
        g.pitch = (ct * LIFTOFF_ROTATE_RATE).min(LIFTOFF_CLIMB_PITCH);
        g.speed = CRUISE_SPEED;
        g.pos += horiz * (g.speed * SPEED_TO_UNITS) * dt;
        g.pos.y += LIFTOFF_CLIMB_RATE * dt;
        g.shake = (g.shake - 6.0 * dt).max(0.5); // settles once airborne
    }
    // Crosswind: the runway runs +Z, so the east-west component of the wind shoves
    // the jet sideways down the strip and on the climb out (gusts make it wander).
    let cross = g.wx.wind_dir.sin() * g.wx.wind_now();
    g.pos.x += cross * WX_CROSSWIND * (g.speed / CRUISE_SPEED) * dt * 60.0;
    crate::terrain::update(&mut g.icebergs, g.pos);

    if g.pos.y >= START_ALT || t > LIFTOFF_MAX_SECS {
        g.pos.y = g.pos.y.max(START_ALT);
        g.phase = Phase::Flying;
        g.speed = CRUISE_SPEED;
        g.shake = 0.0;
        // Now that we're up, the first round's US jets scramble to meet us
        // (the actual spawns happen in the main update's round logic).
        g.wave = 1;
        g.wave_to_spawn = wave_size(1);
    }
}

/// Begin the out-of-control death dive, with a tumble shaped by the worst hit.
fn enter_crash(g: &mut Game) {
    if g.phase != Phase::Flying {
        return;
    }
    g.phase = Phase::Crashing;
    g.crash_t = 0.0;
    g.hp = 0.0;
    let d = &g.dmg;
    // Which system failed worst decides how she goes down. Priority order breaks ties.
    let parts = [
        (d.pilot, 0u8),
        (d.tail, 1u8),
        (d.fuel, 2u8),
        (d.right_wing, 3u8),
        (d.left_wing, 4u8),
        (d.engine, 5u8),
        (d.canopy, 6u8),
    ];
    let mut worst = parts[0];
    for p in parts.iter().skip(1) {
        if p.0 > worst.0 {
            worst = *p;
        }
    }
    // `crash_pitch` is the target dive attitude (negative = nose down).
    match if worst.0 <= 0.0 { 5 } else { worst.1 } {
        0 => {
            // Pilot hit: slumps over the stick, nose drops into a steepening dive.
            g.crash_roll = 1.2;
            g.crash_yaw = 0.3;
            g.crash_pitch = -1.35;
            g.reason = "PILOT HIT - SLUMPED OVER THE STICK";
        }
        1 => {
            // Tail shot away: no pitch control, end over end.
            g.crash_roll = 2.4;
            g.crash_yaw = 1.6;
            g.crash_pitch = -CRASH_PITCH_FLOOR;
            g.reason = "TAIL SHOT AWAY - TUMBLING";
        }
        2 => {
            // Fuel fire: a blazing dive into the sea.
            g.crash_roll = 1.6;
            g.crash_yaw = 0.5;
            g.crash_pitch = -1.4;
            g.reason = "FUEL FIRE - GOING DOWN IN FLAMES";
        }
        3 => {
            g.crash_roll = 4.6; // snap to starboard
            g.crash_yaw = 0.8;
            g.crash_pitch = -1.2;
            g.reason = "STARBOARD WING GONE";
        }
        4 => {
            g.crash_roll = -4.6; // snap to port
            g.crash_yaw = -0.8;
            g.crash_pitch = -1.2;
            g.reason = "PORT WING GONE";
        }
        6 => {
            // Canopy / cockpit hit: nose tips over into a near-vertical plunge.
            g.crash_roll = 1.8;
            g.crash_yaw = 0.4;
            g.crash_pitch = -CRASH_PITCH_FLOOR;
            g.reason = "NO CONTROL - GOING DOWN";
        }
        _ => {
            // Engine out: a sickening flat spin.
            g.crash_roll = 2.8;
            g.crash_yaw = 2.0;
            g.crash_pitch = -0.5;
            g.reason = "ENGINE OUT - FLAT SPIN";
        }
    }
}

/// Spiral in: the nose tips down toward the dive attitude, the jet spins, speed
/// builds, until it meets the sea.
fn update_crash(g: &mut Game, dt: f32) {
    g.crash_t += dt;
    // Ramp the nose DOWN to the target dive attitude (so you stare at the sea),
    // not merely spin along the old heading.
    g.pitch = approach(g.pitch, g.crash_pitch, CRASH_PITCH_RATE * dt).max(-CRASH_PITCH_FLOOR);
    g.roll += g.crash_roll * dt;
    g.yaw += g.crash_yaw * dt;
    g.speed = (g.speed + CRASH_SPEED_GAIN * dt).min(SPEED_MAX * 1.4);
    let fwd = forward(g.yaw, g.pitch);
    g.pos += fwd * (g.speed * SPEED_TO_UNITS) * dt;
    g.shake = CRASH_SHAKE;
    crate::terrain::update(&mut g.icebergs, g.pos);
    if g.pos.y <= GROUND_Y {
        // Into the sea = ditch and sink; onto the ice = the burning wreck.
        if crate::terrain::is_open_water(g.pos.x, g.pos.z) {
            begin_ditch(g, g.reason); // keep why you went down (e.g. WING GONE)
        } else {
            g.pos.y = GROUND_Y;
            g.phase = Phase::Dead;
            g.over = true;
        }
    }
}

/// Enter the sinking-and-freezing sequence after hitting open water.
fn begin_ditch(g: &mut Game, reason: &'static str) {
    g.phase = Phase::Ditched;
    g.death_t = 0.0;
    g.over = true;
    g.reason = reason;
    g.pos.y = GROUND_Y; // start right at the surface, then sink
    g.speed = 0.0;
    g.dmg.canopy = g.dmg.canopy.max(0.2); // the glass will frost regardless
}

/// Sink into the Arctic sea: the jet settles under, the canopy floods, and the
/// controls freeze solid. Sinking slows with depth as the hull fills and stops.
fn update_ditch(g: &mut Game, dt: f32) {
    g.death_t += dt;
    // Settle under the surface, easing to a near-stop as it floods and goes heavy.
    let slowing = (1.0 - g.sink_depth() / DITCH_DARK_DEPTH).clamp(0.08, 1.0);
    g.pos.y -= DITCH_SINK_RATE * slowing * dt;
    // Everything ices over as the freezing water takes hold.
    g.ice = (g.ice + dt / DITCH_FREEZE_SECS).min(1.0);
    // A groaning settle: shakes at first, then stills.
    g.shake = (2.0 * (1.0 - g.death_t * 0.4)).max(0.0);
    crate::terrain::update(&mut g.icebergs, g.pos);
}

/// Find the best missile target: the nearest alive enemy within range and
/// roughly ahead of you. Returns the initial launch direction.
fn lock_target(g: &Game, fwd: Vec3) -> Option<Vec3> {
    let mut best: Option<(f32, Vec3)> = None;
    for e in &g.enemies {
        if e.exploding.is_some() {
            continue;
        }
        let rel = e.pos - g.pos;
        let dist = rel.length();
        if dist > MISSILE_RANGE {
            continue;
        }
        let dir = rel / dist.max(0.001);
        if dir.dot(fwd) < 0.3 {
            continue; // not ahead of us
        }
        if best.is_none_or(|(d, _)| dist < d) {
            best = Some((dist, dir));
        }
    }
    best.map(|(_, dir)| dir)
}

/// Advance your missiles: home on the nearest enemy and detonate on contact
/// (100% kill).
fn update_missiles(g: &mut Game, dt: f32) {
    let mut kills = 0;
    g.missiles.retain_mut(|m| {
        m.life -= dt;
        if m.life <= 0.0 {
            return false;
        }
        // Home on the nearest alive enemy.
        let mut target: Option<(f32, usize)> = None;
        for (i, e) in g.enemies.iter().enumerate() {
            if e.exploding.is_some() {
                continue;
            }
            let d = (e.pos - m.pos).length();
            if target.is_none_or(|(bd, _)| d < bd) {
                target = Some((d, i));
            }
        }
        if let Some((d, i)) = target {
            let dir = rotate_toward(m.vel, g.enemies[i].pos - m.pos, MISSILE_TURN * dt);
            m.vel = dir * MISSILE_SPEED;
            if d < MISSILE_KILL_DIST {
                g.enemies[i].exploding = Some(0.0);
                kills += 1;
                return false;
            }
        }
        m.pos += m.vel * dt;
        true
    });
    for _ in 0..kills {
        g.score += 100;
        g.kills += 1;
    }
}

/// Apply one hit: hull damage, a jolt, and a localized hit on a specific MiG-15
/// system. Weighted toward the big front/center structures the enemy's nose-on
/// gun passes actually rake; once the armored glass is shattered the pilot is
/// exposed, so pilot hits become far likelier.
fn apply_damage(g: &mut Game) {
    g.hp -= BULLET_DMG;
    g.shake = (g.shake + SHAKE_ON_HIT).min(SHAKE_MAX);
    let pilot_w = if g.dmg.canopy > 0.5 { 0.15 } else { 0.05 };
    // engine, fuel, left wing, right wing, tail, canopy, guns, pilot
    let w = [0.15f32, 0.15, 0.15, 0.15, 0.12, 0.13, 0.07, pilot_w];
    let total: f32 = w.iter().sum();
    let mut r = rand::gen_range(0.0, total);
    let mut idx = w.len() - 1;
    for (k, wk) in w.iter().enumerate() {
        if r < *wk {
            idx = k;
            break;
        }
        r -= *wk;
    }
    let inc = HIT_INCREMENT;
    match idx {
        0 => g.dmg.engine = (g.dmg.engine + 0.30).min(1.0),
        1 => g.dmg.fuel = (g.dmg.fuel + inc).min(1.0),
        2 => g.dmg.left_wing = (g.dmg.left_wing + inc).min(1.0),
        3 => g.dmg.right_wing = (g.dmg.right_wing + inc).min(1.0),
        4 => g.dmg.tail = (g.dmg.tail + inc).min(1.0),
        5 => g.dmg.canopy = (g.dmg.canopy + inc).min(1.0),
        6 => g.dmg.guns = (g.dmg.guns + inc).min(1.0),
        _ => g.dmg.pilot = (g.dmg.pilot + 0.40).min(1.0), // a pilot hit is grave
    }
}

/// The player's rolled right/up axes — the plane of the collision cross.
fn player_axes(fwd: Vec3, roll: f32) -> (Vec3, Vec3) {
    let right = fwd.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(fwd).normalize_or_zero();
    let (rs, rc) = roll.sin_cos();
    (right * rc + up * rs, -right * rs + up * rc)
}

/// Advance enemy tracers; apply damage when one reaches the player.
fn update_bullets(g: &mut Game, dt: f32) {
    let php = g.pos;
    let dodging = g.barrel_t > 0.0; // i-frames from an in-progress barrel roll
    let mut struck = false;
    g.bullets.retain_mut(|b| {
        b.pos += b.vel * dt;
        b.life -= dt;
        if b.life <= 0.0 {
            return false;
        }
        if (php - b.pos).length() < BULLET_HIT_DIST {
            // Mid-barrel-roll you snap out of the round's path — it whistles past
            // harmlessly instead of striking home.
            if !dodging {
                struck = true;
            }
            return false; // consume the tracer either way (dodged or hit)
        }
        true
    });
    // At most one hit per grace window, so a cluster of tracers can't chain-kill.
    if struck && g.hit_grace <= 0.0 {
        apply_damage(g);
        g.hit_grace = HIT_GRACE;
        if g.hp <= 0.0 {
            enter_crash(g);
        }
    }
}

/// End the run outright (flying into terrain or ramming a jet) — no dive, just
/// the impact.
fn end_run(g: &mut Game, reason: &'static str) {
    if g.phase != Phase::Dead {
        g.phase = Phase::Dead;
        g.over = true;
        g.reason = reason;
        g.hp = g.hp.max(0.0);
    }
}

fn update_enemies(
    g: &mut Game,
    dt: f32,
    fwd: Vec3,
    r_ax: Vec3,
    u_ax: Vec3,
    player_vel: Vec3,
) -> Vec<Bullet> {
    let player_pos = g.pos;
    let mut collided = false;
    let mut new_bullets: Vec<Bullet> = Vec::new();

    for e in g.enemies.iter_mut() {
        if let Some(t) = e.exploding.as_mut() {
            *t += dt;
            // Once the fireball has played out we leave it marked dead; the retain
            // after this loop drops it for good, so a kill actually thins the round.
            continue;
        }

        e.flash = (e.flash - dt).max(0.0);
        e.spark = (e.spark - dt).max(0.0);

        let to_player = player_pos - e.pos;
        let dist = to_player.length().max(0.001);
        let rel = e.pos - player_pos;

        // Collision against the player's rolled cross (wings + fuselage/fin).
        // Only while the jet is sweeping through your forward slice; banking
        // moves the bars so a lined-up jet can miss.
        let fdist = rel.dot(fwd);
        if fdist.abs() < PASS_DEPTH {
            let a = rel.dot(r_ax).abs(); // across the wings
            let b = rel.dot(u_ax).abs(); // along the fin
            let core = ENEMY_CORE;
            let hit_wing = a < PLAYER_WING_HALF + core && b < PLAYER_WING_THICK + core;
            let hit_body = a < PLAYER_BODY_HALF + core && b < PLAYER_FIN_HALF + core;
            if hit_wing || hit_body {
                e.exploding = Some(0.0);
                collided = true;
                continue;
            }
        }

        // --- Dogfight state machine -------------------------------------------
        // Ingress → (merge) → Extend → Reposition → Ingress, so a bogey flies real
        // slashing passes and has to turn around before it can threaten you again,
        // instead of parking on your tail and hosing you down.
        let heading = e.heading();
        let los = to_player / dist; // unit line-of-sight to the player
        let nose_on = heading.dot(los); // +1 = pointing right at you, -1 = away
        e.state_t += dt;

        match e.state {
            AiState::Ingress => {
                // The merge: close enough, or it has overshot so you're now behind
                // its nose — either way the pass is made; blow through and extend.
                if dist < ENEMY_MERGE_DIST || nose_on < -0.1 {
                    e.state = AiState::Extend;
                    e.state_t = 0.0;
                }
            }
            AiState::Extend => {
                // Keep bleeding away until it has spent a little time extending AND
                // opened real separation — only then will it crank back around.
                if e.state_t > ENEMY_EXTEND_SECS && dist > ENEMY_EXTEND_DIST {
                    e.state = AiState::Reposition;
                    e.state_t = 0.0;
                    e.pass_side = -e.pass_side; // re-attack from the other side
                }
            }
            AiState::Reposition => {
                // Finished the turn once its nose is back around onto you and it's
                // no longer right on top of you.
                if nose_on > ENEMY_REENGAGE_CONE && dist > ENEMY_MERGE_DIST * 1.5 {
                    e.state = AiState::Ingress;
                    e.state_t = 0.0;
                }
            }
        }

        // Steering per state.
        let (desired, turn) = match e.state {
            AiState::Ingress => {
                // Aim at a point off to one side of you so it slices past instead of
                // boring in to ram — a proper gun pass.
                let perp = los.cross(Vec3::Y).normalize_or_zero();
                let aim = player_pos + perp * (ENEMY_PASS_OFFSET * e.pass_side);
                (aim - e.pos, ENEMY_TURN_RATE * dt)
            }
            AiState::Extend => {
                // Hold heading away from you (only a lazy wander) to open the range.
                (heading, ENEMY_TURN_RATE * ENEMY_EXTEND_TURN * dt)
            }
            AiState::Reposition => {
                // Haul it back around toward you to set up the next pass.
                (to_player, ENEMY_TURN_RATE * dt)
            }
        };
        let new_dir = rotate_toward(e.vel, desired, turn);
        e.vel = new_dir * e.speed;
        e.pos += e.vel * dt;

        // Guns: only on an ingress/attack, only when the nose is actually pointed
        // at you and you're in range. It cannot fire while extending or turning
        // around after a pass — it has to earn another shot.
        e.fire_cd -= dt;
        if e.state == AiState::Ingress
            && nose_on > ENEMY_FIRE_CONE
            && dist < ENEMY_FIRE_RANGE
            && e.fire_cd <= 0.0
        {
            let lead = dist / BULLET_SPEED;
            let aim = player_pos + player_vel * lead;
            let dir = (aim - e.pos).try_normalize().unwrap_or(fwd);
            new_bullets.push(Bullet {
                pos: e.pos,
                vel: dir * BULLET_SPEED,
                life: BULLET_LIFE,
            });
            e.fire_cd = rand::gen_range(ENEMY_FIRE_CD_MIN, ENEMY_FIRE_CD_MAX);
            e.flash = 0.06;
        }

        // The enemy can fly itself into the ground.
        if e.pos.y <= GROUND_Y {
            e.pos.y = GROUND_Y;
            e.exploding = Some(0.0);
            continue;
        }

        // Only recycle a bogey that is genuinely gone — well behind you AND far
        // off. While it's extending or turning back we let it run, so it can come
        // around for another pass instead of popping a fresh jet in front of you.
        let ahead = (e.pos - player_pos).dot(fwd);
        if ahead < -DESPAWN_BEHIND
            && dist > ENEMY_EXTEND_DIST * 1.7
            && e.state != AiState::Reposition
        {
            *e = Enemy::spawn(player_pos, fwd);
        }
    }

    // Drop jets whose death throes have finished — they're cleared from the round.
    g.enemies.retain(|e| e.exploding.is_none_or(|t| t <= 0.6));

    if collided {
        end_run(g, "MIDAIR COLLISION");
    }
    new_bullets
}

/// Rotate unit-ish vector `cur` toward `target` by at most `max` radians.
fn rotate_toward(cur: Vec3, target: Vec3, max: f32) -> Vec3 {
    let cur = cur.try_normalize().unwrap_or(Vec3::Z);
    let target = match target.try_normalize() {
        Some(t) => t,
        None => return cur,
    };
    let d = cur.dot(target).clamp(-1.0, 1.0);
    let ang = d.acos();
    if !ang.is_finite() || ang <= max {
        return target;
    }
    let axis = cur.cross(target).try_normalize().unwrap_or(Vec3::Y);
    let (s, c) = max.sin_cos();
    // Rodrigues rotation of `cur` about `axis` by `max`.
    cur * c + axis.cross(cur) * s + axis * axis.dot(cur) * (1.0 - c)
}

fn fire_guns(g: &mut Game) {
    for e in g.enemies.iter_mut() {
        if e.exploding.is_some() {
            continue;
        }
        let rel = e.pos - g.pos;
        if let Some((sx, sy, r)) = project(rel, g.yaw, g.pitch) {
            let d = ((sx - CX).powi(2) + (sy - CY).powi(2)).sqrt();
            if d < r + AIM_ASSIST {
                e.hp -= 1.0;
                e.spark = 0.09;
                if e.hp <= 0.0 {
                    e.exploding = Some(0.0);
                    g.score += 100;
                    g.kills += 1;
                }
            }
        }
    }
}
