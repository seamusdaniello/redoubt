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
pub const PITCH_RATE: f32 = 0.70; // radians/sec when climbing/diving
pub const PITCH_LIMIT: f32 = 0.6; // clamp so the horizon never flips
pub const INVERT_PITCH: bool = true; // inverted stick: push down = nose up, push up = nose down
pub const ROLL_RATE: f32 = 2.0; // radians/sec when banking (lateral stick)
pub const ROLL_LEVEL: f32 = 0.7; // radians/sec the wings auto-level when hands-off

// Bank-to-turn flight: lateral input banks the wings, and a banked wing turns the
// jet (the horizontal component of lift), tightened by pulling back — so to turn
// right you roll right and pull, like a real aeroplane, instead of flat-yawing.
pub const BANK_LIMIT: f32 = 0.42; // max bank angle (rad, ~24°) — a lean into the turn, not a spin
pub const BANK_TURN_BASE: f32 = 0.95; // yaw rate (rad/s) at full bank — turns in the bank direction
pub const PULL_TURN_GAIN: f32 = 0.85; // extra fraction of turn rate from pulling back while banked

// Steering sensitivity multiplier (applies to yaw & pitch), tweakable live.
pub const SENS_DEFAULT: f32 = 1.0;
pub const SENS_MIN: f32 = 0.4;
pub const SENS_MAX: f32 = 2.0;
pub const SENS_STEP: f32 = 0.1;

// ---- Barrel roll (dodge + disorientation) ----------------------------------
// A snapped 360° aileron roll that ducks incoming fire. Lean on it and the view
// swims, doubles and blurs while the controls go sluggish — a penalty that only
// bleeds off when you fly straight and let your head settle.
pub const BARREL_ROLL_SECS: f32 = 0.70; // time to complete one roll (i-frames last this long)
pub const BARREL_DIZZY_ADD: f32 = 0.34; // disorientation added each time you roll
pub const DIZZY_DECAY: f32 = 0.16; // disorientation shed per second flying level
pub const DIZZY_CTRL_LOSS: f32 = 0.55; // max fraction of control authority lost when fully dizzy

// ---- Flight model (true 3-D: the jet actually moves through the world) ------
// Everything is in meters. The player flies forward along its heading; altitude
// is just position.y, so diving into the deck or climbing is real.
pub const CRUISE_SPEED: f32 = 900.0; // km/h a military-cruise throttle settles near
pub const SPEED_MIN: f32 = 480.0; // airspeed-gauge low end (not a flight floor anymore)
pub const SPEED_MAX: f32 = 1150.0; // never-exceed / gauge top end (structural Vne)

// ---- Energy flight model: thrust vs drag vs gravity ------------------------
// Airspeed is the running balance of engine thrust, aerodynamic drag (rising with
// V², spiking near the Mach limit, and growing when you pull g or deploy the
// boards) and gravity along the flight path. A natural top speed emerges where
// thrust = drag; turns bleed energy, climbs cost speed, dives pay it back. Rates
// are km/h per second (aircraft mass folded into the constants, gameplay-tuned to
// real MiG-15bis numbers: ~900 cruise, ~1075 Vmax at the deck, M0.92 limit).
pub const THRUST_IDLE: f32 = 70.0; // thrust at idle / boards out
pub const THRUST_CRUISE: f32 = 300.0; // military-cruise thrust (settles ~900 km/h low down)
pub const THRUST_MAX: f32 = 445.0; // firewalled (gives ~Vmax in level flight)
pub const SPOOL_RATE: f32 = 150.0; // km/h/s per sec the VK-1 spools between throttle settings
pub const DRAG_K: f32 = 300.0; // parasite drag at the reference speed, sea level
pub const DRAG_REF_V: f32 = 900.0; // reference speed for the drag curve
pub const WAVE_DRAG: f32 = 520.0; // extra compressibility/wave drag by the Mach limit
pub const INDUCED_K: f32 = 16.0; // induced-drag bleed scale — turning/pulling scrubs energy
pub const AIRBRAKE_DRAG: f32 = 240.0; // extra drag with the air brakes out
pub const G_ACCEL: f32 = 35.3; // gravity along the flight path, km/h/s (9.81 m/s²)
pub const TURN_G_GAIN: f32 = 3.6; // load factor (g) commanded at full maneuvering deflection
pub const G_MAX: f32 = 7.0; // structural limit on commanded load factor (±)
pub const SPEED_HARD_MIN: f32 = 90.0; // absolute low clamp (you stall and sink long before this)
pub const GLOC_ONSET: f32 = 5.0; // +g where the grey-out tunnel begins
pub const GLOC_MAX: f32 = 8.0; // +g for a full grey-out
pub const REDOUT_ONSET: f32 = -2.0; // −g where red-out (blood to the head) begins

