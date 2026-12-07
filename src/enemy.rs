//! Enemy jets in true 3-D world space with a dogfight AI (they fly attack passes
//! rather than straight at you, so you see them from every angle), plus the
//! projection that places a world point into the cockpit view.

use crate::config::*;
use macroquad::prelude::*;

pub struct Enemy {
    pub pos: Vec3,    // absolute world position (meters)
    pub vel: Vec3,    // current velocity (m/s); its direction is the heading
    pub target: Vec3, // world point the enemy is currently flying toward
    pub retime: f32,  // seconds until it picks a new attack vector
    pub speed: f32,   // cruise speed (m/s)
    pub hp: f32,
    pub fire_cd: f32, // seconds until it next shoots at you
    pub flash: f32,   // muzzle-flash timer
    pub spark: f32,   // hit-spark timer
    pub exploding: Option<f32>, // Some(t) counts up while the wreck burns
}

impl Enemy {
    /// Spawn a fresh contact ahead of the player, initially pointed at them.
    pub fn spawn(player_pos: Vec3, fwd: Vec3) -> Self {
        let range = rand::gen_range(SPAWN_MIN, SPAWN_MAX);
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(fwd).normalize_or_zero();
        let mut pos = player_pos
            + fwd * range
            + right * rand::gen_range(-SPAWN_SPREAD, SPAWN_SPREAD)
            + up * rand::gen_range(-SPAWN_VSPREAD, SPAWN_VSPREAD);
        pos.y = pos.y.max(GROUND_Y + 300.0);

        let speed = rand::gen_range(ENEMY_SPEED_MIN, ENEMY_SPEED_MAX);
        let heading = (player_pos - pos).try_normalize().unwrap_or(fwd);
        Enemy {
            pos,
            vel: heading * speed,
            target: player_pos,
            retime: rand::gen_range(RETARGET_MIN, RETARGET_MAX),
            speed,
            hp: ENEMY_HP,
            fire_cd: rand::gen_range(ENEMY_FIRE_CD_MIN, ENEMY_FIRE_CD_MAX),
            flash: 0.0,
            spark: 0.0,
            exploding: None,
        }
    }

    /// Current unit heading (facing) — the direction the jet is pointing.
    pub fn heading(&self) -> Vec3 {
        self.vel.try_normalize().unwrap_or(Vec3::Z)
    }
}

/// Unit forward vector for a given heading (yaw about Y, pitch up = +Y).
pub fn forward(yaw: f32, pitch: f32) -> Vec3 {
    vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos())
}

/// Project a player-relative point (`rel = enemy.pos - player.pos`) into low-res
/// screen space. Roll is applied by rotating the camera, so only yaw and pitch
/// are handled here. Returns `(screen_x, screen_y, radius)` if in front of us.
pub fn project(rel: Vec3, yaw: f32, pitch: f32) -> Option<(f32, f32, f32)> {
    let (ys, yc) = yaw.sin_cos();
    let x1 = rel.x * yc - rel.z * ys;
    let z1 = rel.x * ys + rel.z * yc;

    let (ps, pc) = pitch.sin_cos();
    let y2 = rel.y * pc - z1 * ps;
    let z2 = rel.y * ps + z1 * pc;

    if z2 <= NEAR_PLANE {
        return None;
    }
    let sx = CX + FOCAL * x1 / z2;
    let sy = CY - FOCAL * y2 / z2;
    let r = FOCAL * ENEMY_RADIUS / z2;
    Some((sx, sy, r))
}
