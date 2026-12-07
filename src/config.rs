//! Resolution and gameplay tuning. Change these numbers to re-feel the game —
//! none of them require touching the rendering or logic code.

// ---- Internal render resolution --------------------------------------------
// The whole game is drawn into an RWI x RHI buffer, then scaled up with
// nearest-neighbour filtering for fat pixels. The NES was 256x240; we render at
// a multiple of it — "an NES with 16 GB" — so there's room for real detail while
// keeping hard, flat pixels. PX is one "design pixel" in buffer pixels: author
// sizes in NES units and multiply by PX to stay resolution-independent.
pub const RES_SCALE: f32 = 2.0; // bump to 3.0 for even more pixels
pub const RWI: u32 = (256.0 * RES_SCALE) as u32;
pub const RHI: u32 = (240.0 * RES_SCALE) as u32;
pub const RW: f32 = RWI as f32;
pub const RH: f32 = RHI as f32;
pub const PX: f32 = RES_SCALE; // 1 NES pixel = this many buffer pixels

// Screen center and the "focal length" used to project the 3-D world. A bigger
// FOCAL zooms in (narrower field of view); smaller zooms out (wider view).
pub const CX: f32 = RW * 0.5;
pub const CY: f32 = RH * 0.5;
pub const FOCAL: f32 = RH * 0.72;

// ---- Flight feel -----------------------------------------------------------
// YAW/PITCH rates are the *base* steering speed; the player's sensitivity
// setting (SENS_*, adjustable in-game with -/=) scales them at runtime.
pub const YAW_RATE: f32 = 0.85; // radians/sec when turning left/right
pub const PITCH_RATE: f32 = 0.70; // radians/sec when climbing/diving
pub const PITCH_LIMIT: f32 = 0.6; // clamp so the horizon never flips
pub const ROLL_RATE: f32 = 1.8; // radians/sec when banking (Shift + left/right)
pub const ROLL_LEVEL: f32 = 0.7; // radians/sec the wings auto-level when hands-off

// Steering sensitivity multiplier (applies to yaw & pitch), tweakable live.
pub const SENS_DEFAULT: f32 = 1.0;
pub const SENS_MIN: f32 = 0.4;
pub const SENS_MAX: f32 = 2.0;
pub const SENS_STEP: f32 = 0.1;

// ---- Flight model (true 3-D: the jet actually moves through the world) ------
// Everything is in meters. The player flies forward along its heading; altitude
// is just position.y, so diving into the deck or climbing is real.
pub const CRUISE_SPEED: f32 = 900.0; // km/h the jet settles toward
pub const SPEED_MIN: f32 = 480.0;
pub const SPEED_MAX: f32 = 1150.0;
pub const DIVE_ACCEL: f32 = 170.0; // km/h per sec gained in a full dive
pub const SPEED_TO_UNITS: f32 = 0.18; // world meters/sec per km/h of airspeed
pub const START_ALT: f32 = 800.0; // meters — low enough to see the ice
pub const GROUND_Y: f32 = 0.0; // crash below this altitude
pub const CEILING_Y: f32 = 14000.0; // soft ceiling
pub const LOW_ALT_WARN: f32 = 250.0; // "PULL UP" warning below this

// ---- Liftoff sequence (scramble from Severomorsk) --------------------------
pub const LIFTOFF_ROLL_SECS: f32 = 2.3; // ground roll before rotation
pub const LIFTOFF_ROTATE_RATE: f32 = 0.6; // rad/sec the nose pitches up on rotation
pub const LIFTOFF_CLIMB_PITCH: f32 = 0.42; // held climb attitude (rad)
pub const LIFTOFF_CLIMB_RATE: f32 = 230.0; // meters/sec of climb once airborne
pub const LIFTOFF_MAX_SECS: f32 = 12.0; // safety cap -> hand over to free flight
pub const LIFTOFF_EYE: f32 = 6.0; // cockpit eye height on the deck (so you see the strip)

// ---- Crash / death dive ----------------------------------------------------
// When you're shot down you lose control and spiral in; the exact tumble depends
// on where you were hit worst.
pub const CRASH_SPEED_GAIN: f32 = 260.0; // km/h per sec gained in the death dive
pub const CRASH_SHAKE: f32 = 8.0; // sustained shake while going down
pub const CRASH_PITCH_RATE: f32 = 1.3; // rad/sec the nose drops toward its dive attitude
pub const CRASH_PITCH_FLOOR: f32 = 1.55; // steepest nose-down allowed (near vertical)

