//! The MiG-15 cockpit, echoing the reference photo and drawn resolution-
//! independently: every coordinate scales with PX, so bumping RES_SCALE in
//! config.rs just adds detail. Heavy riveted canopy bow with crescent
//! reflections, horseshoe windscreen frame, round gyro gunsight, dense twin
//! gauge clusters with colored arcs, blue-gray consoles with red switches, rail
//! indicator boxes, and the control stick.

use crate::config::{CX, CY, FOCAL, PITCH_LIMIT, PX, RH, RW, SPEED_MAX, SPEED_MIN};
use crate::game::Game;
use crate::palette as pal;
use crate::sky;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

mod layout {
    use crate::config::{PX, RW};
    pub const PANEL_TOP: f32 = 176.0 * PX;
    pub const TOP_FRAME_H: f32 = 14.0 * PX;
    pub const RAIL_TOP_W: f32 = 10.0 * PX;
    pub const CONSOLE_BOT_W: f32 = 58.0 * PX;
    pub const RAIL_SPLIT: f32 = 104.0 * PX;
    pub const ARCH_HALF: f32 = 40.0 * PX;
    pub const ARCH_TOP_Y: f32 = 70.0 * PX;
    pub const REFLECTOR_CY: f32 = 150.0 * PX;
    pub const REFLECTOR_R: f32 = 15.0 * PX;
    pub const RETICLE_R: f32 = 9.0 * PX;
    pub const _W: f32 = RW; // keep RW in scope for future layout tweaks
}

pub fn draw_cockpit(g: &Game) {
    if g.dead() {
        draw_wreck(g); // shattered, charred, on fire
        return;
    }
    draw_damage_smoke(g); // streams over the sky, behind the frame
    draw_side_consoles();
    draw_panel(g);
    draw_glass(g); // scratches, specks, sliding sun glint on the canopy
    draw_windscreen_arch();
    draw_canopy_ice(g); // frost creeping over the glass
    draw_canopy_bow();
    draw_rail_boxes();
    draw_warnings(g);
    draw_gunsight();
    draw_control_stick(g);
    draw_reticle();
    if g.muzzle > 0.0 {
        draw_muzzle();
    }
}

// ---- Death: the burning wreck ----------------------------------------------

/// On impact the cockpit is destroyed: a blinding blast, then a charred shell
/// with shattered dials and a roaring fire filling the view, belching smoke.
fn draw_wreck(g: &Game) {
    use layout::*;
    let t = g.death_t;
    let ft = get_time() as f32;

    // Smoke-black the world behind.
    draw_rectangle(0.0, 0.0, RW, RH, Color::new(0.0, 0.0, 0.0, 0.78));

    // Charred shell: blackened panel, top frame and buckled side consoles.
    draw_rectangle(0.0, PANEL_TOP - 8.0 * PX, RW, RH - (PANEL_TOP - 8.0 * PX), pal::CHAR);
    draw_rectangle(0.0, PANEL_TOP - 8.0 * PX, RW, PX, pal::CHAR_HI);
    draw_rectangle(0.0, 0.0, RW, TOP_FRAME_H + 4.0 * PX, pal::CHAR);
    let top = TOP_FRAME_H;
    let mut y = top;
    while y < RH {
        let f = ((y - top) / (RH - top)).clamp(0.0, 1.0);
        let w = RAIL_TOP_W + (CONSOLE_BOT_W - RAIL_TOP_W) * f.powf(1.4);
        draw_rectangle(0.0, y, w, PX, pal::CHAR);
        draw_rectangle(RW - w, y, w, PX, pal::CHAR);
        y += PX;
    }
    // Charred horseshoe frame, so it still reads as a cockpit.
    draw_arc(CX, ARCH_TOP_Y, ARCH_HALF, 0.0, PI, 4.0 * PX, pal::CHAR);
    draw_rectangle(CX - ARCH_HALF - 2.0 * PX, ARCH_TOP_Y, 4.0 * PX, PANEL_TOP - ARCH_TOP_Y, pal::CHAR);
    draw_rectangle(CX + ARCH_HALF - 2.0 * PX, ARCH_TOP_Y, 4.0 * PX, PANEL_TOP - ARCH_TOP_Y, pal::CHAR);

    // Shattered dials where the two clusters were.
    for &(x, yy) in &[
        (44.0, 196.0), (68.0, 196.0), (92.0, 196.0), (164.0, 196.0), (188.0, 196.0), (212.0, 196.0),
        (44.0, 217.0), (92.0, 217.0), (164.0, 217.0), (212.0, 217.0),
    ] {
        draw_shattered_gauge(x * PX, yy * PX, 10.0 * PX, ft + x);
    }

    // Gruesome wreck detail on the surviving panel (below the fire line).
    draw_wreck_details(t);
    // The fire fills the whole windscreen opaquely, then smoke, then the blast.
    draw_cockpit_fire(t, ft);
    draw_wreck_smoke(t, ft);
    if t < 0.75 {
        draw_death_blast(t);
    }
}

/// The human cost of the crash, on the surviving panel: thick blood running in
/// drips, gore chunks (meat, bone, brain), a severed limb, torn sparking wiring,
/// and glass shards. Deterministic so it doesn't crawl; drips lengthen over time.
fn draw_wreck_details(t: f32) {
    use layout::*;
    let frame = (get_time() * 10.0).floor() as f32;
    let drip = (0.3 + t * 0.22).min(1.4); // blood keeps running

    // Torn wiring first (behind the gore), dangling from the coaming.
    let wires = [(56.0f32, pal::WIRE_RED), (120.0, pal::WIRE_YEL), (168.0, pal::WIRE_GRN), (206.0, pal::WIRE_RED)];
    for (i, (wx, wc)) in wires.iter().enumerate() {
        let x = snap_cell(wx * PX, PX);
        let sway = (whash(i as f32, (frame * 0.25).floor()) - 0.5) * 8.0 * PX;
        let l1 = (12.0 + whash(i as f32, 9.0) * 10.0) * PX;
        let l2 = (10.0 + whash(i as f32, 4.0) * 12.0) * PX;
        draw_rectangle(x, PANEL_TOP - 2.0 * PX, 2.0 * PX, l1, *wc); // upper run
        draw_rectangle(x - PX, PANEL_TOP - 2.0 * PX, PX, l1, pal::CHAR); // shadow side
        let kx = x + sway;
        draw_rectangle(kx, PANEL_TOP - 2.0 * PX + l1, 2.0 * PX, l2, *wc); // kinked lower run
        if whash(i as f32 * 2.0, frame) > 0.55 {
            let tx = kx;
            let ty = PANEL_TOP - 2.0 * PX + l1 + l2;
            draw_rectangle(tx - PX, ty, 4.0 * PX, 2.0 * PX, pal::EXP_CORE); // spark
            draw_rectangle(tx, ty - 2.0 * PX, PX, 2.0 * PX, pal::EMBER);
        }
    }

    // Concentrated blood pools, each running downward in thick drips.
    let pools = [(66.0f32, 182.0f32), (128.0, 179.0), (188.0, 184.0), (40.0, 202.0), (214.0, 198.0)];
    for (i, &(px, py)) in pools.iter().enumerate() {
        let fi = i as f32;
        let x = snap_cell(px * PX, 2.0 * PX);
        let y = snap_cell(py * PX, 2.0 * PX);
        blood_blob(x, y, 7.0 * PX, fi);
        let drips = 2 + (whash(fi, 1.0) * 2.0) as i32;
        for d in 0..drips {
            let dx = snap_cell(x + (d as f32 - 1.0) * 4.0 * PX, 2.0 * PX);
            let dlen = (8.0 + whash(fi, d as f32 + 2.0) * 34.0) * PX * drip;
            draw_rectangle(dx, y, 2.0 * PX, dlen, pal::BLOOD_DK);
            draw_rectangle(dx, y, PX, dlen, pal::BLOOD);
            draw_rectangle(dx - PX, y + dlen, 3.0 * PX, 3.0 * PX, pal::BLOOD); // hanging bead
        }
    }

    // Gore chunks strewn across the panel — meat, with the odd shard of bone.
    for k in 0..8u32 {
        let kf = k as f32;
        let x = snap_cell(30.0 * PX + whash(kf, 4.0) * (RW - 60.0 * PX), 2.0 * PX);
        let y = snap_cell(PANEL_TOP + 8.0 * PX + whash(kf, 5.0) * (RH - PANEL_TOP - 18.0 * PX), 2.0 * PX);
        gore_chunk(x, y, kf);
    }

    // A severed limb slumped across the right of the glareshield.
    draw_limb(170.0 * PX, PANEL_TOP + 12.0 * PX);
    // The pilot's remains, low-center.
    blood_blob(CX, RH - 20.0 * PX, 16.0 * PX, 42.0);
    gore_chunk(CX - 6.0 * PX, RH - 18.0 * PX, 7.0);

    // Glass shards glinting on the panel.
    for k in 0..10u32 {
        let kf = k as f32;
        let x = snap_cell(30.0 * PX + whash(kf, 5.0) * (RW - 60.0 * PX), PX);
        let y = snap_cell(PANEL_TOP + 6.0 * PX + whash(kf, 6.0) * 34.0 * PX, PX);
        draw_rectangle(x, y, PX, PX, pal::GLASS_SHARD);
        draw_rectangle(x + PX, y + PX, PX, PX, pal::ICE_SHADOW);
    }
}

