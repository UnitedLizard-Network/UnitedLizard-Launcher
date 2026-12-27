use super::*;
use std::f32::consts::{FRAC_PI_4, FRAC_PI_8};
#[derive(Clone, Copy, Default)]
pub struct Ring {
    pub center: [f32; 2],
    pub radius: f32,
}
impl Ring {
    pub fn sector(self, [x, y]: [f32; 2], limit: bool) -> Option<usize> {
        let dx = x - self.center[0];
        let dy = y - self.center[1];
        let r = dx.hypot(dy);
        if !r.is_finite()
            || self.radius <= 0.
            || r < self.radius * 0.36
            || (limit && r > self.radius)
        {
            return None;
        }
        Some((((dx.atan2(-dy) + FRAC_PI_8) / FRAC_PI_4).floor() as i32).rem_euclid(8) as usize)
    }
    fn point(self, a: f32, r: f32) -> [f32; 2] {
        [
            self.center[0] + a.sin() * r * self.radius,
            self.center[1] - a.cos() * r * self.radius,
        ]
    }
    fn band(self, d: &mut dyn DrawContext, start: f32, end: f32, r0: f32, r1: f32, color: u32) {
        let count = if end - start > 1. { 64 } else { 10 };
        let vertex = |i, r| GuiVertex {
            pos: self.point(start + (end - start) * i as f32 / count as f32, r),
            argb: color,
        };
        let mut mesh = Vec::with_capacity(count * 2);
        for i in 0..count {
            let a = vertex(i, r0);
            let b = vertex(i, r1);
            let c = vertex(i + 1, r1);
            let e = vertex(i + 1, r0);
            mesh.push([a, b, c]);
            if r0 > 0. {
                mesh.push([a, c, e]);
            }
        }
        d.triangles(&mesh);
    }
    pub fn draw(
        self,
        d: &mut dyn DrawContext,
        map: [usize; 8],
        symbols: [usize; 8],
        style: &WheelStyle,
        selected: Option<usize>,
        hover: Option<usize>,
    ) {
        let z = self.radius / 94.;
        let label =
            |d: &mut dyn DrawContext, t: &str, [x, y]: [f32; 2], max: f32, size: f32, c: u32| {
                let w = d.text_width(t).max(1.);
                let scale = z * size.min(max / w);
                d.text_scaled(t, [x - w * scale / 2., y - 4. * scale], c, false, scale)
            };
        self.band(d, 0., std::f32::consts::TAU, 0., 0.337, 0xf215112e);
        self.band(d, 0., std::f32::consts::TAU, 0.323, 0.337, 0xff473979);
        for i in 0..8 {
            let a = i as f32 * FRAC_PI_4;
            let (lo, hi) = (a - FRAC_PI_8 + 0.016, a + FRAC_PI_8 - 0.016);
            let active = selected == Some(i);
            let hot = hover == Some(i);
            self.band(
                d,
                lo,
                hi,
                0.36,
                1.,
                if active {
                    style.color
                } else if hot {
                    0xff473783
                } else {
                    0xf4221c40
                },
            );
            self.band(
                d,
                lo,
                hi,
                if active { 0.954 } else { 0.981 },
                1.,
                if active {
                    0xffc7b9ff
                } else if hot {
                    0xff9273ff
                } else {
                    0xff49416d
                },
            );
            let [x, y] = self.point(a, 0.69);
            let side = z * 13.;
            if !symbols[i]
                .checked_sub(12)
                .and_then(|n| style.items.get(n))
                .copied()
                .flatten()
                .is_some_and(|k| d.item(k, [x - side * 0.5, y - 12. * z], side))
            {
                d.sprite(
                    &format!("unitedlizard:{}", SYMBOLS[symbols[i] % 12]),
                    [0., 0., 48., 48.],
                    [x - side * 0.5, y - 12. * z, side, side],
                    None,
                );
            }
            label(
                d,
                MENU[map[i]],
                [x, y + 7. * z],
                if i % 2 == 1 { 32. } else { 38. },
                0.74,
                WHITE,
            );
        }
        let [x, y] = self.center;
        if let Some(i) = selected {
            label(
                d,
                &format!("FELD {}", i + 1),
                [x, y - 6. * z],
                42.,
                0.6,
                ORANGE,
            );
            label(d, MENU[map[i]], [x, y + 5. * z], 49., 0.87, WHITE);
        } else {
            label(d, "Abbrechen", [x, y], 48., 0.76, WHITE);
        }
    }
}
#[derive(Default, Clone)]
pub struct LiveWheel {
    key: String,
    held: bool,
    moved: bool,
    ring: Ring,
    mouse: Option<[f32; 2]>,
    selected: Option<usize>,
    done: Option<Choice>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choice {
    Cancel,
    Run(usize),
    Edit(usize),
}
impl LiveWheel {
    pub fn start(key: String, held: bool) -> Self {
        Self {
            key,
            held,
            ..Self::default()
        }
    }
    fn track(&mut self, mouse: [f32; 2]) {
        if self.ring.radius > 0. && self.mouse != Some(mouse) {
            self.mouse = Some(mouse);
            self.selected = self.ring.sector(mouse, false);
            self.moved |= self.selected.is_some();
        }
    }
    pub fn scroll(&mut self, v: f32) {
        if v != 0. {
            self.selected = Some(self.selected.map_or(if v > 0. { 7 } else { 0 }, |i| {
                (i + if v > 0. { 7 } else { 1 }) % 8
            }));
        }
    }
    pub fn click(&mut self, mouse: [f32; 2], button: i32) {
        self.track(mouse);
        if button == 1 {
            self.done = Some(Choice::Edit(self.selected.unwrap_or(0)))
        } else if button == 0 {
            self.accept()
        }
    }
    fn accept(&mut self) {
        self.done = Some(self.selected.map_or(Choice::Cancel, Choice::Run))
    }
    pub fn press(&mut self, k: &str) {
        match k {
            "key.keyboard.escape" => self.done = Some(Choice::Cancel),
            "key.keyboard.enter" => self.accept(),
            "key.keyboard.right" | "key.keyboard.down" => self.scroll(-1.),
            "key.keyboard.left" | "key.keyboard.up" => self.scroll(1.),
            _ => {
                if let Some(i) = k
                    .strip_prefix("key.keyboard.")
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|v| (1..=8).contains(v))
                {
                    self.done = Some(Choice::Run(i - 1))
                }
            }
        }
    }
    fn release(&mut self, pos: [f32; 2]) {
        self.track(pos);
        self.held = false;
        if self.selected.is_some() || self.moved {
            self.accept()
        }
    }
    pub fn poll(&mut self, h: &dyn ClientHost) -> Option<Choice> {
        if !h.window_focused() {
            return Some(Choice::Cancel);
        }
        if self.done.is_none() && self.held && !h.is_key_down(&self.key) {
            self.release(h.cursor())
        }
        self.done.take()
    }
    pub fn draw(
        &mut self,
        h: &dyn ClientHost,
        d: &mut dyn DrawContext,
        mouse: [f32; 2],
        map: [usize; 8],
        symbols: [usize; 8],
        style: &WheelStyle,
    ) {
        let [w, b] = d.size();
        let center = [w / 2., b / 2.];
        let first = self.ring.radius == 0.;
        self.ring = Ring {
            center,
            radius: (w * 0.42).min(b * 0.395),
        };
        if first {
            h.set_pointer(center);
            self.mouse = Some(center);
        } else {
            self.track(mouse);
        }
        d.fill([0., 0., w, b], 0x6208061a);
        self.ring.draw(d, map, symbols, style, self.selected, None);
        let t = DECK_NAMES[style.id];
        d.text_scaled(t, [(w - d.text_width(t)) / 2., b * 0.04], WHITE, true, 1.);
        let text = if self.held {
            "Tab: Rad wechseln · Loslassen   •   Rechtsklick zum Belegen"
        } else {
            "Tab: Rad wechseln · 1–8   •   Rechtsklick zum Belegen   •   Esc zurück"
        };
        let tw = d.text_width(text).max(1.);
        let z = (b / 300.).min(w * 0.92 / tw);
        d.text_scaled(text, [(w - tw * z) / 2., b * 0.94], WHITE, true, z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn opened() -> LiveWheel {
        LiveWheel {
            ring: Ring {
                center: [240., 135.],
                radius: 94.,
            },
            mouse: Some([240., 135.]),
            ..LiveWheel::start("key.mouse.4".into(), true)
        }
    }
    #[test]
    fn drag_release_all_slots() {
        for i in 0..8 {
            let mut w = opened();
            let pos = w.ring.point(i as f32 * FRAC_PI_4, 1.3);
            w.release(pos);
            assert_eq!(w.done, Some(Choice::Run(i)));
            assert_eq!(w.ring.sector(pos, true), None);
        }
    }
    #[test]
    fn tap_scroll_click_and_edit() {
        let mut w = opened();
        w.release([240., 135.]);
        assert!(!w.held && w.done.is_none());
        w.scroll(1.);
        w.click([240., 135.], 0);
        assert_eq!(w.done, Some(Choice::Run(7)));
        let mut w = opened();
        w.click([302., 135.], 1);
        assert_eq!(w.done, Some(Choice::Edit(2)));
        let mut w = opened();
        w.press("key.keyboard.5");
        assert_eq!(w.done, Some(Choice::Run(4)));
    }
    #[test]
    fn cancel_does_not_run_previous_action() {
        let mut w = opened();
        w.track([240., 35.]);
        w.release([240., 135.]);
        assert_eq!(w.done, Some(Choice::Cancel));
        let mut w = opened();
        w.scroll(-1.);
        w.press("key.keyboard.escape");
        assert_eq!(w.done, Some(Choice::Cancel));
    }
}

pub const DECK_NAMES: [&str; 5] = ["Hauptrad", "Bauen", "PvP", "Makros", "Emotes"];
pub const ACCENTS: [u32; 5] = [0xff7452ef, 0xff207e73, 0xffb04261, 0xff3564cb, 0xffa15c29];
pub const ITEMS: [&str; 8] = [
    "diamond_sword",
    "ender_pearl",
    "chest",
    "apple",
    "bow",
    "compass",
    "book",
    "torch",
];
pub struct WheelStyle {
    pub color: u32,
    pub items: [Option<ItemKey>; 8],
    pub id: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Deck {
    pub map: [usize; 8],
    pub icons: [usize; 8],
    pub color: usize,
    pub commands: [String; 8],
}
impl Deck {
    pub fn preset(n: usize) -> Self {
        Self {
            map: [
                DEFAULT_MAP,
                [0, 5, 13, 14, 15, 41, 1, 24],
                [4, 2, 7, 40, 8, 1, 38, 24],
                [3, 9, 10, 11, 12, 16, 37, 24],
                [29, 30, 31, 32, 33, 34, 35, 36],
            ][n],
            icons: [0, 1, 2, 3, 4, 5, 6, 7],
            color: n,
            commands: Default::default(),
        }
    }
}
#[derive(Clone, Default)]
pub struct Decks {
    pub active: usize,
    pub loaded: bool,
    pub decks: Vec<Deck>,
    pub items: [Option<ItemKey>; 8],
}
impl Decks {
    pub fn map(&self) -> [usize; 8] {
        self.decks.get(self.active).map_or(DEFAULT_MAP, |v| v.map)
    }
    pub fn icons(&self) -> [usize; 8] {
        self.decks
            .get(self.active)
            .map_or([0, 1, 2, 3, 4, 5, 6, 7], |v| v.icons)
    }
    pub fn style(&self) -> WheelStyle {
        WheelStyle {
            color: ACCENTS[self.decks.get(self.active).map_or(0, |v| v.color)],
            items: self.items,
            id: self.active,
        }
    }
    pub fn cmd(&self, i: usize) -> &str {
        self.decks
            .get(self.active)
            .map_or("", |v| v.commands[i].as_str())
    }
    pub fn set_map(&mut self, map: [usize; 8]) {
        self.decks[self.active].map = map
    }
    pub fn decode(&mut self, t: &str) {
        self.decks = (0..5).map(Deck::preset).collect();
        let mut lines = t.lines();
        self.active = lines
            .next()
            .and_then(|v| v.parse().ok())
            .filter(|n: &usize| *n < 5)
            .unwrap_or(0);
        for deck in &mut self.decks {
            for i in 0..8 {
                if let Some(row) = lines.next() {
                    let mut p = row.splitn(4, '|');
                    let mut num = |limit| {
                        p.next()
                            .and_then(|v| v.parse::<usize>().ok())
                            .filter(|n| *n < limit)
                    };
                    if let (Some(a), Some(b), Some(c)) = (num(MENU.len()), num(20), num(5)) {
                        deck.map[i] = a;
                        deck.icons[i] = b;
                        deck.color = c;
                        deck.commands[i] = p.next().unwrap_or("").chars().take(200).collect();
                    }
                }
            }
        }
    }
    pub fn load(&mut self, h: &dyn ClientHost) {
        let file = h
            .data_files()
            .read(&ConfigPath::new("wheels11.txt").unwrap())
            .unwrap_or_default();
        self.decode(std::str::from_utf8(&file).unwrap_or(""));
        if file.is_empty() {
            if let Ok(bytes) = h.data_files().read(&ConfigPath::new("rad.bin").unwrap()) {
                if bytes.len() == 8 && bytes.iter().all(|v| *v < 16) {
                    self.decks[0].map = std::array::from_fn(|i| bytes[i] as usize);
                }
            }
            if let Ok(bytes) = h
                .data_files()
                .read(&ConfigPath::new("ansicht.txt").unwrap())
            {
                for (i, k) in String::from_utf8_lossy(&bytes)
                    .split_whitespace()
                    .skip(2)
                    .take(8)
                    .enumerate()
                {
                    self.decks[0].icons[i] = k.parse::<usize>().unwrap_or(i) % 12;
                }
            }
        }
        self.items = ITEMS.map(|n| {
            Identifier::parse(&format!("minecraft:{n}"))
                .ok()
                .and_then(|k| h.item_key(&k))
        });
        self.loaded = true;
    }
    fn encode(&self) -> String {
        let mut v = format!("{}\n", self.active);
        for d in &self.decks {
            for i in 0..8 {
                v += &format!(
                    "{}|{}|{}|{}\n",
                    d.map[i], d.icons[i], d.color, d.commands[i]
                );
            }
        }
        v
    }
    pub fn save(&self, h: &dyn ClientHost) -> bool {
        h.data_files()
            .write(
                &ConfigPath::new("wheels11.txt").unwrap(),
                self.encode().as_bytes(),
            )
            .is_ok()
    }
}
#[test]
fn wheel_roundtrip() {
    let mut d = Decks::default();
    d.decode("");
    d.active = 4;
    d.decks[4].commands[0] = "/home Ä|B".into();
    let mut b = Decks::default();
    b.decode(&d.encode());
    assert_eq!(b.active, 4);
    assert_eq!(b.decks, d.decks);
    b.decode("55\n900|45|9|bad");
    assert_eq!(b.map(), DEFAULT_MAP);
}
