//! Heads-up readouts drawn over the view: altitude, airspeed, time-of-day clock,
//! score, hull bar, radar scope, and a low-altitude warning. Resolution-aware
//! (positions use RW/RH, sizes scale with PX).

use crate::config::*;
use crate::game::Game;
use crate::palette as pal;
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub fn draw_hud(g: &Game) {
    // No instruments once the run is over — the wreck or the sinking tells it.
    if g.over {
        return;
    }
    let big = 12.0 * PX;
    let med = 10.0 * PX;
    let small = 8.0 * PX;
    let pad = 14.0 * PX;

    // Altitude (top-left) and airspeed (top-right).
    draw_text(
        format!("ALT {:>5}M", g.altitude() as i32),
        pad,
        16.0 * PX,
        big,
        pal::HUD_INK,
    );
    let spd = format!("SPD {} KMH", g.speed as i32);
    let sw = measure_text(&spd, None, big as u16, 1.0).width;
    draw_text(&spd, RW - sw - pad, 16.0 * PX, big, pal::HUD_INK);

    // Mach number under the airspeed — ambers at the compressibility onset, reds
    // at the Mach limit (the top edge of the coffin corner).
    let mach = g.mach();
    let mcol = if mach > MACH_LIMIT {
        pal::HULL_BAD
    } else if mach > MACH_BUFFET {
        pal::HULL_WARN
    } else {
        pal::HUD_DIM
    };
    let ms = format!("M {:.2}", mach);
    let mw = measure_text(&ms, None, med as u16, 1.0).width;
    draw_text(&ms, RW - mw - pad, 28.0 * PX, med, mcol);

    // G-load accelerometer under the Mach readout — reds under heavy pull or push.
    let gl = g.gload;
    let gcol = if !(REDOUT_ONSET..=GLOC_ONSET).contains(&gl) {
        pal::HULL_BAD
    } else if !(-1.0..=4.0).contains(&gl) {
        pal::HULL_WARN
    } else {
        pal::HUD_DIM
    };
    let gs = format!("{:+.1} G", gl);
    let gw = measure_text(&gs, None, med as u16, 1.0).width;
    draw_text(&gs, RW - gw - pad, 40.0 * PX, med, gcol);

    // Throttle / air-brake annunciator under the G readout.
    if g.airbrake {
        let t = "SPD BRAKE";
        let tw = measure_text(t, None, small as u16, 1.0).width;
        draw_text(t, RW - tw - pad, 52.0 * PX, small, pal::HULL_WARN);
    } else if g.boost {
        let t = "FULL THROTTLE";
        let tw = measure_text(t, None, small as u16, 1.0).width;
        draw_text(t, RW - tw - pad, 52.0 * PX, small, pal::HULL_GOOD);
    }

    // Time-of-day clock (top-center). "T" cycles presets.
    let clk = format!(
        "{}  {}",
        crate::sky::clock_hhmm(g.clock),
        g.time_mode.label()
    );
    text_center(&clk, 16.0 * PX, med, pal::HUD_DIM);

    // Faux-METAR weather strip under the clock: condition, wind, temp, QNH, vis.
    // "Y" forces the next pattern. Reds when visibility is instrument-flight low.
    let wcol = if g.wx.vis < 1600.0 {
        pal::HULL_WARN
    } else {
        pal::HUD_DIM
    };
    text_center(&g.wx.metar(), 27.0 * PX, 7.0 * PX, wcol);

    // Score + kills, survival time, wave, and missile load-out stacked down the
    // top-left under the altitude (bottom-center is the stick, bottom-left the
    // radar now).
    let wave = g.wave.max(1);
    // Jets left to down this round = still-to-scramble + those currently airborne.
    let alive = g.enemies.iter().filter(|e| e.exploding.is_none()).count() as i32;
    let remaining = g.wave_to_spawn + alive;
    let mins = (g.elapsed as i32) / 60;
    let secs = (g.elapsed as i32) % 60;
    draw_text(
        format!("SCORE {}", g.score),
        pad,
        30.0 * PX,
        small,
        pal::HUD_INK,
    );
    draw_text(
        format!("KILLS {}", g.kills),
        pad,
        42.0 * PX,
        small,
        pal::HUD_DIM,
    );
    draw_text(
        format!("TIME {}:{:02}", mins, secs),
        pad,
        54.0 * PX,
        small,
        pal::HUD_DIM,
    );
    draw_text(
        format!("WAVE {}  ({} LEFT)", wave, remaining),
        pad,
        66.0 * PX,
        small,
        pal::HUD_DIM,
    );

    let msl_col = if g.ammo_missiles > 0 {
        pal::HULL_GOOD
    } else {
        pal::HUD_DIM
    };
    let msl = if g.ammo_missiles > 0 {
        format!("MSL {}  READY", g.ammo_missiles)
    } else {
        format!(
            "MSL 0  [{}/{}]",
            g.kills % MISSILE_PER_KILLS,
            MISSILE_PER_KILLS
        )
    };
    draw_text(&msl, pad, 78.0 * PX, small, msl_col);

    // Gun barrel-heat bar: fills as you hold the trigger, reddening toward the top.
    // When it maxes out the guns lock out (OVERHEAT) until it cools back down.
    let gbw = 44.0 * PX;
    let gbx = pad + 26.0 * PX;
    let gby = 86.0 * PX;
    let heat = g.gun_heat.clamp(0.0, 1.0);
    let heatc = if g.gun_overheated {
        pal::HULL_BAD
    } else if heat > 0.65 {
        pal::HULL_WARN
    } else {
        pal::HULL_GOOD
    };
    let glabel = if g.dmg.guns >= GUNS_JAM_AT {
        pal::HULL_BAD
    } else {
        pal::HUD_DIM
    };
    draw_text("GUN", pad, gby + 5.0 * PX, small, glabel);
    draw_rectangle(gbx, gby, gbw, 5.0 * PX, pal::GAUGE_FACE);
    draw_rectangle(gbx, gby, gbw * heat, 5.0 * PX, heatc);
    draw_rectangle_lines(gbx, gby, gbw, 5.0 * PX, PX, pal::HUD_INK);

    // Vertigo bar: how disoriented the barrel rolls have left you. Only shows once
    // there's something to show; reds near the top where controls go sluggish.
    if g.dizzy > 0.01 {
        let vby = 94.0 * PX;
        let v = g.dizzy.clamp(0.0, 1.0);
        let vc = if v > 0.66 {
            pal::HULL_BAD
        } else if v > 0.33 {
            pal::HULL_WARN
        } else {
            pal::CANOPY
        };
        draw_text("VRTG", pad, vby + 5.0 * PX, small, pal::HUD_DIM);
        draw_rectangle(gbx, vby, gbw, 5.0 * PX, pal::GAUGE_FACE);
        draw_rectangle(gbx, vby, gbw * v, 5.0 * PX, vc);
        draw_rectangle_lines(gbx, vby, gbw, 5.0 * PX, PX, pal::HUD_INK);
    }

    // Battle-damage silhouette (bottom-right, above the hull bar): a top-view
    // plane whose parts redden as they're shot up.
    draw_damage_plane(g, RW - 30.0 * PX, RH - 30.0 * PX);

    // Hull integrity bar (bottom-right).
    let bw = 58.0 * PX;
    let bx = RW - bw - pad;
    let by = RH - 12.0 * PX;
    draw_text("HULL", bx, by - 2.0 * PX, small, pal::HUD_INK);
    draw_rectangle(bx, by, bw, 6.0 * PX, pal::GAUGE_FACE);
    let frac = (g.hp / 100.0).clamp(0.0, 1.0);
    let barc = if frac > 0.5 {
        pal::HULL_GOOD
    } else if frac > 0.25 {
        pal::HULL_WARN
    } else {
        pal::HULL_BAD
    };
    draw_rectangle(bx, by, bw * frac, 6.0 * PX, barc);
    draw_rectangle_lines(bx, by, bw, 6.0 * PX, PX, pal::HUD_INK);

    // Top-down radar scope (bottom-left, heading-up): shows every contact all the
    // way around you — including on your tail. (Bottom-center is the stick now.)
    draw_minimap(g, pad + 20.0 * PX, RH - pad - 20.0 * PX, 20.0 * PX);

    // Between-round banner: the sky's been cleared, the next (bigger) wave is
    // scrambling. Shows the round you just beat and what's inbound.
    if g.wave_break > 0.0 {
        text_center(
            &format!("WAVE {} CLEARED", g.wave.max(1)),
            60.0 * PX,
            16.0 * PX,
            pal::HULL_GOOD,
        );
        let next = wave_size(g.wave + 1);
        if (get_time() * 3.0) as i32 % 2 == 0 {
            text_center(
                &format!("WAVE {} INBOUND - {} BOGEYS", g.wave + 1, next),
                76.0 * PX,
                12.0 * PX,
                pal::HUD_INK,
            );
        }
    }

    // Low-altitude warning: flashes near the deck (only in free flight — not
    // during the scramble climb or the final dive).
    if g.airborne_combat() && g.altitude() < LOW_ALT_WARN && (get_time() * 4.0) as i32 % 2 == 0 {
        text_center("PULL UP", 54.0 * PX, 16.0 * PX, pal::HULL_BAD);
    }

    // Altitude-regime cues (coffin corner + service ceiling).
    if g.airborne_combat() {
        let blink = (get_time() * 4.0) as i32 % 2 == 0;
        if g.stalling && blink {
            text_center("STALL", 68.0 * PX, 16.0 * PX, pal::HULL_BAD);
        } else if mach > MACH_BUFFET && blink {
            text_center("MACH BUFFET", 68.0 * PX, 12.0 * PX, pal::HULL_WARN);
        }
        if g.altitude() > SERVICE_CEILING && (get_time() * 3.0) as i32 % 2 == 0 {
            text_center("SERVICE CEILING", 82.0 * PX, 11.0 * PX, pal::HULL_WARN);
        }
        // Flying too high: engine flameout and the pilot starving for oxygen.
        if g.flameout && blink {
            text_center(
                "FLAMEOUT - DIVE TO RELIGHT",
                118.0 * PX,
                12.0 * PX,
                pal::HULL_BAD,
            );
        }
        if g.blacked_out {
            text_center("BLACKED OUT", 132.0 * PX, 16.0 * PX, pal::HULL_BAD);
        } else if g.hypoxia > 0.3 && blink {
            text_center("HYPOXIA - DESCEND", 132.0 * PX, 12.0 * PX, pal::HULL_WARN);
        }
        // Guns cooked: barrels locked out until they cool back down.
        if g.gun_overheated && blink {
            text_center("GUNS OVERHEAT", 146.0 * PX, 12.0 * PX, pal::HULL_BAD);
        }
        // Too many barrel rolls: the world's swimming and the controls have gone mushy.
        if g.dizzy > 0.6 && blink {
            text_center("VERTIGO", 160.0 * PX, 12.0 * PX, pal::HULL_BAD);
        }
        // Whiteout: snow-and-overcast over the white deck erases the horizon.
        if g.wx.whiteout() > 0.75 && (get_time() * 3.0) as i32 % 2 == 0 {
            text_center("WHITEOUT", 96.0 * PX, 12.0 * PX, pal::HULL_WARN);
        }
        // Battle-damage callouts, stacked down the left under the load-out.
        let mut wy = 110.0 * PX;
        let mut warn = |on: bool, txt: &str| {
            if on && blink {
                draw_text(txt, pad, wy, small, pal::HULL_BAD);
                wy += 12.0 * PX;
            }
        };
        warn(g.dmg.fuel > 0.3, "FUEL FIRE");
        warn(g.dmg.engine > 0.3, "ENGINE");
        warn(g.dmg.tail > 0.3, "TAIL CONTROL");
        warn(g.dmg.guns >= GUNS_JAM_AT, "GUNS JAMMED");
        warn(g.dmg.pilot > 0.0, "PILOT WOUNDED");
    }

    // Pilot pain vignette: the view reddens and darkens at the edges when the pilot
    // is wounded, throbbing with a racing pulse.
    if g.dmg.pilot > 0.0 {
        let p = g.dmg.pilot;
        let pulse = 0.5 + 0.5 * (get_time() as f32 * 4.0).sin();
        let a = (0.12 + 0.3 * p) * (0.6 + 0.4 * pulse);
        let band = (30.0 + 60.0 * p) * PX;
        let red = Color::new(0.45, 0.0, 0.0, a);
        draw_rectangle(0.0, 0.0, RW, band, red);
        draw_rectangle(0.0, RH - band, RW, band, red);
        draw_rectangle(0.0, 0.0, band, RH, red);
        draw_rectangle(RW - band, 0.0, band, RH, red);
    }

    // Hypoxia gray-out: as oxygen starvation builds the vision tunnels in from the
    // edges in desaturated gray, closing to near-black at a full blackout.
    if g.hypoxia > 0.05 {
        let h = g.hypoxia;
        // Layered gray borders growing inward form the tunnel.
        let steps = 10;
        for i in 0..steps {
            let f = i as f32 / steps as f32;
            let band = (10.0 + h * 150.0 * (1.0 - f)) * PX;
            let a = 0.10 * h;
            let gray = Color::new(0.5, 0.52, 0.55, a);
            draw_rectangle(0.0, 0.0, RW, band, gray);
            draw_rectangle(0.0, RH - band, RW, band, gray);
            draw_rectangle(0.0, 0.0, band, RH, gray);
            draw_rectangle(RW - band, 0.0, band, RH, gray);
        }
        // Full blackout: the lights go out.
        if g.blacked_out {
            draw_rectangle(0.0, 0.0, RW, RH, Color::new(0.0, 0.0, 0.0, 0.82));
        }
    }

    // G-effects: pulling hard pools blood away from the head and the vision greys
    // and tunnels in; pushing negative-g drives blood up and the view reddens.
    let gl = g.gload;
    if gl > GLOC_ONSET {
        let f = ((gl - GLOC_ONSET) / (GLOC_MAX - GLOC_ONSET)).clamp(0.0, 1.0);
        let steps = 9;
        for i in 0..steps {
            let ff = i as f32 / steps as f32;
            let band = (6.0 + f * 130.0 * (1.0 - ff)) * PX;
            let gray = Color::new(0.45, 0.47, 0.5, 0.11 * f);
            draw_rectangle(0.0, 0.0, RW, band, gray);
            draw_rectangle(0.0, RH - band, RW, band, gray);
            draw_rectangle(0.0, 0.0, band, RH, gray);
            draw_rectangle(RW - band, 0.0, band, RH, gray);
        }
    } else if gl < REDOUT_ONSET {
        let f = ((REDOUT_ONSET - gl) / 3.0).clamp(0.0, 1.0);
        draw_rectangle(0.0, 0.0, RW, RH, Color::new(0.6, 0.02, 0.02, 0.22 * f));
    }
}