/// An irregular chunky pool/splatter of blood.
fn blood_blob(x: f32, y: f32, r: f32, seed: f32) {
    for k in 0..11u32 {
        let a = k as f32 * 1.21;
        let rr = whash(seed, a) * r;
        let ox = a.cos() * rr;
        let oy = a.sin() * rr * 0.6; // flatter, pooled
        let col = if whash(seed, a + 10.0) > 0.5 { pal::BLOOD } else { pal::BLOOD_DK };
        draw_rectangle(snap_cell(x + ox, 2.0 * PX), snap_cell(y + oy, 2.0 * PX), 3.0 * PX, 2.0 * PX, col);
    }
    // Darker clotted center.
    draw_rectangle(snap_cell(x - r * 0.3, 2.0 * PX), snap_cell(y - PX, 2.0 * PX), snap_cell(r * 0.6, 2.0 * PX).max(2.0 * PX), 3.0 * PX, pal::BLOOD_DK);
}

/// A chunk of gore: meat, blood, and sometimes a pale sliver of bone/brain.
fn gore_chunk(x: f32, y: f32, seed: f32) {
    draw_rectangle(x, y, 5.0 * PX, 4.0 * PX, pal::FLESH_CHAR);
    draw_rectangle(x + PX, y + PX, 3.0 * PX, 2.0 * PX, pal::GORE);
    draw_rectangle(x - PX, y + 2.0 * PX, 2.0 * PX, 2.0 * PX, pal::BLOOD);
    draw_rectangle(x + 4.0 * PX, y, 2.0 * PX, 2.0 * PX, pal::BLOOD_DK);
    if whash(seed, 3.0) > 0.55 {
        draw_rectangle(x + 2.0 * PX, y - PX, 2.0 * PX, 2.0 * PX, pal::BONE);
    }
}

/// A severed, bloodied limb with the bone showing at the stump.
fn draw_limb(bx: f32, by: f32) {
    draw_rectangle(bx, by, 16.0 * PX, 5.0 * PX, pal::FLESH_CHAR); // flesh
    draw_rectangle(bx, by + PX, 16.0 * PX, 2.0 * PX, pal::GORE); // meaty underside
    draw_rectangle(bx - 2.0 * PX, by - PX, 4.0 * PX, 7.0 * PX, pal::BLOOD); // bloody stump
    draw_rectangle(bx - PX, by + PX, 2.0 * PX, 2.0 * PX, pal::BONE); // bone end
    draw_rectangle(bx + 14.0 * PX, by + 4.0 * PX, 4.0 * PX, 2.0 * PX, pal::BLOOD_DK); // pooling
}

fn draw_shattered_gauge(x: f32, y: f32, rad: f32, phase: f32) {
    draw_circle(x, y, rad, pal::CHAR_HI);
    draw_circle(x, y, rad - PX, pal::GAUGE_FACE);
    for k in 0..4 {
        let a = k as f32 * 1.27;
        draw_line(x, y, x + a.cos() * rad, y - a.sin() * rad, PX, pal::CHAR);
    }
    if (phase * 3.0) as i32 % 3 == 0 {
        draw_rectangle(x - PX, y - PX, 2.0 * PX, 2.0 * PX, pal::FIRE_DEEP); // ember glow
    }
    draw_circle_lines(x, y, rad, PX, pal::CHAR);
}

/// Deterministic 0..1 hash for discrete, repeatable flicker.
fn whash(a: f32, b: f32) -> f32 {
    fract((a * 127.1 + b * 311.7).sin() * 43758.5)
}
fn snap_cell(v: f32, cell: f32) -> f32 {
    (v / cell).floor() * cell
}

/// Roaring cockpit fire drawn as real flame tongues: a mound of flames (tallest
/// in the center, tapering at the edges) where each column is a coherent tongue
/// shaded dark-red at its base up to a bright yellow/white tip, with a ragged
/// top. Re-rolled on a ~9 fps clock so it licks and pops like NES fire. Dense
/// enough to blanket the windscreen; smoke fills the gap up to the frame.
fn draw_cockpit_fire(t: f32, _ft: f32) {
    use layout::*;
    let cell = 4.0 * PX;
    let frame = (get_time() * 9.0).floor() as f32;
    let grow = (t / 0.45).clamp(0.4, 1.0);
    let xl = snap_cell(24.0 * PX, cell);
    let xr = snap_cell(RW - 24.0 * PX, cell);
    let base = snap_cell(PANEL_TOP + 2.0 * PX, cell);
    let window_h = PANEL_TOP - TOP_FRAME_H;
    let mid = (xl + xr) * 0.5;
    let halfw = ((xr - xl) * 0.5).max(cell);

    let cols = (((xr - xl) / cell) as i32).max(1);
    for ci in 0..cols {
        let x = xl + ci as f32 * cell;
        let edge = ((x - mid).abs() / halfw).clamp(0.0, 1.0);
        let envelope = (1.0 - edge * edge).max(0.14); // mound: tall center, low edges
        let flick = whash(ci as f32, frame); // fast per-frame flicker
        let slow = whash(ci as f32 * 1.7 + 5.0, (frame * 0.4).floor()); // slower body
        // Flame height for this tongue (never below a floor so the base stays solid).
        let flame_h = (window_h * grow * (0.4 + 0.6 * envelope) * (0.72 + 0.4 * slow + 0.22 * flick))
            .max(window_h * 0.3 * grow)
            .min(window_h + 12.0 * PX);
        let top_y = base - flame_h;
        let total = ((base - top_y) / cell).max(1.0);
        let mut y = base;
        let mut cc = 0.0;
        while y > top_y {
            let frac = cc / total; // 0 at base .. 1 at the tip
            let sp = whash(ci as f32 * 3.0 + cc, frame);
            let col = if frac > 0.86 {
                if sp > 0.4 { pal::EXP_CORE } else { pal::EXP_MID } // white-hot tip
            } else if frac > 0.6 {
                pal::EXP_MID // yellow
            } else if frac > 0.3 {
                pal::EXP_OUTER // orange
            } else if sp > 0.85 {
                pal::EXP_OUTER // flecks of orange low down
            } else {
                pal::FIRE_DEEP // deep red base
            };
            draw_rectangle(x, y - cell, cell + 0.6, cell + 0.6, col);
            y -= cell;
            cc += 1.0;
        }
    }
    // Embers hopping up the column in discrete steps.
    for k in 0..18u32 {
        let kf = k as f32;
        let ph = fract(frame * 0.11 + kf * 0.137);
        let ex = snap_cell(xl + whash(kf, 0.0) * (xr - xl), cell);
        let ey = snap_cell(base - ph * (window_h + 24.0 * PX), cell);
        draw_rectangle(ex, ey, cell, cell, pal::EMBER);
    }
}

