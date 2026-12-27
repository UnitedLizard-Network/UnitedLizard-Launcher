// Fixed 15-unit typing section and independent navigation and keypad grids.
// The same rectangles drive rendering, hover, clicking and drag-and-drop.
fn keyboard_layout(us: bool, size: usize, mut emit: impl FnMut(&'static str, Rect)) {
    const UNIT: f32 = 288. / 15.;
    let small = matches!(size, 2 | 3);
    let fn_row = size < 3;
    let width = match size {
        1 => 352.4,
        2 | 3 => 16. * UNIT - 1.6,
        4 => 15. * UNIT - 1.6,
        _ => 430.4,
    };
    let zoom = 430.4 / width;
    let mut cap = |k, [x, y, w, h]: Rect| {
        let ry = if fn_row { y } else { 94. + (y - 111.) * 1.25 };
        let rh = if fn_row { h } else { (h + 2.) * 1.25 - 2. };
        emit(k, [25. + (x - 25.) * zoom, ry, (w + 1.6) * zoom - 1.6, rh]);
    };
    let y = |row: usize| {
        if row == 0 {
            94.
        } else {
            96. + row as f32 * 15.
        }
    };
    let mut row = |r: usize, text: &'static str| {
        let mut x = 0.;
        for k in text.split_ascii_whitespace() {
            let width = match k {
                "Back" => 2.,
                "Tab" => 1.5,
                "Caps" => 1.75,
                "Shift" if us => 2.25,
                "RSh" if small => 1.75,
                "RSh" => 2.75,
                "Enter" => 2.25,
                "#" if us => 1.5,
                "Space" => 6.25,
                "AltGr" | "Menu" | "RCtrl" if small => 1.,
                "Shift" | "Ctrl" | "Alt" | "Win" | "AltGr" | "RWin" | "Menu" | "RCtrl" => 1.25,
                _ => 1.,
            };
            cap(k, [25. + x * UNIT, y(r), width * UNIT - 1.6, 13.]);
            x += width;
        }
    };
    row(
        1,
        if fn_row {
            "^ 1 2 3 4 5 6 7 8 9 0 ß ´ Back"
        } else {
            "Esc 1 2 3 4 5 6 7 8 9 0 ß ´ Back"
        },
    );
    if us {
        row(2, "Tab Q W E R T Y U I O P Ü + #");
        row(3, "Caps A S D F G H J K L Ö Ä Enter");
        row(4, "Shift Z X C V B N M , . -_ RSh");
    } else {
        row(2, "Tab Q W E R T Z U I O P Ü +");
        row(3, "Caps A S D F G H J K L Ö Ä #");
        row(4, "Shift < Y X C V B N M , . -_ RSh");
    }
    row(
        5,
        if small {
            "Ctrl Win Alt Space AltGr Menu RCtrl"
        } else {
            "Ctrl Win Alt Space AltGr RWin Menu RCtrl"
        },
    );
    if !us {
        cap("Enter", [25. + 13.75 * UNIT, y(2), UNIT * 1.25 - 1.6, 28.]);
    }
    if fn_row {
        cap("Esc", [25., y(0), UNIT - 1.6, 13.]);
        for (i, k) in "F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12"
            .split_ascii_whitespace()
            .enumerate()
        {
            let x = 2. + i as f32 + (i / 4) as f32 * 0.5;
            cap(k, [25. + UNIT * x, y(0), UNIT - 1.6, 13.]);
        }
    }
    if small {
        for (r, c, k) in [
            (1, 15, "Del"),
            (2, 15, "PgUp"),
            (3, 15, "PgDn"),
            (4, 15, "End"),
            (4, 14, "Up"),
            (5, 13, "Left"),
            (5, 14, "Down"),
            (5, 15, "Right"),
        ] {
            cap(k, [25. + UNIT * c as f32, y(r), UNIT - 1.6, 13.]);
        }
        if fn_row {
            cap("Home", [25. + 15. * UNIT, y(0), UNIT - 1.6, 13.]);
        }
        return;
    }
    if size == 4 {
        return;
    }
    for (r, keys) in [
        (0, "Print Scroll Pause"),
        (1, "Ins Home PgUp"),
        (2, "Del End PgDn"),
        (4, "_ Up _"),
        (5, "Left Down Right"),
    ] {
        for (c, k) in keys.split_ascii_whitespace().enumerate() {
            if k != "_" {
                cap(k, [320. + 19. * c as f32, y(r), 17.4, 13.]);
            }
        }
    }
    if size == 1 {
        return;
    }
    for (r, keys) in [
        (1, "Num / * minus"),
        (2, "N7 N8 N9 N+"),
        (3, "N4 N5 N6"),
        (4, "N1 N2 N3 NEnt"),
        (5, "N0 _ N."),
    ] {
        for (c, k) in keys.split_ascii_whitespace().enumerate() {
            if k == "_" {
                continue;
            }
            let w = if k == "N0" { 37. } else { 18.5 };
            let h = if matches!(k, "N+" | "NEnt") { 28. } else { 13. };
            cap(k, [383. + 18.5 * c as f32, y(r), w - 1.6, h]);
        }
    }
}
fn saved_key(name: &str) -> &str {
    match name {
        "key.keyboard.keypad.decimal" => "key.keyboard.keypad.period",
        "key.keyboard.<" => "key.keyboard.world.1",
        _ => name,
    }
}

