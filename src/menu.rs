//! Title / main-menu screen, drawn in a hand-built pixel font so the Cyrillic
//! renders as hard NES pixels (macroquad's default font has no Cyrillic). A
//! Soviet red field, a gold hammer-and-sickle, the title in Russian with the
//! English name beneath, and a menu in Russian with English subtitles — the gag
//! the whole screen is built around.
//!
//! The font and `text` helpers are public so the liftoff caption can reuse them.

use crate::config::{CX, PX, RH, RW};
use crate::palette as pal;
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Menu entries: (Russian label, English subtitle). Index 0 starts the game.
pub const ITEMS: [(&str, &str); 3] = [
    ("В БОЙ", "SCRAMBLE"),
    ("УПРАВЛЕНИЕ", "CONTROLS"),
    ("ВЫХОД", "QUIT"),
];

// ---- Pixel font (5x7) ------------------------------------------------------
// Latin and Cyrillic share glyphs where the shapes match (A/А, B/В, E/Е, H/Н,
// O/О, T/Т, X/Х, K/К, C/С); shapes that differ get their own glyph.

#[rustfmt::skip]
fn glyph(c: char) -> Option<[&'static str; 7]> {
    Some(match c {
        'A' | 'А' => [".###.","#...#","#...#","#####","#...#","#...#","#...#"],
        'B' | 'В' => ["####.","#...#","#...#","####.","#...#","#...#","####."],
        'C' | 'С' => [".####","#....","#....","#....","#....","#....",".####"],
        'D'       => ["####.","#...#","#...#","#...#","#...#","#...#","####."],
        'E' | 'Е' => ["#####","#....","#....","####.","#....","#....","#####"],
        'F'       => ["#####","#....","#....","####.","#....","#....","#....."],
        'H' | 'Н' => ["#...#","#...#","#...#","#####","#...#","#...#","#...#"],
        'I'       => ["#####","..#..","..#..","..#..","..#..","..#..","#####"],
        'K' | 'К' => ["#...#","#..#.","#.#..","##...","#.#..","#..#.","#...#"],
        'L'       => ["#....","#....","#....","#....","#....","#....","#####"],
        'M'       => ["#...#","##.##","#.#.#","#.#.#","#...#","#...#","#...#"],
        'N'       => ["#...#","##..#","#.#.#","#.#.#","#..##","#...#","#...#"],
        'O' | 'О' => [".###.","#...#","#...#","#...#","#...#","#...#",".###."],
        'Q'       => [".###.","#...#","#...#","#...#","#.#.#","#..#.",".##.#"],
        'R'       => ["####.","#...#","#...#","####.","#.#..","#..#.","#...#"],
        'S'       => [".####","#....","#....",".###.","....#","....#","####."],
        'T' | 'Т' => ["#####","..#..","..#..","..#..","..#..","..#..","..#.."],
        'U'       => ["#...#","#...#","#...#","#...#","#...#","#...#",".###."],
        'W'       => ["#...#","#...#","#...#","#.#.#","#.#.#","##.##","#...#"],
        'X' | 'Х' => ["#...#","#...#",".#.#.","..#..",".#.#.","#...#","#...#"],
        'Б'       => ["#####","#....","#....","####.","#...#","#...#","####."],
        'Д'       => [".###.",".#.#.",".#.#.",".#.#.",".#.#.","#####","#...#"],
        'З'       => [".###.","#...#","....#","..##.","....#","#...#",".###."],
        'И'       => ["#...#","#...#","#..##","#.#.#","##..#","#...#","#...#"],
        'Й'       => ["..#..","#...#","#..##","#.#.#","##..#","#...#","#...#"],
        'Л'       => [".####",".#..#",".#..#",".#..#",".#..#",".#..#","#...#"],
        'П'       => ["#####","#...#","#...#","#...#","#...#","#...#","#...#"],
        'Р'       => ["####.","#...#","#...#","####.","#....","#....","#...."],
        'У'       => ["#...#","#...#",".#.#.","..#..","..#..","..#..","..#.."],
        'Ы'       => ["#...#","#...#","#...#","###.#","#.#.#","#.#.#","###.#"],
        '(' => ["..##.",".#...",".#...",".#...",".#...",".#...","..##."],
        ')' => [".##..","...#.","...#.","...#.","...#.","...#.",".##.."],
        '!' => ["..#..","..#..","..#..","..#..","..#..",".....","..#.."],
        '-' => [".....",".....",".....","#####",".....",".....","....."],
        _ => return None,
    })
}