/// A chunky smoke bank filling the upper windscreen above the flames, densest
/// at the frame and thinning down toward the fire, so there's no see-through.
/// Billows per-column on a slow discrete clock.
fn draw_wreck_smoke(t: f32, _ft: f32) {
    use layout::*;
    let cell = 5.0 * PX;
    // Slow, discrete billow clock — the smoke rolls in chunky NES steps.
    let frame = (get_time() * 4.0).floor() as f32;
    let xl = snap_cell(24.0 * PX, cell);
    let xr = snap_cell(RW - 24.0 * PX, cell);
    let topband = snap_cell(TOP_FRAME_H, cell);
    let reach = (PANEL_TOP - TOP_FRAME_H) * 0.62; // smoke occupies the upper ~60%
    let cols = (((xr - xl) / cell) as i32).max(1);
    // Billows are clusters of columns (~4 cells wide) that share a shade and a
    // height, so the bank reads as rolling lumps instead of a checkerboard.
    let blob = 4.0;
    for ci in 0..cols {
        let x = xl + ci as f32 * cell;
        let bidx = (ci as f32 / blob).floor();
        // Low-frequency, drifting silhouette: two blob bands at different speeds.
        let s1 = whash(bidx, frame);
        let s2 = whash(bidx * 0.5 + 11.0, (frame * 0.5).floor());
        let lump = 0.35 + 0.5 * s1 + 0.25 * s2; // 0.35 .. 1.1
        let h = reach * lump.min(1.0);
        // This billow's base tone (coherent across its whole cluster), nudged a
        // little per column so clusters don't look like flat rectangles.
        let base = 0.4 + 0.6 * whash(bidx + 3.0, (frame * 0.5).floor());
        let mut y = topband;
        let rows = (h / cell).max(1.0);
        let mut ri = 0.0;
        while y < topband + h {
            // Vertical shade: lighter billowing crown up top, darker soot sinking
            // toward the flames — a smooth gradient, not random per cell.
            let up = ri / rows; // 0 at frame, 1 at the smoke's reach into the fire
            let shade = (base * (0.55 + 0.45 * up)).clamp(0.0, 1.0);
            let c = pal::rgb(
                (36.0 + shade * 70.0) as u8,
                (36.0 + shade * 70.0) as u8,
                (42.0 + shade * 66.0) as u8,
            );
            // Opaque at the frame, fading as it dives into the flames below.
            let a = (0.35 + 0.6 * up).clamp(0.2, 0.96) * t.min(1.0);
            draw_rectangle(x, y, cell + 0.6, cell + 0.6, Color::new(c.r, c.g, c.b, a));
            y += cell;
            ri += 1.0;
        }
    }
}

/// A blocky NES fireball blast: a blinding flash, then an opaque ball of
/// stair-stepped fire that expands in discrete jumps and throws debris.
fn draw_death_blast(t: f32) {
    let cell = 4.0 * PX;
    // Blinding white-hot flash for the first couple of frames.
    if t < 0.10 {
        draw_rectangle(0.0, 0.0, RW, RH, pal::EXP_CORE);
        return;
    }
    let f = ((t - 0.10) / 0.60).clamp(0.0, 1.0);
    let step = (f * 5.0).floor() / 5.0; // 5 discrete sizes
    let r = RW * 0.14 + step * RW * 0.62;
    blocky_disc(CX, CY, r, pal::EXP_OUTER, cell);
    blocky_disc(CX, CY, r * 0.68, pal::EXP_MID, cell);
    blocky_disc(CX, CY, r * 0.36, pal::EXP_CORE, cell);
    // Chunks of debris flung outward on the same stepped clock.
    for k in 0..12u32 {
        let a = k as f32 * 0.5236;
        let d = r * (0.9 + whash(k as f32, 1.0) * 0.5);
        let dx = snap_cell(CX + a.cos() * d, cell);
        let dy = snap_cell(CY + a.sin() * d, cell);
        let col = if k % 2 == 0 { pal::CHAR } else { pal::EXP_OUTER };
        draw_rectangle(dx, dy, cell, cell, col);
    }
}

/// A filled circle rasterized as snapped horizontal bands — a chunky NES disc.
fn blocky_disc(cx: f32, cy: f32, r: f32, color: Color, cell: f32) {
    let mut yy = -r;
    while yy < r {
        let hw = (r * r - yy * yy).max(0.0).sqrt();
        let x0 = snap_cell(cx - hw, cell);
        let w = snap_cell(hw * 2.0, cell).max(cell);
        draw_rectangle(x0, snap_cell(cy + yy, cell), w + 0.6, cell + 0.6, color);
        yy += cell;
    }
}

/// Side rails that widen from a thin dark teal frame into blue-gray consoles,
/// with tread lines, red switch banks and levers.
fn draw_side_consoles() {
    use layout::*;
    let top = TOP_FRAME_H;
    let mut y = top;
    while y < RH {
        let f = ((y - top) / (RH - top)).clamp(0.0, 1.0);
        let w = RAIL_TOP_W + (CONSOLE_BOT_W - RAIL_TOP_W) * f.powf(1.4);
        let teal = y < RAIL_SPLIT;
        let c = if teal { pal::CANOPY_TEAL } else { pal::CONSOLE };
        draw_rectangle(0.0, y, w, PX, c);
        draw_rectangle(RW - w, y, w, PX, c);
        if !teal && ((y / PX) as i32 % 10 == 0) {
            draw_rectangle(0.0, y, w, PX, pal::CONSOLE_DK);
            draw_rectangle(RW - w, y, w, PX, pal::CONSOLE_DK);
        }
        y += PX;
    }
    // Bright edge tracing the inside of the frame.
    let mut y = top;
    while y < RAIL_SPLIT {
        let f = ((y - top) / (RH - top)).clamp(0.0, 1.0);
        let w = RAIL_TOP_W + (CONSOLE_BOT_W - RAIL_TOP_W) * f.powf(1.4);
        draw_rectangle(w - PX, y, PX, PX, pal::CANOPY_EDGE);
        draw_rectangle(RW - w, y, PX, PX, pal::CANOPY_EDGE);
        y += PX;
    }

    // Banks of red switches on both consoles.
    for row in 0..4 {
        let ry = 142.0 * PX + row as f32 * 9.0 * PX;
        for col in 0..3 {
            let lx = 8.0 * PX + col as f32 * 9.0 * PX;
            draw_rectangle(lx, ry, 3.0 * PX, 3.0 * PX, pal::SWITCH_RED);
            draw_rectangle(lx, ry + PX, 3.0 * PX, PX, pal::JET_DARK); // base shadow
            draw_rectangle(RW - lx - 3.0 * PX, ry, 3.0 * PX, 3.0 * PX, pal::SWITCH_RED);
            draw_rectangle(RW - lx - 3.0 * PX, ry + PX, 3.0 * PX, PX, pal::JET_DARK);
        }
    }

    // Left throttle lever + a red handle lower-right.
    draw_rectangle(16.0 * PX, 118.0 * PX, 4.0 * PX, 36.0 * PX, pal::LEVER);
    draw_rectangle(12.0 * PX, 114.0 * PX, 11.0 * PX, 8.0 * PX, pal::STICK_GRIP);
    draw_rectangle(RW - 26.0 * PX, 206.0 * PX, 10.0 * PX, 6.0 * PX, pal::LEVER_KNOB);
    draw_rectangle(RW - 24.0 * PX, 200.0 * PX, 4.0 * PX, 10.0 * PX, pal::LEVER);
}