// ---- Altitude / air density ------------------------------------------------
// Air thins with height (density ~ exp(-alt / SCALE_HEIGHT)). Thinner air means
// less thrust, less lift (wider/mushier turns) and eventually a service ceiling.
// Numbers are gameplay-tuned, not exact ISA, but behave the right way.
pub const SCALE_HEIGHT: f32 = 8500.0; // meters; density ~halves every ~5.9 km
pub const DENSITY_MIN: f32 = 0.18; // density floor at the top of the climb
pub const SERVICE_CEILING: f32 = 13000.0; // climb fades out approaching this (< CEILING_Y)
pub const TURN_ALT_FLOOR: f32 = 0.45; // fraction of turn rate left in the thinnest air
pub const THRUST_ALT_FLOOR: f32 = 0.60; // fraction of thrust-driven cruise left up high
pub const STALL_SINK: f32 = 170.0; // m/s-ish sink when below stall speed

// Coffin corner: stall speed rises and the speed of sound falls with altitude,
// so the safe band between stalling and compressibility narrows up high.
pub const STALL_SPEED_SL: f32 = 320.0; // km/h stall speed at sea level
pub const STALL_ALT_GAIN: f32 = 180.0; // km/h added to stall near the ceiling
pub const MACH_KMH_SL: f32 = 1225.0; // speed of sound at the deck (km/h)
pub const MACH_KMH_ALT: f32 = 1060.0; // speed of sound up high (colder air, km/h)
pub const MACH_BUFFET: f32 = 0.86; // compressibility buffet begins at this Mach
pub const MACH_LIMIT: f32 = 0.92; // hard Mach limit — controls stiffen, drag spikes

// ---- Terrain: bergs + pack-ice patches -------------------------------------
pub const ICEBERG_COUNT: usize = 26; // tall ice/rock formations
pub const ICEBERG_MIN_SIZE: f32 = 20.0; // height in meters
pub const ICEBERG_MAX_SIZE: f32 = 320.0; // big tabular bergs now tower
pub const ICEBERG_FIELD_MIN: f32 = 250.0; // nearest an iceberg spawns initially
pub const ICEBERG_RECYCLE_DIST: f32 = 5500.0; // recycle once this far away
pub const ICEBERG_RING_MIN: f32 = 2800.0; // respawn ring around you
pub const ICEBERG_RING_MAX: f32 = 4800.0;

// Soviet flags planted all over the ice (blatant period dressing). They crowd
// in closer than bergs so the ground is peppered with red banners.
pub const FLAG_COUNT: usize = 46;
pub const FLAG_HEIGHT_MIN: f32 = 14.0; // pole height, meters
pub const FLAG_HEIGHT_MAX: f32 = 24.0;
pub const FLAG_FIELD_MIN: f32 = 110.0; // nearest a flag spawns

// Flat features painted on the sea surface: open-water polynyas, leads, floes.
pub const PATCH_COUNT: usize = 90;
pub const PATCH_RING_MIN: f32 = 150.0;
pub const PATCH_RING_MAX: f32 = 7200.0;
pub const PATCH_RECYCLE_DIST: f32 = 8200.0;

// ---- Minimap / radar scope -------------------------------------------------
pub const MINIMAP_RANGE: f32 = 3400.0; // meters mapped to the scope edge
pub const MINIMAP_CLOSE: f32 = 650.0; // blip turns red & blinks inside this
pub const MINIMAP_REAR_WARN: f32 = 1200.0; // a contact behind you within this trips the rear alert

// ---- Survival waves --------------------------------------------------------
pub const START_ENEMIES: usize = 2; // airborne at the start
pub const ENEMY_CAP: usize = 9; // most that can be in the air at once
pub const WAVE_SECS: f32 = 16.0; // another jet joins the fight every ~this often

// ---- Combat / enemies ------------------------------------------------------
pub const ENEMY_RADIUS: f32 = 14.0; // real-ish wingspan, drives sprite scale
pub const FIRE_COOLDOWN: f32 = 0.16; // seconds between shots
pub const AIM_ASSIST: f32 = 6.0; // extra pixels of hit forgiveness
pub const NEAR_PLANE: f32 = 8.0; // view clip distance (meters)

// Where enemies appear and how they fly.
pub const SPAWN_MIN: f32 = 1600.0; // meters ahead
pub const SPAWN_MAX: f32 = 3200.0;
pub const SPAWN_SPREAD: f32 = 520.0; // lateral scatter
pub const SPAWN_VSPREAD: f32 = 260.0; // vertical scatter
pub const DESPAWN_BEHIND: f32 = 60.0; // respawn once this far behind you
pub const ENEMY_HP: f32 = 3.0; // gun hits to kill (health bar shows after first)

