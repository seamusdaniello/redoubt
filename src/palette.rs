//! The whole game's color palette — the single best place to add your own
//! taste. Retint anything here and it changes everywhere. Values are 8-bit RGB
//! (0-255), NES-ish and flat on purpose.
//!
//! This is a color library: not every swatch is in use at any given time (e.g.
//! the skin tones are kept around for future cockpit art), so dead-code warnings
//! for unused constants are silenced here.
#![allow(dead_code)]

use macroquad::prelude::Color;

/// Opaque color from 8-bit RGB.
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

// Sky, ground, sun and cloud colors now live in `sky.rs`, where they vary with
// the time of day.

// ---- Enemy jet sprite ------------------------------------------------------
pub const JET_DARK: Color = rgb(28, 30, 36);
pub const JET_MID: Color = rgb(92, 98, 112);
pub const JET_LIGHT: Color = rgb(156, 164, 178);
pub const CANOPY: Color = rgb(96, 170, 220);
pub const INSIGNIA: Color = rgb(224, 228, 236);

// ---- Explosion (stepped flat rings) ----------------------------------------
pub const EXP_OUTER: Color = rgb(252, 120, 0);
pub const EXP_MID: Color = rgb(252, 188, 0);
pub const EXP_CORE: Color = rgb(252, 252, 188);

// ---- Cockpit ---------------------------------------------------------------
pub const RIVET: Color = rgb(70, 72, 86);
pub const PANEL: Color = rgb(34, 36, 44);
pub const COAMING: Color = rgb(46, 48, 58);
pub const GAUGE_RIM: Color = rgb(70, 74, 86);
pub const GAUGE_FACE: Color = rgb(14, 16, 20);
pub const GAUGE_TICK: Color = rgb(150, 156, 168);
pub const NEEDLE: Color = rgb(228, 196, 96);
pub const GUNSIGHT_BODY: Color = rgb(40, 42, 52);
pub const RETICLE: Color = rgb(252, 216, 120);
pub const MUZZLE: Color = rgb(252, 236, 120);
pub const LEVER: Color = rgb(60, 62, 74);
pub const LEVER_KNOB: Color = rgb(200, 90, 60);

// ---- Cockpit detail (to match the MiG-15 reference) ------------------------
pub const CANOPY_TEAL: Color = rgb(30, 38, 44); // dark teal canopy frame
pub const CANOPY_EDGE: Color = rgb(66, 82, 90); // lighter frame highlight
pub const CONSOLE: Color = rgb(74, 90, 108); // blue-gray side consoles
pub const CONSOLE_DK: Color = rgb(50, 62, 78);
pub const SWITCH_RED: Color = rgb(202, 62, 50);
pub const REFLECTOR: Color = rgb(14, 16, 20); // gyro sight reflector
pub const REFLECTOR_SPECK: Color = rgb(56, 60, 70);
pub const LABEL_PLATE: Color = rgb(150, 158, 168);
pub const STICK: Color = rgb(92, 98, 110);
pub const STICK_GRIP: Color = rgb(38, 42, 50);
// The pilot's gloved/bare hand on the stick.
pub const SKIN: Color = rgb(198, 146, 108);
pub const SKIN_DK: Color = rgb(140, 94, 66);
pub const SKIN_HI: Color = rgb(224, 176, 136);
pub const ARC_GREEN: Color = rgb(70, 180, 90);
pub const ARC_YELLOW: Color = rgb(230, 200, 60);
pub const ARC_RED: Color = rgb(210, 62, 50);
pub const SCREW: Color = rgb(96, 102, 114);

// ---- Terrain: pack ice, bergs, ocean, rock ---------------------------------
pub const ICE_HI: Color = rgb(236, 244, 252); // sunlit ice
pub const ICE_MID: Color = rgb(196, 214, 236);
pub const ICE_SHADOW: Color = rgb(150, 176, 210);
pub const ICE_BLUE: Color = rgb(120, 158, 200); // waterline / crevasse
pub const ICE_OUTLINE: Color = rgb(96, 130, 172); // crisp edge between surfaces
pub const BERG_STRATA: Color = rgb(176, 198, 224); // compression bands in a berg

// Open water showing through the pack ice.
pub const OCEAN_DEEP: Color = rgb(16, 40, 64);
pub const OCEAN_MID: Color = rgb(34, 74, 106);
pub const LEAD_DARK: Color = rgb(10, 26, 42); // a thin crack of black water