/// Faint fixed scratches and dust specks on the canopy glass, plus a sun glint
/// that slides across as you turn toward the sun. Over the sky, under the frost.
fn draw_glass(g: &Game) {
    use layout::*;
    let spec = Color::new(0.85, 0.9, 0.95, 0.10);
    for i in 0..26u32 {
        let fx = fract((i as f32 * 12.9898).sin() * 43758.5);
        let fy = fract((i as f32 * 78.233).sin() * 12543.1);
        let x = fx * RW;
        let y = TOP_FRAME_H + fy * (PANEL_TOP - TOP_FRAME_H);
        if i % 5 == 0 {
            draw_line(x, y, x + 6.0 * PX, y - 3.0 * PX, PX, Color::new(0.9, 0.95, 1.0, 0.07));
        } else {
            draw_rectangle(x, y, PX, PX, spec);
        }
    }
    // Sun glint: a soft diagonal streak where the sun sits, once it's risen.
    let se = sky::sun_elev(g.clock);
    if se > 0.1 {
        let drift = -g.yaw * FOCAL * 0.15;
        let sx = CX + drift * 0.6;
        if sx > -40.0 * PX && sx < RW + 40.0 * PX {
            let base = se.min(1.0) * 0.12;
            for k in 0..5 {
                let kk = k as f32 - 2.0;
                let o = kk * 5.0 * PX;
                let a = base * (1.0 - kk.abs() / 3.0);
                draw_line(sx + o - 14.0 * PX, TOP_FRAME_H, sx + o + 14.0 * PX, PANEL_TOP, PX, Color::new(1.0, 0.97, 0.85, a));
            }
        }
    }
}

/// Dark top canopy bow with two rivet rows and crescent light reflections.
fn draw_canopy_bow() {
    use layout::*;
    draw_rectangle(0.0, 0.0, RW, TOP_FRAME_H, pal::CANOPY_TEAL);
    draw_rectangle(0.0, TOP_FRAME_H, RW, PX, pal::CANOPY_EDGE);

    let mut rx = 12.0 * PX;
    while rx < RW - 8.0 * PX {
        draw_rectangle(rx, 3.0 * PX, 1.5 * PX, 1.5 * PX, pal::RIVET);
        draw_rectangle(rx, 9.0 * PX, 1.5 * PX, 1.5 * PX, pal::RIVET);
        rx += 12.0 * PX;
    }
    // Crescent reflections catching the light.
    for cxp in [40.0 * PX, 96.0 * PX, RW - 96.0 * PX, RW - 40.0 * PX] {
        draw_arc(cxp, 9.0 * PX, 5.0 * PX, PI * 1.05, PI * 1.95, PX, pal::CANOPY_EDGE);
    }
    // Diagonal braces into the top corners.
    for i in 0..((22.0 * PX) as i32) {
        let d = i as f32;
        draw_rectangle(d, TOP_FRAME_H + d, PX, PX, pal::CANOPY_TEAL);
        draw_rectangle(RW - d - PX, TOP_FRAME_H + d, PX, PX, pal::CANOPY_TEAL);
    }
}

/// Horseshoe windscreen frame around the gunsight.
fn draw_windscreen_arch() {
    use layout::*;
    let thick = 4.0 * PX;
    draw_rectangle(CX - ARCH_HALF - thick * 0.5, ARCH_TOP_Y, thick, PANEL_TOP - ARCH_TOP_Y, pal::CANOPY_TEAL);
    draw_rectangle(CX + ARCH_HALF - thick * 0.5, ARCH_TOP_Y, thick, PANEL_TOP - ARCH_TOP_Y, pal::CANOPY_TEAL);
    draw_arc(CX, ARCH_TOP_Y, ARCH_HALF, 0.0, PI, thick, pal::CANOPY_TEAL);
    draw_arc(CX, ARCH_TOP_Y, ARCH_HALF - thick * 0.5, 0.2, PI - 0.2, PX, pal::CANOPY_EDGE);
    draw_rectangle(CX - ARCH_HALF + thick * 0.5, ARCH_TOP_Y + 6.0 * PX, PX, PANEL_TOP - ARCH_TOP_Y - 6.0 * PX, pal::CANOPY_EDGE);
    draw_rectangle(CX + ARCH_HALF - thick * 0.5, ARCH_TOP_Y + 6.0 * PX, PX, PANEL_TOP - ARCH_TOP_Y - 6.0 * PX, pal::CANOPY_EDGE);
}

/// Dense instrument panel: coaming, seams, twin gauge clusters, screws. Dials
/// start failing as the jet is shot up.
fn draw_panel(g: &Game) {
    use layout::*;
    draw_rectangle(30.0 * PX, PANEL_TOP - 6.0 * PX, RW - 60.0 * PX, 8.0 * PX, pal::COAMING);
    draw_rectangle(0.0, PANEL_TOP, RW, RH - PANEL_TOP, pal::PANEL);
    draw_rectangle(0.0, PANEL_TOP + 40.0 * PX, RW, PX, pal::GAUGE_FACE);

    // How many dials have failed: engine damage knocks out the right cluster,
    // heavy overall damage takes more.
    let e = g.dmg.engine;
    let hurt = (100.0 - g.hp) / 100.0;
    let d_rpm = e > 0.3; // engine rpm
    let d_fuel = e > 0.6;
    let d_lit = g.hp < 35.0; // the lit master dial
    let d_misc = hurt > 0.75;

    let _ = d_lit;

    // Left cluster — real, live flight instruments.
    inst_airspeed(44.0 * PX, 196.0 * PX, 10.0 * PX, g.speed);
    inst_attitude(68.0 * PX, 196.0 * PX, 10.0 * PX, g.pitch, g.roll);
    inst_altimeter(92.0 * PX, 196.0 * PX, 10.0 * PX, g.altitude());
    inst_turn(44.0 * PX, 217.0 * PX, 10.0 * PX, g.roll);
    inst_heading(68.0 * PX, 217.0 * PX, 10.0 * PX, g.yaw);
    inst_vsi(92.0 * PX, 217.0 * PX, 9.0 * PX, g.pitch);

    // Right cluster (engine instruments — these fail when hit).
    draw_gauge(164.0 * PX, 196.0 * PX, 10.0 * PX, Some(pal::ARC_GREEN), false, false);
    draw_gauge(188.0 * PX, 196.0 * PX, 10.0 * PX, None, false, d_rpm);
    draw_gauge(212.0 * PX, 196.0 * PX, 10.0 * PX, Some(pal::ARC_YELLOW), false, d_fuel);
    draw_gauge(164.0 * PX, 217.0 * PX, 9.0 * PX, Some(pal::ARC_RED), false, false);
    draw_gauge(188.0 * PX, 217.0 * PX, 10.0 * PX, None, false, d_rpm);
    draw_gauge(212.0 * PX, 217.0 * PX, 10.0 * PX, None, false, false);

    // Clock + a couple of tiny dials along the very bottom (fail when badly hit).
    inst_clock(40.0 * PX, 233.0 * PX, 6.0 * PX, g.clock);
    for x in [58.0, 198.0, 216.0] {
        draw_gauge(x * PX, 233.0 * PX, 5.0 * PX, None, false, d_misc);
    }

    // Screws scattered on the panel.
    for (sx, sy) in [(32.0, 184.0), (224.0, 184.0), (118.0, 186.0), (138.0, 186.0), (118.0, 230.0), (138.0, 230.0), (78.0, 207.0), (178.0, 207.0)] {
        draw_rectangle(sx * PX, sy * PX, 1.5 * PX, 1.5 * PX, pal::SCREW);
    }

    draw_soviet_markings();
}

