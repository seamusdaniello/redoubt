//! Gamepad support (PS5 DualSense over USB-C or Bluetooth on macOS, via gilrs).
//!
//! `Pad` owns the gilrs context and, once per frame, pumps its events and
//! snapshots the first connected controller into a `PadState` of analog axes and
//! edge-detected buttons. The rest of the game reads `PadState` and merges it with
//! the keyboard, so either input works at once and neither is required.

use gilrs::{Axis, Button, Gilrs};

/// Logical buttons we care about, mapped from the DualSense via gilrs.
#[derive(Clone, Copy)]
pub enum Btn {
    Cross,    // South — fire / select / scramble
    Circle,   // East  — back
    Triangle, // North — missile
    Square,   // West  — (spare)
    L1,       // bank left
    R1,       // bank right
    L2,       // missile (trigger)
    R2,       // guns (trigger)
    Start,    // Options — menu / pause
    Select,   // Create/Share — cycle time of day
    Up,
    Down,
    Left,  // cycle time of day
    Right, // cycle weather
}

const N: usize = 14;

fn idx(b: Btn) -> usize {
    b as usize
}

/// A per-frame snapshot of the active controller.
pub struct PadState {
    pub connected: bool,
    pub lx: f32,
    pub ly: f32, // +1 = stick pushed up
    pub rx: f32,
    pub ry: f32,
    cur: [bool; N],
    prev: [bool; N],
}

impl PadState {
    fn new() -> Self {
        PadState {
            connected: false,
            lx: 0.0,
            ly: 0.0,
            rx: 0.0,
            ry: 0.0,
            cur: [false; N],
            prev: [false; N],
        }
    }

    pub fn down(&self, b: Btn) -> bool {
        self.cur[idx(b)]
    }

    /// True on the frame the button went from up to down.
    pub fn pressed(&self, b: Btn) -> bool {
        self.cur[idx(b)] && !self.prev[idx(b)]
    }
}

pub struct Pad {
    gilrs: Option<Gilrs>,
    pub state: PadState,
}

/// Sticks jitter around center; ignore small deflections.
const DEADZONE: f32 = 0.18;

fn deaden(v: f32) -> f32 {
    if v.abs() < DEADZONE {
        0.0
    } else {
        // Rescale so motion starts cleanly at the edge of the deadzone.
        let s = (v.abs() - DEADZONE) / (1.0 - DEADZONE);
        s.min(1.0) * v.signum()
    }
}

impl Pad {
    pub fn new() -> Self {
        // If no gamepad subsystem is available we just run keyboard-only.
        let gilrs = Gilrs::new().ok();
        Pad {
            gilrs,
            state: PadState::new(),
        }
    }

    /// Pump controller events and refresh the snapshot. Call once per frame.
    pub fn poll(&mut self) {
        let Some(gilrs) = self.gilrs.as_mut() else {
            return;
        };
        // Drain the event queue so gilrs' internal state is current.
        while let Some(_ev) = gilrs.next_event() {}

        self.state.prev = self.state.cur;
        let mut cur = [false; N];
        let (mut lx, mut ly, mut rx, mut ry) = (0.0, 0.0, 0.0, 0.0);
        let mut connected = false;

        // Use the first connected pad.
        if let Some((_id, gp)) = gilrs.gamepads().next() {
            connected = true;
            lx = deaden(gp.value(Axis::LeftStickX));
            ly = deaden(gp.value(Axis::LeftStickY));
            rx = deaden(gp.value(Axis::RightStickX));
            ry = deaden(gp.value(Axis::RightStickY));

            let p = |b: Button| gp.is_pressed(b);
            cur[idx(Btn::Cross)] = p(Button::South);
            cur[idx(Btn::Circle)] = p(Button::East);
            cur[idx(Btn::Triangle)] = p(Button::North);
            cur[idx(Btn::Square)] = p(Button::West);
            cur[idx(Btn::L1)] = p(Button::LeftTrigger);
            cur[idx(Btn::R1)] = p(Button::RightTrigger);
            // Triggers register as both an analog axis and a button; treat a strong
            // pull as pressed so they work even if the button event is missing.
            cur[idx(Btn::L2)] = p(Button::LeftTrigger2) || gp.value(Axis::LeftZ) > 0.5;
            cur[idx(Btn::R2)] = p(Button::RightTrigger2) || gp.value(Axis::RightZ) > 0.5;
            cur[idx(Btn::Start)] = p(Button::Start);
            cur[idx(Btn::Select)] = p(Button::Select);
            cur[idx(Btn::Up)] = p(Button::DPadUp);
            cur[idx(Btn::Down)] = p(Button::DPadDown);
            cur[idx(Btn::Left)] = p(Button::DPadLeft);
            cur[idx(Btn::Right)] = p(Button::DPadRight);
        }

        self.state.connected = connected;
        self.state.lx = lx;
        self.state.ly = ly;
        self.state.rx = rx;
        self.state.ry = ry;
        self.state.cur = cur;
    }
}