// Air brakes & throttle. Firewall the throttle to surge forward, or pop the
// fuselage air brakes to drop back — either one yanks you out of an enemy's
// lead-firing solution so his tracers miss. (The real MiG-15 had dive brakes but
// FIXED swept wings, so the "speed up" is throttle, not variable wing sweep.)
pub const AIRBRAKE_BUFFET: f32 = 1.6; // airframe shudder while the boards are out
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
pub const STALL_SINK: f32 = 170.0; // m/s-ish sink when below stall speed

// Flying too high: above the service ceiling powered climb withers, the pilot
// starts suffering hypoxia, and higher still the engine can't get enough air and
// flames out — you have to dive back into denser air to relight. Reachable with a
// zoom climb, then punishing, the way it really is.
pub const CLIMB_CEILING: f32 = 15800.0; // powered climb fades to nothing here (zoomable above SERVICE_CEILING)
pub const ABS_CEILING_Y: f32 = 16500.0; // absolute altitude the airframe simply cannot exceed
pub const HYPOXIA_ALT: f32 = 13200.0; // above this the thin air starves the pilot of oxygen
pub const HYPOXIA_RATE: f32 = 0.10; // per-second hypoxia buildup at the onset altitude...
pub const HYPOXIA_RATE_MAX: f32 = 0.30; // ...rising to this ~2 km higher
pub const HYPOXIA_RECOVER: f32 = 0.40; // per-second it clears once you descend below the onset
pub const HYPOXIA_AUTH_LOSS: f32 = 0.6; // fraction of control precision lost at full hypoxia
pub const FLAMEOUT_ALT: f32 = 14800.0; // the VK-1 flames out in the thin air above this
pub const RELIGHT_ALT: f32 = 13200.0; // descend below this and the windmilling engine relights

// Coffin corner: stall speed rises and the speed of sound falls with altitude,
// so the safe band between stalling and compressibility narrows up high.
pub const STALL_SPEED_SL: f32 = 320.0; // km/h stall speed at sea level
pub const STALL_ALT_GAIN: f32 = 180.0; // km/h added to stall near the ceiling
pub const MACH_KMH_SL: f32 = 1225.0; // speed of sound at the deck (km/h)
pub const MACH_KMH_ALT: f32 = 1060.0; // speed of sound up high (colder air, km/h)
pub const MACH_BUFFET: f32 = 0.86; // compressibility buffet begins at this Mach
pub const MACH_LIMIT: f32 = 0.92; // hard Mach limit — controls stiffen, drag spikes

// ---- Detail / render load --------------------------------------------------
// How hard to push the renderer and the simulation. Higher = a denser world,
// far more particles, a finely banded (smooth) sky, animated sea swell, blowing
// snow and surface sastrugi, and more draw calls per frame — deliberately heavy
// on capable hardware. Many of the counts below and in world.rs scale with this.
// Drop toward 1.0 if the frame rate suffers.
pub const DETAIL: f32 = 2.4;
pub const SKY_ROWS: i32 = 180; // horizontal scattering bands (smooth sky gradient)
pub const STAR_COUNT: u32 = 520; // base star count (×DETAIL)
pub const WAVE_CELLS: i32 = 150; // sea-swell cells across the view (×DETAIL)
pub const GROUND_DRIFT: u32 = 360; // blowing-snow / sastrugi flecks (×DETAIL)
pub const FLIGHT_SUBSTEPS: i32 = 4; // integration sub-steps per frame (finer physics)

// ---- Terrain: bergs + pack-ice patches -------------------------------------
pub const ICEBERG_COUNT: usize = 44; // tall ice/rock formations
pub const ICEBERG_MIN_SIZE: f32 = 20.0; // height in meters
pub const ICEBERG_MAX_SIZE: f32 = 320.0; // big tabular bergs now tower
pub const ICEBERG_FIELD_MIN: f32 = 250.0; // nearest an iceberg spawns initially
pub const ICEBERG_RECYCLE_DIST: f32 = 5500.0; // recycle once this far away
pub const ICEBERG_RING_MIN: f32 = 2800.0; // respawn ring around you
pub const ICEBERG_RING_MAX: f32 = 4800.0;

// Soviet flags planted all over the ice (blatant period dressing). They crowd
// in closer than bergs so the ground is peppered with red banners.
pub const FLAG_COUNT: usize = 72;
pub const FLAG_HEIGHT_MIN: f32 = 14.0; // pole height, meters
pub const FLAG_HEIGHT_MAX: f32 = 24.0;
pub const FLAG_FIELD_MIN: f32 = 110.0; // nearest a flag spawns