/// Accurate period markings on the panel: a red ВВС СССР (USSR Air Force) data
/// plate with a gold star, a ЗА РОДИНУ ("For the Motherland") engraved slogan,
/// and a round ОТК factory acceptance stamp — the kind of Soviet iconography that
/// would genuinely be stencilled inside a MiG-15 cockpit.
fn draw_soviet_markings() {
    use crate::menu::{draw_star, text, text_width};

    // ---- Red data plate, left margin ----
    let px0 = 6.0 * PX;
    let py0 = 184.0 * PX;
    let pw = 26.0 * PX;
    let ph = 30.0 * PX;
    draw_rectangle(px0, py0, pw, ph, pal::SOVIET_RED);
    draw_rectangle(px0, py0, pw, ph, pal::RED_DK); // (overwritten below; keeps edge dark)
    draw_rectangle(px0 + PX, py0 + PX, pw - 2.0 * PX, ph - 2.0 * PX, pal::SOVIET_RED);
    draw_rectangle_lines(px0, py0, pw, ph, PX, pal::GOLD_DK);
    let cx = px0 + pw * 0.5;
    draw_star(cx, py0 + 7.5 * PX, 4.0 * PX, pal::GOLD);
    let s1 = 0.7 * PX;
    text("ВВС", cx - text_width("ВВС", s1) * 0.5, py0 + 13.5 * PX, s1, pal::GOLD_HI);
    let s2 = 0.6 * PX;
    text("СССР", cx - text_width("СССР", s2) * 0.5, py0 + 21.0 * PX, s2, pal::GOLD_HI);

    // ---- Engraved slogan above the left cluster ----
    let ss = 0.6 * PX;
    text("ЗА РОДИНУ", 74.0 * PX, 178.0 * PX, ss, pal::GOLD);

    // ---- Round ОТК acceptance stamp, right margin ----
    let stx = 236.0 * PX;
    let sty = 196.0 * PX;
    let r = 11.0 * PX;
    draw_circle_lines(stx, sty, r, 1.5 * PX, pal::SOVIET_RED);
    draw_circle_lines(stx, sty, r - 2.5 * PX, PX, pal::SOVIET_RED);
    let s3 = 0.6 * PX;
    text("ОТК", stx - text_width("ОТК", s3) * 0.5, sty - 3.0 * PX, s3, pal::SOVIET_RED);
}

/// One round gauge: rim bezel, face, ticks, optional colored arc, optional lit
/// center, a glass highlight, and a wandering needle. A `dead` gauge has failed:
/// a dropped, static needle, a red rim, and an occasional flicker.
fn draw_gauge(x: f32, y: f32, rad: f32, accent: Option<Color>, lit: bool, dead: bool) {
    if dead {
        let flicker = (get_time() * 9.0 + x as f64).sin() > 0.86;
        draw_circle(x, y, rad, pal::WARN_RED);
        draw_circle(x, y, rad - 1.0 * PX, pal::GAUGE_FACE);
        if !flicker {
            // Needle dropped to rest at the bottom.
            draw_line(x, y, x, y + (rad - 2.5 * PX), PX, pal::GAUGE_TICK);
        }
        draw_circle(x, y, 1.2 * PX, pal::GAUGE_TICK);
        return;
    }
    draw_circle(x, y, rad, pal::GAUGE_RIM);
    draw_circle(x, y, rad - 1.0 * PX, pal::GUNSIGHT_BODY);
    draw_circle(x, y, rad - 2.0 * PX, pal::GAUGE_FACE);

    if let Some(c) = accent {
        let mut a: f32 = 0.1;
        while a < 1.5 {
            let (s, co) = a.sin_cos();
            draw_rectangle(x + co * (rad - 2.0 * PX) - 0.6 * PX, y + s * (rad - 2.0 * PX) - 0.6 * PX, 1.4 * PX, 1.4 * PX, c);
            a += 0.16;
        }
    }

    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let (s, co) = a.sin_cos();
        draw_rectangle(x + co * (rad - 2.5 * PX) - 0.5 * PX, y + s * (rad - 2.5 * PX) - 0.5 * PX, PX, PX, pal::GAUGE_TICK);
    }

    if lit {
        draw_circle(x, y, rad * 0.35, pal::ARC_YELLOW);
    }

    let t = get_time() as f32;
    let a = (x * 0.35).sin() * 1.3 + (t * 0.8 + x * 0.05).sin() * 0.6;
    let (s, co) = a.sin_cos();
    draw_line(x, y, x + co * (rad - 2.5 * PX), y + s * (rad - 2.5 * PX), PX, pal::NEEDLE);
    draw_circle(x, y, 1.2 * PX, pal::NEEDLE);
    // Glass highlight.
    draw_circle(x - rad * 0.35, y - rad * 0.35, rad * 0.14, pal::CANOPY_EDGE);
}

// ---- Live flight instruments ----------------------------------------------

fn inst_face(x: f32, y: f32, rad: f32) {
    draw_circle(x, y, rad, pal::GAUGE_RIM);
    draw_circle(x, y, rad - 1.0 * PX, pal::GUNSIGHT_BODY);
    draw_circle(x, y, rad - 2.0 * PX, pal::GAUGE_FACE);
}
fn inst_ticks(x: f32, y: f32, rad: f32, n: i32) {
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let (s, c) = a.sin_cos();
        draw_rectangle(x + c * (rad - 2.5 * PX) - 0.5 * PX, y + s * (rad - 2.5 * PX) - 0.5 * PX, PX, PX, pal::GAUGE_TICK);
    }
}
fn needle(x: f32, y: f32, len: f32, ang: f32, w: f32, col: Color) {
    let (s, c) = ang.sin_cos();
    draw_line(x, y, x + c * len, y + s * len, w, col);
}
fn inst_hub(x: f32, y: f32) {
    draw_circle(x, y, 1.3 * PX, pal::NEEDLE);
    draw_circle(x - 0.35 * 2.0 * PX, y - 0.35 * 2.0 * PX, 1.0 * PX, pal::CANOPY_EDGE); // glass glint
}

/// Map a 0..1 value to a gauge angle sweeping ~240° clockwise through the top.
fn sweep(value: f32) -> f32 {
    PI * 0.75 + value.clamp(0.0, 1.0) * PI * 1.5
}

fn inst_airspeed(x: f32, y: f32, rad: f32, kmh: f32) {
    inst_face(x, y, rad);
    inst_ticks(x, y, rad, 12);
    // Redline arc near the top of the range.
    let mut a: f32 = sweep(0.82);
    while a < sweep(1.0) {
        let (s, c) = a.sin_cos();
        draw_rectangle(x + c * (rad - 2.0 * PX), y + s * (rad - 2.0 * PX), PX, PX, pal::ARC_RED);
        a += 0.14;
    }
    let v = (kmh - SPEED_MIN) / (SPEED_MAX - SPEED_MIN);
    needle(x, y, rad - 3.0 * PX, sweep(v), 1.2 * PX, pal::NEEDLE);
    inst_hub(x, y);
}

fn inst_altimeter(x: f32, y: f32, rad: f32, alt: f32) {
    inst_face(x, y, rad);
    inst_ticks(x, y, rad, 10);
    // Long hand = hundreds of meters, short hand = thousands.
    let hundreds = (alt / 1000.0).fract();
    let thousands = (alt / 10000.0).clamp(0.0, 1.0);
    needle(x, y, rad - 4.0 * PX, -PI / 2.0 + hundreds * TAU, PX, pal::NEEDLE);
    needle(x, y, rad - 6.0 * PX, -PI / 2.0 + thousands * TAU, 1.4 * PX, pal::GAUGE_TICK);
    inst_hub(x, y);
}