const SIZES: [&str; 5] = ["100%", "TKL", "75%", "65%", "60%"];
const WHEEL_UP: &str = "key.mouse.scroll.up";
const WHEEL_DOWN: &str = "key.mouse.scroll.down";
fn wheel_code(up: bool) -> &'static str {
    if up { WHEEL_UP } else { WHEEL_DOWN }
}

#[derive(Default, Clone)]
struct KeyView {
    size: usize,
    mouse: bool,
    now: u64,
    hover: String,
    since: u64,
    pulses: std::collections::BTreeMap<String, (u64, bool)>,
}
impl KeyView {
    fn reset(&mut self) {
        *self = Self {
            size: self.size,
            ..Default::default()
        };
    }
    fn pulse(&mut self, code: &str, held: bool) {
        self.pulses.insert(code.into(), (self.now, held));
    }
    fn frame(&mut self, now: u64, code: &str, down: impl Fn(&str) -> bool) {
        self.now = now;
        if self.hover != code {
            self.hover = code.to_owned();
            self.since = now;
        }
        self.pulses.retain(|key, (last, held)| {
            if *held {
                *held = down(key);
                if *held {
                    *last = now;
                }
            }
            now.saturating_sub(*last) < 180
        });
    }
    fn travel(&self, k: &str) -> f32 {
        self.pulses.get(k).map_or(0., |(t, _)| {
            let f = (self.now.saturating_sub(*t) as f32 / 180.).clamp(0., 1.);
            1.6 * (1. - f) * (1. - f)
        })
    }
}
impl Ui {
    pub(super) fn screen_scroll(&mut self, delta: f64, mods: u32) -> bool {
        if !delta.is_finite() || delta == 0. || !matches!(self.page, 1 | 4 | 6) {
            return false;
        }
        let code = wheel_code(delta > 0.);
        if self.page == 1 {
            self.keyview.pulse(code, false);
        }
        if self.capture {
            self.bind(code.into(), mods & 15);
        } else if self.page == 4 {
            self.test = format!("{}  + {}", night::short(code), mods & 15);
        } else if self.page != 1 {
            return false;
        }
        true
    }
    pub(super) fn play_scroll(&mut self, steps: i32, mods: u32) -> Flow {
        if steps == 0 {
            return Flow::Continue;
        }
        let k = wheel_code(steps > 0);
        if let Some(i) = self
            .saved
            .iter()
            .position(|e| e.event == 0 && e.key == k && e.mods == mods && !e.code.is_empty())
        {
            self.next = Some(i);
            if self.saved[i].block {
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }
}