/// Pixel width a string occupies at font-pixel size `s`.
pub fn text_width(text: &str, s: f32) -> f32 {
    (text.chars().count() as f32 * 6.0 * s - s).max(0.0)
}

/// Draw `text` with top-left at (x, y); each font pixel is an `s`-sized block.
pub fn text(text: &str, x: f32, y: f32, s: f32, color: Color) {
    let mut cx = x;
    for ch in text.chars() {
        if let Some(g) = glyph(ch) {
            for (r, row) in g.iter().enumerate() {
                for (col, b) in row.chars().enumerate() {
                    if b == '#' {
                        draw_rectangle(
                            cx + col as f32 * s,
                            y + r as f32 * s,
                            s + 0.5,
                            s + 0.5,
                            color,
                        );
                    }
                }
            }
        }
        cx += 6.0 * s;
    }
}

/// Draw `text` horizontally centered, top at `y`.
pub fn text_center(txt: &str, y: f32, s: f32, color: Color) {
    text(txt, (RW - text_width(txt, s)) * 0.5, y, s, color);
}

// ---- Emblem ----------------------------------------------------------------

fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, th: f32, color: Color) {
    let steps = ((a1 - a0) * r).abs().max(8.0) as i32;
    for i in 0..=steps {
        let a = a0 + (a1 - a0) * i as f32 / steps as f32;
        draw_rectangle(
            cx + a.cos() * r - th * 0.5,
            cy + a.sin() * r - th * 0.5,
            th,
            th,
            color,
        );
    }
}

/// A gold five-pointed star.
pub fn draw_star(cx: f32, cy: f32, r: f32, color: Color) {
    let inner = r * 0.42;
    let mut pts = [Vec2::ZERO; 10];
    for (i, p) in pts.iter_mut().enumerate() {
        let a = -PI / 2.0 + i as f32 * PI / 5.0;
        let rad = if i % 2 == 0 { r } else { inner };
        *p = vec2(cx + a.cos() * rad, cy + a.sin() * rad);
    }
    let c = vec2(cx, cy);
    for i in 0..10 {
        draw_triangle(c, pts[i], pts[(i + 1) % 10], color);
    }
}

/// A stylized hammer and sickle, `s` roughly its overall radius.
fn draw_hammer_sickle(cx: f32, cy: f32, s: f32, color: Color) {
    let th = s * 0.17;
    // Sickle: a crescent arc opening to the right, with a little handle nub.
    arc(cx, cy, s * 0.72, 0.6, 5.68, th, color);
    let tip_x = cx + (0.6f32).cos() * s * 0.72;
    let tip_y = cy + (0.6f32).sin() * s * 0.72;
    draw_line(tip_x, tip_y, tip_x - s * 0.08, tip_y + s * 0.26, th, color);

    // Hammer: a diagonal handle crossing the sickle, with a head at the top.
    let h0 = vec2(cx - 0.38 * s, cy + 0.58 * s);
    let h1 = vec2(cx + 0.56 * s, cy - 0.46 * s);
    draw_line(h0.x, h0.y, h1.x, h1.y, th, color);
    let d = (h1 - h0).normalize();
    let p = vec2(-d.y, d.x);
    let hw = s * 0.26;
    draw_line(
        h1.x - p.x * hw,
        h1.y - p.y * hw,
        h1.x + p.x * hw,
        h1.y + p.y * hw,
        th * 1.7,
        color,
    );
}

// ---- Screens ---------------------------------------------------------------