fn inst_vsi(x: f32, y: f32, rad: f32, pitch: f32) {
    inst_face(x, y, rad);
    inst_ticks(x, y, rad, 8);
    // 0 at the 9 o'clock, climb up, dive down.
    let v = (0.5 + pitch / PITCH_LIMIT * 0.45).clamp(0.0, 1.0);
    needle(x, y, rad - 3.0 * PX, PI - (v - 0.5) * PI * 1.4, PX, pal::NEEDLE);
    inst_hub(x, y);
}

fn inst_heading(x: f32, y: f32, rad: f32, yaw: f32) {
    inst_face(x, y, rad);
    // Cardinal marks on a card that rotates with heading.
    for (i, _c) in ["N", "E", "S", "W"].iter().enumerate() {
        let a = -PI / 2.0 + i as f32 / 4.0 * TAU - yaw;
        let (s, c) = a.sin_cos();
        let col = if i == 0 { pal::WARN_RED } else { pal::GAUGE_TICK };
        draw_rectangle(x + c * (rad - 2.5 * PX) - PX, y + s * (rad - 2.5 * PX) - PX, 2.0 * PX, 2.0 * PX, col);
    }
    // Fixed aircraft index at the top.
    draw_rectangle(x - 0.5 * PX, y - rad, PX, 3.0 * PX, pal::NEEDLE);
    inst_hub(x, y);
}

fn inst_turn(x: f32, y: f32, rad: f32, roll: f32) {
    inst_face(x, y, rad);
    // Little aircraft that banks with roll.
    let (s, c) = (roll * 0.6).sin_cos();
    draw_line(x - c * (rad - 3.0 * PX), y - s * (rad - 3.0 * PX), x + c * (rad - 3.0 * PX), y + s * (rad - 3.0 * PX), 1.4 * PX, pal::NEEDLE);
    // Slip ball in a tube at the bottom.
    let bx = x + (roll).clamp(-1.0, 1.0) * rad * 0.5;
    draw_rectangle(x - rad * 0.6, y + rad * 0.5, rad * 1.2, 2.5 * PX, pal::GUNSIGHT_BODY);
    draw_circle(bx, y + rad * 0.5 + PX, 1.6 * PX, pal::GAUGE_TICK);
    inst_hub(x, y);
}

fn inst_clock(x: f32, y: f32, rad: f32, clock: f32) {
    inst_face(x, y, rad);
    let hours = clock * 24.0;
    let hour_ang = -PI / 2.0 + (hours / 12.0).fract() * TAU;
    let min_ang = -PI / 2.0 + hours.fract() * TAU;
    needle(x, y, rad - 4.0 * PX, hour_ang, PX, pal::NEEDLE);
    needle(x, y, rad - 2.5 * PX, min_ang, PX, pal::GAUGE_TICK);
    draw_circle(x, y, 0.8 * PX, pal::NEEDLE);
}

/// Attitude indicator (artificial horizon): sky/ground split by a horizon that
/// pitches and banks, drawn column-by-column so it clips to the dial cleanly.
fn inst_attitude(x: f32, y: f32, rad: f32, pitch: f32, roll: f32) {
    let sky = pal::CANOPY;
    let ground = pal::LEVER_KNOB; // warm brown-ish
    let pitch_off = (pitch / PITCH_LIMIT) * rad * 0.8;
    let tan = roll.tan().clamp(-3.0, 3.0);
    let top = y - rad;
    let bot = y + rad;
    let mut px = x - rad;
    while px <= x + rad {
        // Only within the circle.
        let dx = px - x;
        let half_h = (rad * rad - dx * dx).max(0.0).sqrt();
        let coltop = y - half_h;
        let colbot = y + half_h;
        let hy = (y + pitch_off + dx * tan).clamp(coltop, colbot);
        draw_rectangle(px, coltop, PX, (hy - coltop).max(0.0), sky);
        draw_rectangle(px, hy, PX, (colbot - hy).max(0.0), ground);
        px += PX;
    }
    let _ = (top, bot);
    // Horizon line + fixed miniature aircraft.
    draw_rectangle(x - rad * 0.9, y + pitch_off - 0.5 * PX, rad * 1.8, PX, pal::ICE_HI);
    draw_rectangle(x - rad * 0.5, y - 0.5 * PX, rad, PX, pal::NEEDLE);
    draw_rectangle(x - 0.5 * PX, y - 0.5 * PX, PX, 2.0 * PX, pal::NEEDLE);
    draw_circle_lines(x, y, rad, PX, pal::GAUGE_RIM);
}

/// The ASP gyro gunsight: dark body, round speckled reflector sitting low, a
/// label plate and mount.
fn draw_gunsight() {
    use layout::*;
    let rc = REFLECTOR_CY;
    draw_rectangle(CX - 12.0 * PX, rc, 24.0 * PX, PANEL_TOP - rc + 2.0 * PX, pal::GUNSIGHT_BODY);
    draw_rectangle(CX - 13.0 * PX, rc - 2.0 * PX, 26.0 * PX, 7.0 * PX, pal::LABEL_PLATE);
    draw_rectangle(CX - 11.0 * PX, rc, 22.0 * PX, PX, pal::GUNSIGHT_BODY);
    draw_rectangle(CX - 11.0 * PX, rc + 2.0 * PX, 22.0 * PX, PX, pal::GUNSIGHT_BODY);

    draw_rectangle(CX - REFLECTOR_R - 3.0 * PX, rc - REFLECTOR_R - 4.0 * PX, (REFLECTOR_R + 3.0 * PX) * 2.0, REFLECTOR_R + 4.0 * PX, pal::GUNSIGHT_BODY);
    draw_circle(CX, rc - 4.0 * PX, REFLECTOR_R, pal::REFLECTOR);
    for i in 0..16u32 {
        let a = i as f32 * 2.3;
        let r = (i as f32 * 1.7 * PX) % REFLECTOR_R;
        draw_rectangle(CX + a.cos() * r, rc - 4.0 * PX + a.sin() * r, PX, PX, pal::REFLECTOR_SPECK);
    }
    draw_circle_lines(CX, rc - 4.0 * PX, REFLECTOR_R, 1.5 * PX, pal::GUNSIGHT_BODY);
}