// Flat features painted on the sea surface: open-water polynyas, leads, floes.
pub const PATCH_COUNT: usize = 160;
pub const PATCH_RING_MIN: f32 = 150.0;
pub const PATCH_RING_MAX: f32 = 7200.0;
pub const PATCH_RECYCLE_DIST: f32 = 8200.0;

// ---- Minimap / radar scope -------------------------------------------------
pub const MINIMAP_RANGE: f32 = 3400.0; // meters mapped to the scope edge
pub const MINIMAP_CLOSE: f32 = 650.0; // blip turns red & blinks inside this
pub const MINIMAP_REAR_WARN: f32 = 1200.0; // a contact behind you within this trips the rear alert

// ---- Survival waves (distinct rounds) --------------------------------------
// Each round is a fixed pack of jets you must shoot down to clear it. The air
// holds up to ENEMY_CAP at once and tops back up as they fall, until the round's
// quota is spent; clear them all for a short breather, then a bigger round.
pub const ENEMY_CAP: usize = 9; // most that can be in the air at once
pub const WAVE_BREAK_SECS: f32 = 4.0; // breather between a cleared round and the next

/// How many jets are in round `n` (1-based): 3, 5, 8, 12, 17, 23 … — a quickening
/// ramp (each round adds one more than the last did).
pub fn wave_size(n: i32) -> i32 {
    let n = n.max(1);
    3 + (n - 1) * 2 + (n - 1) * (n - 2) / 2
}

// ---- Combat / enemies ------------------------------------------------------
pub const ENEMY_RADIUS: f32 = 14.0; // real-ish wingspan, drives sprite scale
pub const FIRE_COOLDOWN: f32 = 0.16; // seconds between shots

// Gun barrel heat: holding the trigger down cooks the barrels. Fire in bursts or
// they overheat and you have to let them cool before they'll fire again.
pub const GUN_HEAT_RISE: f32 = 0.34; // heat/sec while firing (~3s of continuous fire to overheat)
pub const GUN_HEAT_COOL: f32 = 0.26; // heat/sec dissipated when not firing
pub const GUN_COOLED: f32 = 0.28; // once overheated, must cool back below this to fire again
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

// ---- MiG-15 battle damage, by system --------------------------------------
// Hits are localized to real parts of the airframe, each with its own effect.
// Fuel tanks (fuselage + wingtip) catch fire and bleed the hull; the Klimov VK-1
// in the tail loses thrust; the swept wings lose roll bite and drag you into a
// bank; the stabilizer/rudder lose pitch & yaw authority and make the nose hunt;
// the armored canopy shatters (ice + wind blast) and then the pilot is exposed;
// the NR-23 / N-37 nose cannons jam; and a wounded pilot bleeds and goes sluggish.
pub const FUEL_FIRE_DPS: f32 = 6.5; // hull points/sec lost to a fuel fire at full damage
pub const PILOT_BLEED_DPS: f32 = 4.5; // hull points/sec a wounded pilot bleeds at full damage
pub const PILOT_SENS_LOSS: f32 = 0.45; // fraction of control precision lost when fully wounded
pub const TAIL_PITCH_LOSS: f32 = 0.6; // fraction of pitch authority lost at full tail damage
pub const TAIL_YAW_LOSS: f32 = 0.55; // fraction of yaw authority lost at full tail damage
pub const TAIL_WANDER: f32 = 0.22; // rad/s the nose hunts (yaw/pitch) at full tail damage
pub const WING_ROLL_LOSS: f32 = 0.5; // fraction of roll authority lost at full wing damage
pub const CANOPY_WIND_SHAKE: f32 = 2.2; // extra buffet from the wind blast through a broken canopy
pub const GUNS_JAM_AT: f32 = 0.85; // cannons jam solid above this damage
pub const GUNS_RATE_LOSS: f32 = 2.4; // rate-of-fire penalty factor at full gun damage
pub const HIT_INCREMENT: f32 = 0.34; // how much one hit adds to the struck system

// Dogfight AI: enemies fly attack passes (so you see them from every angle)
// rather than flying straight at you.
pub const ENEMY_SPEED_MIN: f32 = 120.0; // m/s
pub const ENEMY_SPEED_MAX: f32 = 185.0;
pub const ENEMY_TURN_RATE: f32 = 1.7; // radians/sec they can bank/steer