// Enemy guns (they shoot back).
pub const ENEMY_FIRE_RANGE: f32 = 1500.0; // meters
pub const ENEMY_FIRE_CD_MIN: f32 = 1.1; // seconds between an enemy's shots
pub const ENEMY_FIRE_CD_MAX: f32 = 2.6;
pub const BULLET_SPEED: f32 = 520.0; // m/s
pub const BULLET_LIFE: f32 = 6.0; // seconds before a tracer fizzles
pub const BULLET_HIT_DIST: f32 = 16.0; // meters from you that counts as a hit
pub const BULLET_DMG: f32 = 8.0;
pub const HIT_GRACE: f32 = 0.6; // i-frames after a hit, so a tracer cluster is one hit

// ---- Collision silhouette --------------------------------------------------
// Your jet is a cross (wings + fuselage/fin), oriented by ROLL. An incoming jet
// only hits what the silhouette actually covers — so banking slides your wings
// off a jet lined up to ram you. All in meters.
pub const PLAYER_WING_HALF: f32 = 12.0; // half wingspan
pub const PLAYER_WING_THICK: f32 = 2.5; // wing chord (vertical extent)
pub const PLAYER_BODY_HALF: f32 = 2.5; // fuselage half-width
pub const PLAYER_FIN_HALF: f32 = 5.0; // fin/fuselage half-height
pub const ENEMY_CORE: f32 = 4.0; // incoming jet's hittable radius
pub const PASS_DEPTH: f32 = 16.0; // forward window (meters) in which a pass can strike

// ---- Missiles --------------------------------------------------------------
pub const MISSILE_PER_KILLS: i32 = 5; // earn one every N gun kills
pub const MISSILE_MAX: i32 = 3; // most you can carry
pub const MISSILE_SPEED: f32 = 950.0; // m/s
pub const MISSILE_RANGE: f32 = 2400.0; // max lock range ahead of you
pub const MISSILE_TURN: f32 = 2.6; // homing agility (rad/s)
pub const MISSILE_KILL_DIST: f32 = 40.0; // detonation radius (100% kill)
pub const MISSILE_LIFE: f32 = 5.0;

// ---- Battle damage & shake -------------------------------------------------
pub const SHAKE_ON_HIT: f32 = 5.0; // jolt added when you take a hit
pub const SHAKE_DECAY: f32 = 7.0; // how fast a jolt settles
pub const SHAKE_MAX: f32 = 10.0; // clamp (NES px of camera throw)
pub const IDLE_SHAKE: f32 = 0.35; // constant engine rumble so the cockpit always buzzes
pub const GUN_RECOIL: f32 = 0.9; // small camera kick each time the cannons fire
pub const ROLL_BIAS_K: f32 = 0.9; // wing damage -> unwanted bank (rad/s per unit)
pub const ENGINE_SPEED_LOSS: f32 = 0.30; // fraction of top speed lost at full engine damage
pub const ICE_GROWTH: f32 = 0.045; // per second: once the glass is shot, ice keeps spreading

// Dogfight AI: enemies fly attack passes (so you see them from every angle)
// rather than flying straight at you.
pub const ENEMY_SPEED_MIN: f32 = 120.0; // m/s
pub const ENEMY_SPEED_MAX: f32 = 185.0;
pub const ENEMY_TURN_RATE: f32 = 1.7; // radians/sec they can bank/steer
pub const RETARGET_MIN: f32 = 1.4; // secs between picking new attack vectors
pub const RETARGET_MAX: f32 = 3.4;
pub const TARGET_SPREAD: f32 = 440.0; // how far off your position they aim a pass
pub const TARGET_VSPREAD: f32 = 260.0;
pub const PRESS_RANGE: f32 = 320.0; // inside this they commit straight at you
pub const AVOID_DIST: f32 = 200.0; // closer than this they break off to pass beside you
pub const AVOID_MISS: f32 = 95.0; // meters to the side they aim when breaking off
pub const AVOID_TURN_MULT: f32 = 2.4; // extra agility while breaking off a collision

// ---- Time of day -----------------------------------------------------------
// The clock runs 0..1 over a full day (0 = midnight, 0.5 = noon). By default the
// game opens in a dynamic "sunrise": the clock climbs from FROM to TO, lightening
// everything, then holds. Press T in-game to cycle fixed presets.
pub const SUNRISE_FROM: f32 = 0.16; // pre-dawn start
pub const SUNRISE_TO: f32 = 0.60; // settles at midday
pub const SUNRISE_SECS: f32 = 85.0; // real seconds for the full sunrise

// ---- Window ----------------------------------------------------------------
// Start fullscreen (press F to toggle). The blit integer-scales and letterboxes
// to whatever the real window/display size is, so this is just a starting point.
pub const FULLSCREEN: bool = true;
pub const WINDOW_W: i32 = 1280;
pub const WINDOW_H: i32 = 1200;