/// Control stick rising from the floor, center-bottom.
/// The pilot's hand gripping the control column, rising from the bottom center.
/// The whole assembly leans with your steering input; the index finger pulls the
/// trigger when the guns fire, and the thumb punches the red button on a missile
/// launch. Purely a visual read-out of what you're doing with the controls.
fn draw_control_stick(g: &Game) {
    // Read live stick input for the lean (banking/yaw and pitch).
    let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
    let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
    let nose_up = is_key_down(KeyCode::W) || is_key_down(KeyCode::Up);
    let nose_dn = is_key_down(KeyCode::S) || is_key_down(KeyCode::Down);
    let lean = (right as i32 - left as i32) as f32; // -1..1
    let bob = (nose_dn as i32 - nose_up as i32) as f32; // pull back = toward you (down)

    let firing = is_key_down(KeyCode::Space);
    let missile = g.missile_t > 0.0;

    // Your right hand on the grip, seen over your own knee: a bare forearm comes
    // up steeply from the bottom-right, the fist wraps the (hidden) grip, and only
    // the grip's button head peeks out between thumb and fingers. It leans with
    // your input. The hand is foreshortened — big and near, arm receding below.
    let hx = CX + 2.0 * PX + lean * 12.0 * PX; // back-of-hand center
    let hy = RH - 50.0 * PX + bob * 5.0 * PX;

    // ---- Forearm: a tapered bare arm from the lower-right up to the wrist ----
    let wrist = vec2(hx + 7.0 * PX, hy + 20.0 * PX);
    let elbow = vec2(CX + 80.0 * PX, RH + 26.0 * PX); // enters below the frame, right of center
    let dir = (wrist - elbow).normalize();
    let perp = vec2(-dir.y, dir.x);
    // The arm itself (wide at the elbow, narrowing to the wrist).
    limb(elbow, 32.0 * PX, wrist, 22.0 * PX, pal::SKIN);
    limb(elbow - perp * 10.0 * PX, 7.0 * PX, wrist - perp * 7.0 * PX, 4.0 * PX, pal::SKIN_HI); // lit top edge
    limb(elbow + perp * 11.0 * PX, 9.0 * PX, wrist + perp * 7.0 * PX, 5.0 * PX, pal::SKIN_DK); // shaded underside
    // A flight-suit cuff at the very bottom edge so the arm isn't sliced off flat.
    let cuff = elbow + dir * 24.0 * PX;
    limb(elbow - dir * 6.0 * PX, 34.0 * PX, cuff, 30.0 * PX, pal::CONSOLE_DK);
    limb(cuff, 30.0 * PX, cuff + dir * 4.0 * PX, 29.0 * PX, pal::CONSOLE); // cuff rim

    // ---- Grip head welded into the top of the fist, button cluster on its face ----
    let gx = hx - 2.0 * PX;
    let gy = hy - 20.0 * PX;
    draw_rectangle(gx - 8.0 * PX, gy, 16.0 * PX, 16.0 * PX, pal::STICK_GRIP); // black grip head
    draw_rectangle(gx - 8.0 * PX, gy, 16.0 * PX, 2.0 * PX, pal::CANOPY_EDGE); // top bevel
    draw_rectangle(gx - 8.0 * PX, gy, 2.0 * PX, 16.0 * PX, pal::REFLECTOR_SPECK);
    // Fire button (lights on cannon fire) + a decorative coolie hat.
    let gun_c = if firing { pal::MUZZLE } else { pal::SWITCH_RED };
    draw_rectangle(gx - 5.0 * PX, gy + 3.0 * PX, 4.0 * PX, 4.0 * PX, gun_c);
    draw_rectangle(gx + 1.0 * PX, gy + 3.0 * PX, 4.0 * PX, 4.0 * PX, pal::ARC_GREEN);

    // ---- Back of the right hand: a rounded, contoured block, knuckles up ----
    let fx = hx - 13.0 * PX;
    let fy = hy - 8.0 * PX;
    let fw = 26.0 * PX;
    let fh = 26.0 * PX;
    draw_rectangle(fx, fy, fw, fh, pal::SKIN);
    // Round the corners so it isn't a flat brick.
    draw_circle(fx + 5.0 * PX, fy + 4.0 * PX, 5.0 * PX, pal::SKIN);
    draw_circle(fx + fw - 5.0 * PX, fy + 4.0 * PX, 5.0 * PX, pal::SKIN);
    draw_circle(fx + 5.0 * PX, fy + fh - 5.0 * PX, 5.0 * PX, pal::SKIN);
    draw_circle(fx + fw - 5.0 * PX, fy + fh - 5.0 * PX, 5.0 * PX, pal::SKIN);
    // Form: shadow on the finger (left) side and underside, light down the back.
    draw_rectangle(fx, fy + 3.0 * PX, 3.0 * PX, fh - 6.0 * PX, pal::SKIN_DK);
    draw_rectangle(fx + 6.0 * PX, fy + 2.0 * PX, 4.0 * PX, fh - 6.0 * PX, pal::SKIN_HI); // back-of-hand sheen
    draw_rectangle(fx + 4.0 * PX, fy + fh - 4.0 * PX, fw - 8.0 * PX, 3.0 * PX, pal::SKIN_DK);
    // Knuckle ridge across the top, each knuckle with a tendon down the back.
    for i in 0..4 {
        let kx = fx + 4.0 * PX + i as f32 * 6.0 * PX;
        draw_circle(kx, fy + 2.0 * PX, 2.5 * PX, pal::SKIN_HI); // knuckle bump
        draw_rectangle(kx - 0.5 * PX, fy + 5.0 * PX, PX, fh - 12.0 * PX, pal::SKIN_DK); // tendon
    }

    // ---- Fingers curling over the FRONT (left) of the grip, foreshortened ----
    // Top segment is the index finger; it curls tighter and sparks the cannon on
    // fire. Lower fingers are the ones nearer you, drawn a touch larger.
    for i in 0..4 {
        let seg_y = fy + 2.0 * PX + i as f32 * 6.0 * PX;
        let w = 9.0 * PX + i as f32 * 0.6 * PX; // nearer (lower) fingers read bigger
        let curl = if firing && i == 0 { 3.0 * PX } else { 0.0 };
        draw_rectangle(fx - 6.0 * PX + curl, seg_y, w, 5.0 * PX, pal::SKIN);
        draw_rectangle(fx - 6.0 * PX + curl, seg_y, w, PX, pal::SKIN_HI);
        draw_rectangle(fx - 6.0 * PX + curl, seg_y + 4.0 * PX, w, PX, pal::SKIN_DK); // crease between fingers
        draw_circle(fx - 6.0 * PX + curl, seg_y + 2.5 * PX, 2.5 * PX, pal::SKIN); // rounded fingertip
    }
    if firing {
        draw_rectangle(fx - 9.0 * PX, fy + PX, 4.0 * PX, 4.0 * PX, pal::MUZZLE); // cannon spark at the index finger
    }

    // ---- Thumb up the near (right) side, pressing the top button on a launch ----
    let msl_c = if missile { pal::MUZZLE } else { pal::SWITCH_RED };
    draw_rectangle(hx + 6.0 * PX, hy - 17.0 * PX, 7.0 * PX, 5.0 * PX, msl_c); // missile button
    let press = if missile { 3.0 * PX } else { 0.0 };
    let tx = hx + 6.0 * PX;
    let ty = hy - 12.0 * PX + press;
    let th = 16.0 * PX - press;
    draw_rectangle(tx, ty, 9.0 * PX, th, pal::SKIN);
    draw_circle(tx + 4.5 * PX, ty + 1.0 * PX, 4.5 * PX, pal::SKIN); // rounded thumb tip
    draw_rectangle(tx, ty, 9.0 * PX, PX, pal::SKIN_HI);
    draw_rectangle(tx + 7.0 * PX, ty, 2.0 * PX, th, pal::SKIN_DK); // outer thumb shade
}

/// A tapered limb segment: a quad from a base point of width `wb` to a tip point
/// of width `wt`, drawn as two triangles. Used for the pilot's forearm so it
/// narrows naturally instead of being a uniform tube.
fn limb(base: Vec2, wb: f32, tip: Vec2, wt: f32, col: Color) {
    let dir = (tip - base).normalize_or_zero();
    let perp = vec2(-dir.y, dir.x);
    let b1 = base + perp * wb * 0.5;
    let b2 = base - perp * wb * 0.5;
    let t1 = tip + perp * wt * 0.5;
    let t2 = tip - perp * wt * 0.5;
    draw_triangle(b1, b2, t1, col);
    draw_triangle(b2, t1, t2, col);
}

/// Aiming reticle (pipper) at boresight, above the reflector.
fn draw_reticle() {
    use layout::*;
    let r = RETICLE_R;
    draw_circle_lines(CX, CY, r, 1.5 * PX, pal::RETICLE);
    draw_circle(CX, CY, 1.2 * PX, pal::RETICLE);
    draw_rectangle(CX - 0.75 * PX, CY - r - 3.0 * PX, 1.5 * PX, 3.0 * PX, pal::RETICLE);
    draw_rectangle(CX - 0.75 * PX, CY + r, 1.5 * PX, 3.0 * PX, pal::RETICLE);
    draw_rectangle(CX - r - 3.0 * PX, CY - 0.75 * PX, 3.0 * PX, 1.5 * PX, pal::RETICLE);
    draw_rectangle(CX + r, CY - 0.75 * PX, 3.0 * PX, 1.5 * PX, pal::RETICLE);
}