// Dogfight pass logic: a bogey can't just sit on your tail. After it merges it
// EXTENDS away (no turning in, no firing) to open the range, then REPOSITIONS —
// turning back around like a real plane — before it can press another attack.
pub const ENEMY_MERGE_DIST: f32 = 240.0; // this close (or once you're behind it) = the pass is made
pub const ENEMY_PASS_OFFSET: f32 = 90.0; // meters to the side it aims on the firing pass (slices by)
pub const ENEMY_EXTEND_SECS: f32 = 2.4; // minimum time spent extending away after a pass
pub const ENEMY_EXTEND_DIST: f32 = 1150.0; // separation it opens before it'll turn back
pub const ENEMY_REENGAGE_CONE: f32 = 0.55; // nose must come within this cone of you to finish the turn
pub const ENEMY_FIRE_CONE: f32 = 0.90; // it only shoots when its nose points nearly right at you (~25° cone)
pub const ENEMY_EXTEND_TURN: f32 = 0.25; // only a lazy wander while extending (fraction of turn rate)

// ---- Ditching in the sea ---------------------------------------------------
// Go down over open water (a lead or polynya, not pack ice) and you don't burn —
// you plunge in and sink as the canopy floods and everything slowly freezes over.
pub const DITCH_SINK_RATE: f32 = 60.0; // m/s the jet settles under the surface
pub const DITCH_FLOOD_SECS: f32 = 6.5; // seconds for the water to fill the canopy
pub const DITCH_FREEZE_SECS: f32 = 10.0; // seconds for the dials/controls to ice solid
pub const DITCH_DARK_DEPTH: f32 = 420.0; // meters down at which the sea is fully black

// ---- Time of day -----------------------------------------------------------
// The clock runs 0..1 over a full day (0 = midnight, 0.5 = noon). By default the
// game opens in a dynamic "sunrise": the clock climbs from FROM to TO, lightening
// everything, then holds. Press T in-game to cycle fixed presets.
pub const SUNRISE_FROM: f32 = 0.16; // pre-dawn start
pub const SUNRISE_TO: f32 = 0.60; // settles at midday
pub const SUNRISE_SECS: f32 = 85.0; // real seconds for the full sunrise

// ---- Weather ---------------------------------------------------------------
// A living Arctic weather system: fronts roll through over minutes, and a diurnal
// (time-of-day) overlay adds dawn radiation fog, midday convective cloud, calmer
// nights with katabatic wind, and ice fog when it's cold and still. Weather feeds
// the look (sky tint, cloud deck, fog veil, snowfall) AND the flight model (cold
// dense air, turbulence, crosswind). Press Y in-game to force the next pattern.
pub const WX_FRONT_SECS_MIN: f32 = 70.0; // a new weather pattern moves in every...
pub const WX_FRONT_SECS_MAX: f32 = 150.0;
pub const WX_TRANSITION: f32 = 14.0; // seconds to blend from one pattern to the next
pub const WX_GUST_HZ: f32 = 0.5; // how often gusts pulse
                                 // Visibility (meters) mapped from the fog/precip veil for the METAR readout.
pub const WX_VIS_CLEAR: f32 = 20000.0; // CAVOK-ish ceiling-and-visibility-OK
pub const WX_VIS_MIN: f32 = 40.0; // whiteout floor
                                  // Temperature band (°C) across the day — it's the Arctic, so it's all cold.
pub const WX_TEMP_DAY: f32 = -12.0; // afternoon high
pub const WX_TEMP_NIGHT: f32 = -31.0; // pre-dawn low
pub const WX_ICE_FOG_TEMP: f32 = -28.0; // ice fog only forms below this
                                        // Barometric pressure (hPa / QNH): a passing low = worse weather + thinner air.
pub const WX_QNH_HIGH: f32 = 1032.0; // cold clear high-pressure
pub const WX_QNH_LOW: f32 = 982.0; // deep storm low
                                   // Flight effects.
pub const WX_DENSITY_SPAN: f32 = 0.16; // ± fraction on air density from temp/pressure
pub const WX_TURB_SHAKE: f32 = 5.0; // extra camera buffet at full turbulence
pub const WX_CROSSWIND: f32 = 0.5; // world-units/sec of drift per unit wind on liftoff
pub const WX_WIND_DRIFT: f32 = 14.0; // world m/s your ground track is pushed at full wind aloft

// ---- Window ----------------------------------------------------------------
// Start fullscreen (press F to toggle). The blit integer-scales and letterboxes
// to whatever the real window/display size is, so this is just a starting point.
pub const FULLSCREEN: bool = true;
pub const WINDOW_W: i32 = 1280;
pub const WINDOW_H: i32 = 1200;
