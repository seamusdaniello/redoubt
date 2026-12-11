//! Redoubt — a 2-D first-person cockpit fighter with an NES look.
//!
//! You command a MiG-15 over the Arctic circle and shoot down incoming US jets
//! before they slip past your canopy and breach the redoubt.
//!
//! This file only wires the pieces together and does the pixel-scaling blit.
//! The parts you'll most want to edit live in their own modules:
//!   - palette.rs   every color (your main "taste" knob)
//!   - config.rs    resolution + gameplay tuning numbers
//!   - sprites.rs   the enemy jet's pixel-art grid
//!   - world.rs     sky / ground / sun / clouds
//!   - cockpit.rs   the MiG-15 canopy, panel, gauges, gunsight
//!   - hud.rs       score / hull bar / radar
//!   - enemy.rs     enemy data + 3-D->2-D projection
//!   - game.rs      state + per-frame update

mod airfield;
mod cockpit;
mod config;
mod enemy;
mod game;
mod hud;
mod menu;
mod pad;
mod palette;
mod sky;
mod sprites;
mod terrain;
mod weather;
mod world;

use config::*;
use macroquad::prelude::*;
use pad::Btn;

/// Top-level screen: the title menu, the controls card, or an active sortie.
enum Screen {
    Menu,
    Controls,
    Play,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Redoubt".to_owned(),
        window_width: WINDOW_W,
        window_height: WINDOW_H,
        fullscreen: FULLSCREEN,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Low-res buffer the whole game is drawn into, then scaled up for fat pixels.
    let target = render_target(RWI, RHI);
    target.texture.set_filter(FilterMode::Nearest);