/// Dark rail indicator boxes with red lights.
fn draw_rail_boxes() {
    for bx in [6.0 * PX, RW - 30.0 * PX] {
        draw_rectangle(bx, 92.0 * PX, 24.0 * PX, 16.0 * PX, pal::GUNSIGHT_BODY);
        draw_rectangle(bx, 92.0 * PX, 24.0 * PX, PX, pal::CANOPY_EDGE);
        for i in 0..3 {
            draw_rectangle(bx + 4.0 * PX + i as f32 * 7.0 * PX, 101.0 * PX, 3.0 * PX, 3.0 * PX, pal::SWITCH_RED);
        }
    }
}

/// Muzzle flash + converging tracers when firing.
fn draw_muzzle() {
    use layout::*;
    let gy = PANEL_TOP - 2.0 * PX;
    draw_line(CX - 22.0 * PX, gy, CX, CY, 1.5 * PX, pal::MUZZLE);
    draw_line(CX + 22.0 * PX, gy, CX, CY, 1.5 * PX, pal::MUZZLE);
    draw_rectangle(CX - 24.0 * PX, gy - 2.0 * PX, 4.0 * PX, 4.0 * PX, pal::MUZZLE);
    draw_rectangle(CX + 20.0 * PX, gy - 2.0 * PX, 4.0 * PX, 4.0 * PX, pal::MUZZLE);
}

fn fract(v: f32) -> f32 {
    v - v.floor()
}

/// Engine/airframe smoke streaming back over the canopy as you're shot up.
fn draw_damage_smoke(g: &Game) {
    use layout::*;
    let intensity = g.dmg.engine.max(((50.0 - g.hp).max(0.0) / 50.0) * 0.7);
    if intensity < 0.05 {
        return;
    }
    let t = get_time() as f32;
    let puffs = (3.0 + intensity * 10.0) as i32;
    for i in 0..puffs {
        let life = (t * 0.5 + i as f32 * 0.31).rem_euclid(1.0); // nose -> top
        let sway = (t * 0.8 + i as f32).sin() * 30.0 * PX;
        let x = CX + sway + (i as f32 - puffs as f32 * 0.5) * 4.0 * PX;
        let y = PANEL_TOP - life * (PANEL_TOP - 6.0 * PX);
        let sz = (3.0 + life * 12.0) * PX;
        let a = (1.0 - life) * 0.45 * intensity;
        let c = if (i & 1) == 0 { pal::SMOKE_DARK } else { pal::SMOKE_LIGHT };
        draw_rectangle(x - sz * 0.5, y - sz * 0.5, sz, sz, Color::new(c.r, c.g, c.b, a));
    }
}

/// Frost spreading across the whole cockpit once the glass is breached. It grows
/// from the edges inward and keeps thickening over time until everything is
/// encrusted — crystals, a cold blue haze, and cracks from the impact.
fn draw_canopy_ice(g: &Game) {
    let ice = g.ice;
    if ice < 0.01 {
        return;
    }
    let maxr = (CX * CX + CY * CY).sqrt();

    // Crystals across the entire view, edges-first, growing with the ice level.
    for i in 0..460u32 {
        let fx = fract((i as f32 * 12.9898).sin() * 43758.5);
        let fy = fract((i as f32 * 78.233).sin() * 12543.1);
        let x = fx * RW;
        let y = fy * RH;
        let edge = ((x - CX).powi(2) + (y - CY).powi(2)).sqrt() / maxr; // 0 center -> 1 corner
        let appear = (1.0 - edge) * 0.85;
        if ice > appear {
            let grow = (ice - appear).clamp(0.0, 1.0);
            let s = (1.0 + grow * 3.5 + fx * 2.0) * PX;
            let a = (0.45 + 0.45 * grow) * 0.9;
            draw_rectangle(x, y, s, s, Color::new(pal::FROST.r, pal::FROST.g, pal::FROST.b, a));
        }
    }

    // Cold blue haze that deepens as it fully ices over.
    if ice > 0.45 {
        let a = (ice - 0.45) * 0.6;
        draw_rectangle(0.0, 0.0, RW, RH, Color::new(0.78, 0.89, 0.98, a));
    }

    // Spidering cracks from the impact point (upper-center of the glass).
    draw_ice_cracks(ice);
}

/// Jagged cracks radiating from the bullet strike on the canopy.
fn draw_ice_cracks(ice: f32) {
    let ox = CX + 22.0 * PX;
    let oy = CY - 18.0 * PX;
    let reach = (ice * 90.0 + 10.0) * PX;
    let col = Color::new(0.90, 0.95, 1.0, (0.3 + ice * 0.5).min(0.8));
    for k in 0..6u32 {
        let base = k as f32 * 1.05;
        // Walk outward in a few jagged segments.
        let (mut x, mut y) = (ox, oy);
        let steps = 5;
        for s in 0..steps {
            let jitter = ((k * 7 + s * 13) as f32).sin() * 5.0 * PX;
            let ang = base + jitter * 0.03;
            let len = reach / steps as f32;
            let nx = x + ang.cos() * len;
            let ny = y + ang.sin() * len + jitter * 0.15;
            draw_line(x, y, nx, ny, PX, col);
            x = nx;
            y = ny;
        }
    }
    draw_rectangle(ox - 2.0 * PX, oy - 2.0 * PX, 4.0 * PX, 4.0 * PX, Color::new(0.85, 0.92, 1.0, (0.4 + ice * 0.4).min(0.85)));
}

/// Master-caution and fire lamps plus a life-support status screen.
fn draw_warnings(g: &Game) {
    use layout::*;
    let t = get_time();
    let any = g.dmg.canopy.max(g.dmg.engine).max(g.dmg.left_wing).max(g.dmg.right_wing);
    if (g.hp < 60.0 || any > 0.1) && (t * 3.0) as i32 % 2 == 0 {
        draw_rectangle(CX - 96.0 * PX, PANEL_TOP - 6.0 * PX, 16.0 * PX, 6.0 * PX, pal::CAUTION);
    }
    if g.dmg.engine > 0.4 && (t * 6.0) as i32 % 2 == 0 {
        draw_rectangle(CX + 80.0 * PX, PANEL_TOP - 6.0 * PX, 16.0 * PX, 6.0 * PX, pal::WARN_RED);
    }
    // Life-support CRT: status bars, red where a system is damaged.
    let sx = 6.0 * PX;
    let sy = PANEL_TOP + 20.0 * PX;
    draw_rectangle(sx, sy, 22.0 * PX, 18.0 * PX, pal::WARN_SCREEN);
    let rows = [
        if g.hp < 40.0 { pal::WARN_RED } else { pal::WARN_TEXT },
        if g.dmg.canopy > 0.1 { pal::WARN_RED } else { pal::WARN_TEXT },
        if g.dmg.engine > 0.1 { pal::WARN_RED } else { pal::WARN_TEXT },
    ];
    for (i, col) in rows.iter().enumerate() {
        draw_rectangle(sx + 2.0 * PX, sy + 2.0 * PX + i as f32 * 5.0 * PX, 18.0 * PX, 3.0 * PX, *col);
    }
}

/// Thick circular arc (angles in radians; arcs upward since y grows down).
fn draw_arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, thick: f32, color: Color) {
    let steps = ((a1 - a0) * r).abs().max(6.0) as i32;
    for i in 0..=steps {
        let a = a0 + (a1 - a0) * i as f32 / steps as f32;
        let x = cx + a.cos() * r;
        let y = cy - a.sin() * r;
        draw_rectangle(x - thick * 0.5, y - thick * 0.5, thick, thick, color);
    }
}