/// Heading-up top-down scope. You sit at the center pointing up; forward is up,
/// your tail is the bottom of the dial. Contacts are plotted by bearing + range;
/// close ones glow red and blink, and a contact on your six trips a rear alert.
fn draw_minimap(g: &Game, cx: f32, cy: f32, rr: f32) {
    // Scope body (opaque, so it reads cleanly over the panel and stick).
    draw_circle(cx, cy, rr + 2.0 * PX, pal::GAUGE_RIM);
    draw_circle(cx, cy, rr + PX, pal::HUD_DIM);
    draw_circle(cx, cy, rr, pal::RADAR_BG);
    draw_circle_lines(cx, cy, rr * 0.5, PX, pal::HUD_DIM);
    draw_line(cx - rr, cy, cx + rr, cy, PX, pal::HUD_DIM);
    draw_line(cx, cy - rr, cx, cy + rr, PX, pal::HUD_DIM);

    // Forward field-of-view wedge (faint) and a rotating sweep.
    for s in [-0.6f32, 0.6] {
        draw_line(
            cx,
            cy,
            cx + s.sin() * rr,
            cy - s.cos() * rr,
            PX,
            pal::GAUGE_FACE,
        );
    }
    let sweep = (get_time() as f32 * 1.8) % TAU;
    draw_line(
        cx,
        cy,
        cx + sweep.sin() * rr,
        cy - sweep.cos() * rr,
        PX,
        Color::new(pal::HUD_INK.r, pal::HUD_INK.g, pal::HUD_INK.b, 0.5),
    );

    // Forward index notch at the top.
    draw_triangle(
        vec2(cx, cy - rr - 3.0 * PX),
        vec2(cx - 2.5 * PX, cy - rr + PX),
        vec2(cx + 2.5 * PX, cy - rr + PX),
        pal::HUD_INK,
    );
    // Your ship at the center, pointing up.
    draw_triangle(
        vec2(cx, cy - 3.0 * PX),
        vec2(cx - 2.5 * PX, cy + 2.5 * PX),
        vec2(cx + 2.5 * PX, cy + 2.5 * PX),
        pal::TEXT_BRIGHT,
    );

    let mut rear = false;
    for e in &g.enemies {
        if e.exploding.is_some() {
            continue;
        }
        let rel = e.pos - g.pos;
        let bearing = rel.x.atan2(rel.z) - g.yaw; // 0 = ahead, +/-pi = behind
        let horiz = (rel.x * rel.x + rel.z * rel.z).sqrt();
        let rn = (horiz / MINIMAP_RANGE).clamp(0.0, 1.0);
        let bx = cx + bearing.sin() * rr * rn;
        let by = cy - bearing.cos() * rr * rn;
        let dist = rel.length();
        let close = dist < MINIMAP_CLOSE;
        let col = if close { pal::WARN_RED } else { pal::BLIP };
        let sz = if close { 2.2 * PX } else { 1.6 * PX };
        let blink_off = close && (get_time() * 6.0) as i32 % 2 == 0;

        // Is the contact within your vertical field of view? Elevation relative to
        // where the nose points: within the band you could bring it into your sights
        // just by turning toward it, so it stays a plain dot. Outside the band you'd
        // have to climb or dive for it — show an up/down arrow instead so you know
        // which way it's hiding.
        let elev = rel.y.atan2(horiz.max(1.0)) - g.pitch;
        const VFOV: f32 = 0.52; // ~30° half-angle — matches the forward view
        if !blink_off {
            if elev > VFOV {
                // Above you and out of sight — arrow up.
                draw_triangle(
                    vec2(bx, by - 2.6 * PX),
                    vec2(bx - 2.0 * PX, by + 1.4 * PX),
                    vec2(bx + 2.0 * PX, by + 1.4 * PX),
                    col,
                );
            } else if elev < -VFOV {
                // Below you and out of sight — arrow down.
                draw_triangle(
                    vec2(bx, by + 2.6 * PX),
                    vec2(bx - 2.0 * PX, by - 1.4 * PX),
                    vec2(bx + 2.0 * PX, by - 1.4 * PX),
                    col,
                );
            } else {
                // In (or reachable by a turn into) your sights — a dot.
                draw_rectangle(bx - sz * 0.5, by - sz * 0.5, sz, sz, col);
            }
        }
        if bearing.cos() < -0.15 && dist < MINIMAP_REAR_WARN {
            rear = true;
        }
    }
    draw_circle_lines(cx, cy, rr, PX, pal::HUD_DIM);

    // Rear-threat alert: flash the tail arc red and call it out.
    if rear && (get_time() * 5.0) as i32 % 2 == 0 {
        let mut a = TAU * 0.25;
        while a < TAU * 0.75 {
            draw_rectangle(
                cx + a.sin() * rr - PX,
                cy - a.cos() * rr - PX,
                2.0 * PX,
                2.0 * PX,
                pal::HULL_BAD,
            );
            a += 0.25;
        }
        text_center(
            "THREAT ON YOUR SIX",
            cy + rr + 10.0 * PX,
            7.0 * PX,
            pal::HULL_BAD,
        );
    }
}

