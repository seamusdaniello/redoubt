//! Game state and per-frame update: input, true-3-D flight, enemy flight,
//! gunnery, and the crashes (into the ground or into enemy jets).

use crate::config::*;
use crate::enemy::{forward, project, Enemy};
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
    pub left_wing: f32,
    pub right_wing: f32,
    pub canopy: f32, // shattered glass -> cockpit ices over
    pub engine: f32, // smoke + lost thrust
}

/// What part of a sortie we're in: the scramble climb out of Severomorsk, free
/// flight, the out-of-control death dive, or the final rest on the seabed.
#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Liftoff,
    Flying,
    Crashing,
    Dead,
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
    pub speed: f32, // airspeed in km/h (drives the readout and world motion)
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>, // enemy tracers in flight
    pub missiles: Vec<Missile>, // your missiles in flight
    pub icebergs: Vec<Feature>,
    pub score: i32,
    pub kills: i32,
    pub ammo_missiles: i32, // loaded missiles ready to fire
    pub awarded_missiles: i32, // how many we've granted so far
    pub hp: f32,
    pub dmg: Damage,
    pub ice: f32, // cockpit icing, 0..1 — grows over time once the glass is shot
    pub hit_grace: f32, // i-frames after a hit
    pub shake: f32, // current camera-shake intensity
    pub fire_cooldown: f32,
    pub muzzle: f32,
    pub missile_t: f32, // thumb-press timer after firing a missile
    pub over: bool,
    pub reason: &'static str, // why the run ended
    pub time_mode: TimeMode,
    pub clock: f32, // 0..1 over a full day
    pub elapsed: f32, // seconds survived (drives the waves)
    pub sensitivity: f32, // steering sensitivity multiplier (set from the app)
    pub phase: Phase,
    pub liftoff_t: f32, // seconds into the scramble climb
    pub crash_t: f32, // seconds into the death dive
    pub death_t: f32, // seconds since the final impact (drives the cockpit fire)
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
            hit_grace: 0.0,
            shake: 0.0,
            fire_cooldown: 0.0,
            muzzle: 0.0,
            missile_t: 0.0,
            over: false,
            reason: "",
            time_mode: TimeMode::Sunrise,
            clock: SUNRISE_FROM,
            elapsed: 0.0,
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