// Drifting floes.
pub const FLOE_HI: Color = rgb(230, 240, 250);
pub const FLOE_MID: Color = rgb(204, 222, 238);

// Rocky outcrops / skerries.
pub const ROCK: Color = rgb(86, 76, 68);
pub const ROCK_DK: Color = rgb(52, 46, 41);
pub const ROCK_HI: Color = rgb(120, 108, 96);

// ---- Wreck / cockpit fire (on death) ---------------------------------------
pub const CHAR: Color = rgb(18, 14, 13); // charred, blackened metal
pub const CHAR_HI: Color = rgb(44, 34, 30); // scorched highlight
pub const FIRE_DEEP: Color = rgb(150, 28, 8); // base of the flames
pub const EMBER: Color = rgb(252, 176, 48); // flying sparks
pub const BLOOD: Color = rgb(122, 16, 18); // spatter
pub const BLOOD_DK: Color = rgb(70, 8, 12);
pub const FLESH_CHAR: Color = rgb(58, 28, 24); // charred flesh
pub const WIRE_RED: Color = rgb(196, 54, 44); // torn wiring
pub const WIRE_YEL: Color = rgb(214, 196, 70);
pub const WIRE_GRN: Color = rgb(70, 170, 92);
pub const GLASS_SHARD: Color = rgb(150, 198, 224); // broken gauge/canopy glass
pub const GORE: Color = rgb(150, 40, 44); // raw tissue
pub const BONE: Color = rgb(198, 186, 168); // bone / brain matter (pale)

// ---- Battle damage ---------------------------------------------------------
pub const SMOKE_DARK: Color = rgb(40, 40, 46);
pub const SMOKE_LIGHT: Color = rgb(96, 96, 104);
pub const FROST: Color = rgb(214, 232, 244); // ice creeping over the canopy
pub const CAUTION: Color = rgb(240, 180, 40); // master caution
pub const WARN_RED: Color = rgb(228, 60, 48);
pub const WARN_SCREEN: Color = rgb(10, 22, 14); // life-support CRT background
pub const WARN_TEXT: Color = rgb(120, 240, 140);

// ---- HUD --------------------------------------------------------------------
pub const HUD_INK: Color = rgb(96, 216, 96);
pub const HUD_DIM: Color = rgb(60, 140, 60);
pub const HULL_GOOD: Color = rgb(72, 200, 72);
pub const HULL_WARN: Color = rgb(240, 160, 40);
pub const HULL_BAD: Color = rgb(228, 52, 52);
pub const RADAR_BG: Color = rgb(8, 24, 8);
pub const BLIP: Color = rgb(228, 52, 52);

// ---- UI text ---------------------------------------------------------------
pub const TEXT_BRIGHT: Color = rgb(252, 252, 252);
pub const TEXT_ALERT: Color = rgb(228, 52, 52);

// ---- Airfield (Severomorsk, seen during the scramble) ----------------------
pub const ASPHALT: Color = rgb(46, 48, 56);
pub const ASPHALT_EDGE: Color = rgb(64, 68, 78);
pub const RWY_LINE: Color = rgb(214, 216, 222);
pub const BLDG: Color = rgb(78, 82, 92);
pub const BLDG_DK: Color = rgb(50, 53, 60);
pub const BLDG_LIT: Color = rgb(236, 206, 120); // lit windows / tower cab

// ---- Soviet flags planted across the ground (period dressing) --------------
pub const FLAG_RED: Color = rgb(198, 26, 28); // bright banner red
pub const FLAG_RED_DK: Color = rgb(132, 16, 18); // folds / trailing-edge shadow
pub const FLAG_POLE: Color = rgb(74, 76, 84);
pub const FLAG_POLE_HI: Color = rgb(128, 132, 142);

// ---- Title / menu screen (Soviet red + gold) -------------------------------
pub const SOVIET_RED: Color = rgb(158, 20, 22);
pub const RED_DK: Color = rgb(92, 12, 14); // shadow / vignette
pub const GOLD: Color = rgb(240, 198, 66);
pub const GOLD_HI: Color = rgb(252, 228, 142); // bright highlight (selected)
pub const GOLD_DK: Color = rgb(150, 112, 28); // muted gold (background emblem, unselected)