/// Paint the title + menu. `sel` is the highlighted item index.
/// Sizes are in NES units (× PX) so the layout holds at any RES_SCALE.
pub fn draw(sel: usize) {
    background();

    // Title: РЕДУТ (Redoubt), with a dark shadow for punch.
    let st = 4.0 * PX;
    let ty = 22.0 * PX;
    text_center("РЕДУТ", ty + 1.0 * PX, st, pal::RED_DK);
    text_center("РЕДУТ", ty, st, pal::GOLD);
    text_center("(REDOUBT)", 52.0 * PX, 1.5 * PX, pal::GOLD_HI);

    // Menu items, each with its English subtitle beneath.
    let base = 86.0 * PX;
    let gap = 34.0 * PX;
    let sr = 3.0 * PX;
    for (i, (ru, en)) in ITEMS.iter().enumerate() {
        let y = base + i as f32 * gap;
        let w = text_width(ru, sr);
        let x = (RW - w) * 0.5;
        let on = i == sel;
        let col = if on { pal::GOLD_HI } else { pal::GOLD_DK };
        if on {
            text(ru, x + 1.0 * PX, y + 1.0 * PX, sr, pal::RED_DK);
        }
        text(ru, x, y, sr, col);
        text_center(
            en,
            y + sr * 7.0 + 3.0 * PX,
            1.0 * PX,
            if on { pal::GOLD } else { pal::GOLD_DK },
        );
        if on {
            let my = y + sr * 3.5;
            draw_star(x - 10.0 * PX, my, 6.0 * PX, pal::GOLD_HI);
            draw_star(x + w + 10.0 * PX, my, 6.0 * PX, pal::GOLD_HI);
        }
    }

    // A gag battle-cry, then the input hint.
    text_center("ЗА РОДИНУ!", 192.0 * PX, 1.5 * PX, pal::GOLD);
    text_center("FOR THE MOTHERLAND", 205.0 * PX, 1.0 * PX, pal::GOLD_DK);
    text_center("ARROWS - ENTER - ESC", 224.0 * PX, 1.0 * PX, pal::GOLD_DK);
}

/// The controls reference screen. `sens` is the current steering sensitivity.
pub fn draw_controls(sens: f32) {
    background();
    text_center("УПРАВЛЕНИЕ", 20.0 * PX, 3.0 * PX, pal::GOLD);
    text_center("CONTROLS", 48.0 * PX, 1.0 * PX, pal::GOLD_DK);

    let lines = [
        "KEYBOARD",
        "  A/D or L/R      ROLL (BANK)",
        "  W / S           PITCH (INVERTED)",
        "  BANK + PULL     = TURN",
        "  SHIFT           FULL THROTTLE",
        "  CTRL or B       AIR BRAKE",
        "  SPACE           GUNS",
        "  M               MISSILE",
        "  T / Y           TIME / WEATHER",
        "  F   - / =       FULLSCR / SENS",
        "",
        "GAMEPAD  (PS5 DUALSENSE)",
        "  LEFT STICK      ROLL / PITCH",
        "  L1 / R1         ROLL (BANK)",
        "  CIRCLE / SQUARE THROTTLE / BRAKE",
        "  R2 / CROSS      GUNS",
        "  L2 / TRIANGLE   MISSILE",
        "  OPTIONS         MENU",
    ];
    let mut y = 66.0 * PX;
    for l in lines {
        let col = if l.chars().next().is_some_and(|c| c != ' ') && !l.is_empty() {
            pal::GOLD // section headers
        } else {
            pal::GOLD_HI
        };
        draw_text(l, 40.0 * PX, y, 7.0 * PX, col);
        y += 13.0 * PX;
    }
    text_center(
        &format!("STEERING SENSITIVITY  {:.1}", sens),
        y + 6.0 * PX,
        1.0 * PX,
        pal::GOLD_HI,
    );
    text_center(
        "PRESS ENTER OR ESC TO RETURN",
        y + 20.0 * PX,
        1.0 * PX,
        pal::GOLD,
    );
}

/// Red field, vignette, and the big background emblem + star. Shared by screens.
fn background() {
    draw_rectangle(0.0, 0.0, RW, RH, pal::SOVIET_RED);
    draw_rectangle(0.0, 0.0, RW, 6.0 * PX, pal::RED_DK);
    draw_rectangle(0.0, RH - 6.0 * PX, RW, 6.0 * PX, pal::RED_DK);
    draw_hammer_sickle(CX, 120.0 * PX, 64.0 * PX, pal::GOLD_DK);
    draw_star(CX, 11.0 * PX, 8.0 * PX, pal::GOLD);
}