pub fn update(g: &mut Game, dt: f32) {
    // Time of day: cycle presets with T; the Sunrise mode animates the clock.
    // Runs in every phase so the sunrise keeps advancing through the scramble.
    if is_key_pressed(KeyCode::T) {
        g.time_mode = g.time_mode.next();
        g.clock = g.time_mode.fixed_clock();
    }
    if g.time_mode == TimeMode::Sunrise {
        let speed = (SUNRISE_TO - SUNRISE_FROM) / SUNRISE_SECS;
        g.clock = (g.clock + speed * dt).min(SUNRISE_TO);
    }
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
        Phase::Flying => {}
    }

    g.elapsed += dt;
    g.hit_grace = (g.hit_grace - dt).max(0.0);

    // --- Altitude effects: the air thins as you climb ---
    // Thinner air = less lift, so turns widen and go mushy up high; less thrust,
    // so sustained speed and climb fall off toward the service ceiling.
    let rho = g.air_density();
    let norm_rho = ((rho - DENSITY_MIN) / (1.0 - DENSITY_MIN)).clamp(0.0, 1.0);
    let mut turn_fac = TURN_ALT_FLOOR + (1.0 - TURN_ALT_FLOOR) * norm_rho;
    let thrust_fac = THRUST_ALT_FLOOR + (1.0 - THRUST_ALT_FLOOR) * norm_rho;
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

    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
    let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);

    // Left/right is yaw normally, but roll (bank) while holding Shift.
    let mut rolling = false;
    if shift {
        if left {
            g.roll -= ROLL_RATE * turn_fac * dt;
            rolling = true;
        }
        if right {
            g.roll += ROLL_RATE * turn_fac * dt;
            rolling = true;
        }
    } else {
        if left {
            g.yaw -= YAW_RATE * g.sensitivity * turn_fac * dt;
        }
        if right {
            g.yaw += YAW_RATE * g.sensitivity * turn_fac * dt;
        }
    }
    // Wings auto-level when you're not actively banking.
    if !rolling {
        g.roll = approach(g.roll, 0.0, ROLL_LEVEL * dt);
    }
    // A damaged wing drags you into an unwanted bank you must fight.
    g.roll += (g.dmg.right_wing - g.dmg.left_wing) * ROLL_BIAS_K * dt;

    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        g.pitch += PITCH_RATE * g.sensitivity * turn_fac * dt;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        g.pitch -= PITCH_RATE * g.sensitivity * turn_fac * dt;
    }
    g.pitch = g.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);

    // Airspeed: diving builds speed, climbing bleeds it, dragging back toward
    // cruise — a damaged engine loses thrust, and so does thin air up high.
    let eng = 1.0 - g.dmg.engine * ENGINE_SPEED_LOSS;
    g.speed += -g.pitch * DIVE_ACCEL * dt;
    g.speed = approach(g.speed, CRUISE_SPEED * eng * thrust_fac, 60.0 * dt).clamp(SPEED_MIN * eng * 0.7, SPEED_MAX * eng);
    // Compressibility drag: you can't push past the altitude's Mach limit.
    let mach_limit_speed = MACH_LIMIT * sos;
    if g.speed > mach_limit_speed {
        g.speed -= (g.speed - mach_limit_speed) * 2.0 * dt;
    }

    // Fly the jet forward through the world, with altitude-aware vertical motion.
    let fwd = forward(g.yaw, g.pitch);
    let step = fwd * (g.speed * SPEED_TO_UNITS) * dt;
    g.pos.x += step.x;
    g.pos.z += step.z;
    let mut dy = step.y;
    // Service ceiling: climb fades toward zero as you approach it.
    if dy > 0.0 && g.pos.y > SERVICE_CEILING {
        let over = ((g.pos.y - SERVICE_CEILING) / (CEILING_Y - SERVICE_CEILING)).clamp(0.0, 1.0);
        dy *= 1.0 - over;
    }
    // Stall: too slow to hold the air up, so you sink.
    if g.speed < stall {
        dy -= (stall - g.speed) / stall * STALL_SINK * SPEED_TO_UNITS * dt;
    }
    g.pos.y += dy;

    // Ground / ceiling.
    if g.pos.y <= GROUND_Y {
        g.pos.y = GROUND_Y;
        end_run(g, "SLAMMED INTO THE ICE");
    }
    if g.pos.y > CEILING_Y {
        g.pos.y = CEILING_Y;
    }

    g.fire_cooldown = (g.fire_cooldown - dt).max(0.0);
    g.muzzle = (g.muzzle - dt).max(0.0);
    g.missile_t = (g.missile_t - dt).max(0.0);
    if is_key_down(KeyCode::Space) && g.fire_cooldown <= 0.0 {
        g.fire_cooldown = FIRE_COOLDOWN;
        g.muzzle = 0.05;
        g.shake = (g.shake + GUN_RECOIL).min(SHAKE_MAX); // cannon recoil kick
        fire_guns(g);
    }
    // Missiles: M fires a loaded one at the best target ahead.
    if is_key_pressed(KeyCode::M) && g.ammo_missiles > 0 {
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

    // Survival waves: keep topping the sky up as time passes.
    let target = (START_ENEMIES + (g.elapsed / WAVE_SECS) as usize).min(ENEMY_CAP);
    while g.enemies.len() < target {
        g.enemies.push(Enemy::spawn(g.pos, fwd));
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
    let base_shake = speed_buzz + ((40.0 - g.hp).max(0.0) / 40.0) * 3.0 + g.dmg.engine * 2.0 + buffet * 4.5;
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
    crate::terrain::update(&mut g.icebergs, g.pos);

    if g.pos.y >= START_ALT || t > LIFTOFF_MAX_SECS {
        g.pos.y = g.pos.y.max(START_ALT);
        g.phase = Phase::Flying;
        g.speed = CRUISE_SPEED;
        g.shake = 0.0;
        // Now that we're up, the US jets scramble to meet us.
        let fwd = forward(g.yaw, g.pitch);
        for _ in 0..START_ENEMIES {
            g.enemies.push(Enemy::spawn(g.pos, fwd));
        }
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
    let worst = d.engine.max(d.left_wing).max(d.right_wing).max(d.canopy);
    // `crash_pitch` is the target dive attitude (negative = nose down).
    if worst <= 0.0 || (d.engine >= d.left_wing && d.engine >= d.right_wing && d.engine >= d.canopy) {
        // Engine out: a sickening flat spin — nose only moderately down, fast spin.
        g.crash_roll = 2.8;
        g.crash_yaw = 2.0;
        g.crash_pitch = -0.5;
        g.reason = "ENGINE OUT - FLAT SPIN";
    } else if d.right_wing >= d.left_wing && d.right_wing >= d.canopy {
        g.crash_roll = 4.6; // snap to starboard
        g.crash_yaw = 0.8;
        g.crash_pitch = -1.2; // steep
        g.reason = "STARBOARD WING GONE";
    } else if d.left_wing >= d.canopy {
        g.crash_roll = -4.6; // snap to port
        g.crash_yaw = -0.8;
        g.crash_pitch = -1.2;
        g.reason = "PORT WING GONE";
    } else {
        // Canopy / cockpit hit: nose tips right over into a near-vertical plunge.
        g.crash_roll = 1.8;
        g.crash_yaw = 0.4;
        g.crash_pitch = -CRASH_PITCH_FLOOR;
        g.reason = "NO CONTROL - GOING DOWN";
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
        g.pos.y = GROUND_Y;
        g.phase = Phase::Dead;
        g.over = true;
    }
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
        if best.map_or(true, |(d, _)| dist < d) {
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
            if target.map_or(true, |(bd, _)| d < bd) {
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

/// Apply one hit: hull damage, a jolt, and a hit location with its own effect.
fn apply_damage(g: &mut Game) {
    g.hp -= BULLET_DMG;
    g.shake = (g.shake + SHAKE_ON_HIT).min(SHAKE_MAX);
    let roll = rand::gen_range(0.0, 1.0);
    if roll < 0.28 {
        g.dmg.canopy = (g.dmg.canopy + 0.34).min(1.0);
    } else if roll < 0.5 {
        g.dmg.right_wing = (g.dmg.right_wing + 0.34).min(1.0);
    } else if roll < 0.72 {
        g.dmg.left_wing = (g.dmg.left_wing + 0.34).min(1.0);
    } else {
        g.dmg.engine = (g.dmg.engine + 0.3).min(1.0);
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
    let mut struck = false;
    g.bullets.retain_mut(|b| {
        b.pos += b.vel * dt;
        b.life -= dt;
        if b.life <= 0.0 {
            return false;
        }
        if (php - b.pos).length() < BULLET_HIT_DIST {
            struck = true; // consume the tracer either way
            return false;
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

fn update_enemies(g: &mut Game, dt: f32, fwd: Vec3, r_ax: Vec3, u_ax: Vec3, player_vel: Vec3) -> Vec<Bullet> {
    let player_pos = g.pos;
    let mut collided = false;
    let mut new_bullets: Vec<Bullet> = Vec::new();

    for e in g.enemies.iter_mut() {
        if let Some(t) = e.exploding.as_mut() {
            *t += dt;
            if *t > 0.6 {
                *e = Enemy::spawn(player_pos, fwd);
            }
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

        // Enemy guns: fire at your (led) position when in range.
        e.fire_cd -= dt;
        if e.fire_cd <= 0.0 && dist < ENEMY_FIRE_RANGE {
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

        // Pick a fresh attack vector every so often: a point offset from the
        // player, so the enemy slashes past at an angle instead of boring
        // straight in. Up close it commits directly at you.
        e.retime -= dt;
        if e.retime <= 0.0 {
            let mut t = player_pos
                + vec3(
                    rand::gen_range(-TARGET_SPREAD, TARGET_SPREAD),
                    rand::gen_range(-TARGET_VSPREAD, TARGET_VSPREAD),
                    rand::gen_range(-TARGET_SPREAD, TARGET_SPREAD),
                );
            t.y = t.y.max(GROUND_Y + 150.0);
            e.target = t;
            e.retime = rand::gen_range(RETARGET_MIN, RETARGET_MAX);
        }
        // Three tiers of intent:
        //  - far out: fly the assigned attack vector (a pass offset from you);
        //  - closing: press straight in to threaten and shoot;
        //  - danger-close: break off — steer to slide *past* you, not through you,
        //    like a real pilot avoiding a collision while still buzzing you.
        let (desired, turn) = if dist < AVOID_DIST {
            // Perpendicular offset of the enemy from your line of sight; aim beside
            // you along it so the pass clears your silhouette.
            let rel = e.pos - player_pos;
            let mut perp = rel - fwd * rel.dot(fwd);
            if perp.length_squared() < 1.0 {
                perp = r_ax; // dead ahead: pick a side so it doesn't split you
            }
            let aim = player_pos + perp.normalize_or_zero() * AVOID_MISS;
            (aim - e.pos, ENEMY_TURN_RATE * AVOID_TURN_MULT * dt)
        } else if dist < PRESS_RANGE {
            (to_player, ENEMY_TURN_RATE * dt)
        } else {
            (e.target - e.pos, ENEMY_TURN_RATE * dt)
        };

        // Steer the velocity toward the desired direction, limited by turn rate.
        let new_dir = rotate_toward(e.vel, desired, turn);
        e.vel = new_dir * e.speed;
        e.pos += e.vel * dt;

        // The enemy can fly itself into the ground.
        if e.pos.y <= GROUND_Y {
            e.pos.y = GROUND_Y;
            e.exploding = Some(0.0);
            continue;
        }

        // Once it's well behind us and clear, it's gone — send in a new one.
        let ahead = (e.pos - player_pos).dot(fwd);
        if ahead < -DESPAWN_BEHIND && dist > 400.0 {
            *e = Enemy::spawn(player_pos, fwd);
        }
    }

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