    // Two cameras share the buffer: `world_cam` rolls (banks) with the aircraft
    // so the horizon and enemies rotate together; `ui_cam` stays upright so the
    // cockpit and HUD are fixed to the pilot.
    let mut world_cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, RW, RH));
    world_cam.render_target = Some(target.clone());
    let mut ui_cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, RW, RH));
    ui_cam.render_target = Some(target.clone());

    let mut g = game::Game::new();
    let mut pad = pad::Pad::new();
    let mut fullscreen = FULLSCREEN;
    let mut screen = Screen::Menu;
    let mut sel: usize = 0;
    // Steering sensitivity lives here so it persists across sorties.
    let mut sensitivity = SENS_DEFAULT;
    let mut sens_toast_until = 0.0f64;

    loop {
        let dt = get_frame_time();
        pad.poll(); // refresh the controller snapshot for this frame
        let ps = &pad.state;

        // F toggles fullscreen in any screen.
        if is_key_pressed(KeyCode::F) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }

        // Steering sensitivity, adjustable any time with - and =.
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            sensitivity = (sensitivity - SENS_STEP).max(SENS_MIN);
            sens_toast_until = get_time() + 1.6;
        }
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            sensitivity = (sensitivity + SENS_STEP).min(SENS_MAX);
            sens_toast_until = get_time() + 1.6;
        }
        g.sensitivity = sensitivity;

        match screen {
            Screen::Menu => {
                if is_key_pressed(KeyCode::Down)
                    || is_key_pressed(KeyCode::S)
                    || ps.pressed(Btn::Down)
                {
                    sel = (sel + 1) % menu::ITEMS.len();
                }
                if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || ps.pressed(Btn::Up)
                {
                    sel = (sel + menu::ITEMS.len() - 1) % menu::ITEMS.len();
                }
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || ps.pressed(Btn::Cross)
                    || ps.pressed(Btn::Start)
                {
                    match sel {
                        0 => {
                            g = game::Game::new();
                            screen = Screen::Play;
                        }
                        1 => screen = Screen::Controls,
                        _ => break,
                    }
                }
                if is_key_pressed(KeyCode::Escape) || ps.pressed(Btn::Circle) {
                    break;
                }
            }
            Screen::Controls => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Space)
                    || ps.pressed(Btn::Cross)
                    || ps.pressed(Btn::Circle)
                    || ps.pressed(Btn::Start)
                {
                    screen = Screen::Menu;
                }
            }
            Screen::Play => {
                if g.over && (is_key_pressed(KeyCode::R) || ps.pressed(Btn::Cross)) {
                    g = game::Game::new();
                }
                if is_key_pressed(KeyCode::Escape) || ps.pressed(Btn::Start) {
                    screen = Screen::Menu;
                }
                game::update(&mut g, dt, ps);
            }
        }

        // Camera shake: a small random throw that grows with damage.
        let (shx, shy) = if g.shake > 0.01 {
            (
                rand::gen_range(-g.shake, g.shake) * PX,
                rand::gen_range(-g.shake, g.shake) * PX,
            )
        } else {
            (0.0, 0.0)
        };

        match screen {
            Screen::Menu => {
                set_camera(&ui_cam);
                menu::draw(sel);
            }
            Screen::Controls => {
                set_camera(&ui_cam);
                menu::draw_controls(sensitivity);
            }
            Screen::Play => {
                // ---- Pass 1: the rolling world ----
                world_cam.rotation = g.view_roll().to_degrees();
                world_cam.target = vec2(RW * 0.5 + shx, RH * 0.5 + shy);
                set_camera(&world_cam);
                world::draw_world(&g);
                terrain::draw(&g.icebergs, g.pos, g.yaw, g.pitch, g.clock);
                airfield::draw(&g);
                sprites::draw_enemies(&g);
                sprites::draw_lock(&g);
                sprites::draw_bullets(&g);
                sprites::draw_missiles(&g);
                // Fog / whiteout veil over the whole world (before the cockpit).
                world::draw_weather_veil(&g);

                // ---- Pass 2: the fixed cockpit + HUD, over the same buffer ----
                set_camera(&ui_cam);
                cockpit::draw_cockpit(&g);
                hud::draw_hud(&g);
                if matches!(g.phase, game::Phase::Liftoff) {
                    menu::text_center("СЕВЕРОМОРСК", 30.0 * PX, 2.5 * PX, palette::GOLD_HI);
                    menu::text_center("SEVEROMORSK - SCRAMBLE", 50.0 * PX, 1.0 * PX, palette::GOLD);
                }
                if get_time() < sens_toast_until {
                    hud::text_center(
                        &format!("SENSITIVITY {:.1}", sensitivity),
                        90.0 * PX,
                        10.0 * PX,
                        palette::HUD_INK,
                    );
                }
                if g.over {
                    // Dark banner so the text reads over the fire or the water.
                    draw_rectangle(0.0, 88.0, RW, 64.0, Color::new(0.0, 0.0, 0.0, 0.66));
                    hud::text_center(g.reason, 104.0, 16.0, palette::TEXT_ALERT);
                    hud::text_center(
                        &format!("SCORE {}", g.score),
                        124.0,
                        12.0,
                        palette::TEXT_BRIGHT,
                    );
                    hud::text_center(
                        "PRESS R TO SCRAMBLE  -  ESC FOR MENU",
                        142.0,
                        8.0,
                        palette::HUD_INK,
                    );
                }
            }
        }

        // ---- Blit the buffer to the window, integer-scaled and letterboxed ----
        set_default_camera();
        clear_background(BLACK);
        let scale = (screen_width() / RW)
            .min(screen_height() / RH)
            .floor()
            .max(1.0);
        let dw = RW * scale;
        let dh = RH * scale;
        let ox = (screen_width() - dw) * 0.5;
        let oy = (screen_height() - dh) * 0.5;
        draw_texture_ex(
            &target.texture,
            ox,
            oy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                flip_y: true, // render targets come out vertically flipped
                ..Default::default()
            },
        );

        // Disorientation from over-using the barrel roll: swimming, doubled,
        // blurred vision. Lay translucent copies of the frame over itself, each
        // swayed a little way off on a lazy wobble — the more dizzy, the more they
        // smear apart and the stronger they read.
        if matches!(screen, Screen::Play) && g.dizzy > 0.02 {
            let t = get_time() as f32;
            let d = g.dizzy;
            let amp = d * 7.0 * scale; // how far the ghosts swim, in screen pixels
            let ghosts = [
                (t * 2.1, t * 1.7, 0.33),
                (t * 1.3 + 2.0, t * 2.6 + 1.0, 0.26),
            ];
            for (px, py, a) in ghosts {
                let gx = ox + px.sin() * amp;
                let gy = oy + py.cos() * amp;
                draw_texture_ex(
                    &target.texture,
                    gx,
                    gy,
                    Color::new(1.0, 1.0, 1.0, a * d),
                    DrawTextureParams {
                        dest_size: Some(vec2(dw, dh)),
                        flip_y: true,
                        ..Default::default()
                    },
                );
            }
        }

        // CRT pass over the composited image: fine scanlines and a soft vignette —
        // a period-display look, and a deliberately fill-heavy final pass.
        let sw = screen_width();
        let sh = screen_height();
        let line = Color::new(0.0, 0.0, 0.0, 0.12);
        let mut yy = 0.0;
        while yy < sh {
            draw_rectangle(0.0, yy, sw, 1.0, line);
            yy += 2.0;
        }
        // Layered translucent borders approximate a darkened-edge vignette.
        let steps = 10;
        for i in 0..steps {
            let f = i as f32 / steps as f32;
            let e = sw.min(sh) * 0.09 * (1.0 - f);
            let a = 0.05;
            let v = Color::new(0.0, 0.0, 0.02, a);
            draw_rectangle(0.0, 0.0, sw, e, v);
            draw_rectangle(0.0, sh - e, sw, e, v);
            draw_rectangle(0.0, 0.0, e, sh, v);
            draw_rectangle(sw - e, 0.0, e, sh, v);
        }
        next_frame().await;
    }
}