/// Color a damage indicator part by how wrecked it is (0 fine .. 1 gone),
/// flashing red when critical.
fn part_color(d: f32) -> Color {
    if d >= 0.66 {
        if (get_time() * 5.0) as i32 % 2 == 0 {
            pal::HULL_BAD
        } else {
            pal::WARN_RED
        }
    } else if d >= 0.33 {
        pal::HULL_WARN
    } else if d > 0.0 {
        pal::HULL_GOOD
    } else {
        pal::HUD_DIM
    }
}

/// A tiny top-view of your jet, each surface tinted by the damage to the real
/// MiG-15 system it represents. Nose up.
fn draw_damage_plane(g: &Game, cx: f32, cy: f32) {
    let u = PX; // one little block
    let overall = (100.0 - g.hp) / 100.0;
    // Nose cannons (NR-23 / N-37) tinted by gun damage.
    draw_rectangle(
        cx - u * 0.5,
        cy - 10.0 * u,
        u,
        2.0 * u,
        part_color(g.dmg.guns),
    );
    // Forward fuselage tinted by overall hull wear.
    draw_rectangle(
        cx - u,
        cy - 8.0 * u,
        2.0 * u,
        4.0 * u,
        part_color(overall * 0.9),
    );
    // Cockpit/canopy tinted by the worse of shattered glass and a wounded pilot.
    draw_rectangle(
        cx - u,
        cy - 4.0 * u,
        2.0 * u,
        3.0 * u,
        part_color(g.dmg.canopy.max(g.dmg.pilot)),
    );
    // Mid fuselage = fuel tanks, tinted by fuel damage.
    draw_rectangle(cx - u, cy - u, 2.0 * u, 3.0 * u, part_color(g.dmg.fuel));
    // Wings (with wingtip drop tanks tinted by fuel).
    draw_rectangle(
        cx - 8.0 * u,
        cy - u,
        7.0 * u,
        2.0 * u,
        part_color(g.dmg.left_wing),
    );
    draw_rectangle(
        cx + u,
        cy - u,
        7.0 * u,
        2.0 * u,
        part_color(g.dmg.right_wing),
    );
    draw_rectangle(
        cx - 9.0 * u,
        cy - 1.5 * u,
        u,
        2.0 * u,
        part_color(g.dmg.fuel),
    );
    draw_rectangle(
        cx + 8.0 * u,
        cy - 1.5 * u,
        u,
        2.0 * u,
        part_color(g.dmg.fuel),
    );
    // Tailplane tinted by tail damage; the engine (VK-1) block by engine damage.
    draw_rectangle(
        cx - 4.0 * u,
        cy + 5.0 * u,
        8.0 * u,
        2.0 * u,
        part_color(g.dmg.tail),
    );
    draw_rectangle(
        cx - u,
        cy + 2.0 * u,
        2.0 * u,
        3.0 * u,
        part_color(g.dmg.engine),
    );
    // Fin.
    draw_rectangle(
        cx - u * 0.5,
        cy + 5.0 * u,
        u,
        2.0 * u,
        part_color(g.dmg.tail),
    );
}

/// Draw text horizontally centered at a given y (warnings and game-over).
pub fn text_center(text: &str, y: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (RW - dims.width) * 0.5, y, size, color);
}
