include!("sync.rs");
include!("studio.rs");
use super::*;
#[path = "night.rs"]
mod night;
use night::VIOLET;
use vm::Vm;
const CHANNEL: &str = "unitedlizard:bridge_v1";
type Rect = [f32; 4];
const TABS: [&str; 6] = [
    "Tastatur",
    "Aktionen",
    "Konflikte",
    "Test",
    "Profile",
    "Makros",
];
const WE: [&str; 24] = [
    "pos1", "pos2", "set", "replace", "walls", "faces", "copy", "cut", "paste", "undo", "redo",
    "rotate", "flip", "stack", "move", "expand", "contract", "sphere", "cyl", "smooth", "count",
    "size", "deselect", "outline",
];
const PANELS: [&str; 16] = [
    "LizardMods",
    "Tastatur",
    "Aktionen",
    "Konflikte",
    "Tastentest",
    "Profile",
    "Makros",
    "LizardBuild / WorldEdit",
    "Freunde und Gruppen",
    "Galerie",
    "Cosmetics",
    "Minispiele",
    "LizardWheel",
    "HUD-Editor",
    "Bild und Bewegung",
    "Bauvorschau",
];
include!("keyboard.rs");
fn key(k: &str, de: bool) -> String {
    if k == "WheelUp" || k == "WheelDown" {
        return wheel_code(k == "WheelUp").into();
    }
    if matches!(k, "M1" | "M2" | "M3" | "M4" | "M5") {
        return format!(
            "key.mouse.{}",
            match k {
                "M1" => "left",
                "M2" => "right",
                "M3" => "middle",
                _ => &k[1..],
            }
        );
    }
    let s = match k {
        "Esc" => "escape",
        "Ins" => "insert",
        "Del" => "delete",
        "PgUp" => "page.up",
        "PgDn" => "page.down",
        "Back" => "backspace",
        "Ctrl" => "left.control",
        "Shift" => "left.shift",
        "Alt" => "left.alt",
        "Win" => "left.win",
        "RWin" => "right.win",
        "RCtrl" => "right.control",
        "RSh" => "right.shift",
        "AltGr" => "right.alt",
        "Caps" => "caps.lock",
        "Num" => "num.lock",
        "minus" => "keypad.subtract",
        "N+" => "keypad.add",
        "NEnt" => "keypad.enter",
        "N." => "keypad.period",
        "<" => "world.1",
        "Print" => "print.screen",
        "Scroll" => "scroll.lock",
        "/" => "keypad.divide",
        "*" => "keypad.multiply",
        "ß" => "minus",
        "´" => "equal",
        "Ü" => "left.bracket",
        "+" => "right.bracket",
        "Ö" => "semicolon",
        "Ä" => "apostrophe",
        "#" => "backslash",
        "^" => "grave.accent",
        "-_" => "slash",
        "," => "comma",
        "." => "period",
        "Y" if de => "z",
        "Z" if de => "y",
        s if s.starts_with('N') && s.len() == 2 => {
            return format!("key.keyboard.keypad.{}", &s[1..]);
        }
        _ => k,
    };
    format!("key.keyboard.{}", s.to_lowercase())
}
fn path(s: &str) -> ConfigPath {
    ConfigPath::new(s).unwrap()
}
fn read(h: &dyn ClientHost, s: &str) -> String {
    h.data_files()
        .read(&path(s))
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_default()
}
#[derive(Default, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub code: String,
    pub key: String,
    pub mods: u32,
    pub block: bool,
    pub event: usize,
}
fn title_command(cmd: &str) -> TitleRequest {
    match cmd {
        "play" => TitleRequest::Connect("UnitedLizard.net".into()),
        "world" => TitleRequest::WorldList,
        "options" => TitleRequest::Options,
        "quit" => TitleRequest::Quit,
        "settings" => TitleRequest::Mods,
        _ => TitleRequest::ServerList,
    }
}

#[derive(Default, Clone)]
pub struct Ui {
    local_clipboard: Option<String>,
    pub(super) wardrobe: Wardrobe,
    studio: Studio,
    pub home_list: bool,
    pub retry: bool,
    pub retry_button: Option<Rect>,
    pub connecting: u64,
    social: usize,
    network: Network,
    net_input: NetworkInput,
    code_anchor: Option<usize>,
    text_mouse: TextMouse,
    history_offset: usize,
    pub stock_pause: bool,
    blocks: bool,
    debug_panel: bool,
    block_offset: usize,
    folder: usize,
    tags: [usize; 12],
    block_drag: Option<(bool, usize)>,
    simulation: Option<(String, Vm)>,
    trace: String,
    sim_line: Option<usize>,
    group: usize,
    stars: u64,
    native_values: [usize; 15],
    settings_child: Option<usize>,
    pause_tab: u8,
    local_world: bool,
    pause_return: Option<(usize, u8)>,
    last_view: Option<usize>,
    opened_at: u64,
    fade: f32,
    pub hud_at: [u8; 2],
    layout: Layout,
    pub symbols: [usize; 8],
    options: [bool; FLAGS.len()],
    numbers: [usize; 6],
    wind_values: [usize; WIND_KEYS.len()],
    wind_drag: Option<(usize, Rect)>,
    debug_source: Option<(usize, String)>,
    undo: VecDeque<(usize, String, usize)>,
    redo: VecDeque<(usize, String, usize)>,
    shape_radius: i32,
    join_failed: bool,

    pub page: usize,
    category: usize,
    more_tools: bool,
    pub pending: String,
    pub(super) hits: Vec<(Rect, String)>,
    pub note: String,
    pub loaded: bool,
    pub profile: usize,
    pub entries: Vec<Entry>,
    pub saved: Vec<Entry>,
    pan: f32,
    pub enabled: [bool; 5],
    pub mesh: Vec<Pos>,
    cards: [u8; 12],
    show: u16,
    pair: Vec<usize>,
    attempts: usize,
    pub index: usize,
    pub caps: usize,
    pub wire: bool,
    pub auto: bool,
    pub vm: Vm,
    pub gallery: usize,
    pub shot: usize,
    pub thumb: Vec<u8>,
    pub log: VecDeque<String>,
    pub board: String,
    pub match_text: String,
    pub online: bool,
    pub offline: bool,
    focus: usize,
    argument: String,
    cursor: usize,
    drag: Option<usize>,
    pub capture: bool,
    pub us: bool,
    keyview: KeyView,
    pub mods: u32,
    pub binds: Vec<RegisteredKeyBind>,
    pub test: String,
    pub list: usize,
    pub wheel: usize,
    pub decks: radial::Decks,
    sheet: usize,
    wheel_drag: Option<usize>,
    confirm: bool,
    pub low: bool,
    pub next: Option<usize>,
    pub shadow: Option<(Pos, Pos, u8, u8, u8)>,
    editor_ring: Option<Ring>,
    wheel_key: String,
    rebind_wheel: bool,
    pub dirty: bool,
}
const EVENTS: [&str; 4] = ["Taste", "Weltstart", "HP < 10", "Manuell"];
fn inside([x, y, w, h]: Rect, [a, b]: [f32; 2]) -> bool {
    a >= x && a < x + w && b >= y && b < y + h
}
struct Paint<'a> {
    d: &'a mut dyn DrawContext,
    mouse: [f32; 2],
    pub(super) hits: Vec<(Rect, String)>,
    x: f32,
    y: f32,
    origin: [f32; 2],
}
impl Paint<'_> {
    fn rect(&self, [x, y, w, h]: Rect) -> Rect {
        [
            self.origin[0] + x * self.x,
            self.origin[1] + y * self.y,
            w * self.x,
            h * self.y,
        ]
    }
    fn fill(&mut self, r: Rect, c: u32) {
        self.d.fill(self.rect(r), c)
    }
    fn text(&mut self, x: f32, y: f32, s: &str, c: u32, z: f32) {
        self.d.text_scaled(
            s,
            [self.origin[0] + x * self.x, self.origin[1] + y * self.y],
            c,
            false,
            z * self.x.min(self.y),
        )
    }
    fn button(&mut self, r: Rect, l: &str, a: impl Into<String>, on: bool) {
        let [x, y, w, h] = r;
        let rect = self.rect(r);
        let hot = inside(rect, self.mouse);
        self.hits.push((rect, a.into()));
        self.fill(
            r,
            if hot {
                0xff483875
            } else if on {
                VIOLET
            } else {
                0xff211c38
            },
        );
        if on || hot {
            self.fill([x, y + h - 1., w, 1.], 0xffb7a5ff)
        }
        let n = self.d.text_width(l).max(1.);
        let z = ((w - 3.) / n).min(1.).min(h / 10.);
        self.text(x + (w - n * z) / 2., y + (h - 8. * z) / 2., l, WHITE, z);
    }
    fn grid(
        &mut self,
        i: usize,
        cols: usize,
        top: f32,
        label: &str,
        a: impl Into<String>,
        on: bool,
    ) {
        let w = 452. / cols as f32;
        self.button(
            [
                15. + w * (i % cols) as f32,
                top + 21. * (i / cols) as f32,
                w - 3.,
                18.,
            ],
            label,
            a,
            on,
        )
    }
}
impl Ui {
    pub fn equipped(&self) -> Look {
        self.studio.saved
    }
    pub fn load(&mut self, h: &dyn ClientHost) {
        let cfg = read(h, "classic.txt");
        let mut it = cfg
            .split_whitespace()
            .map(|t| t.parse::<usize>().unwrap_or(0));
        self.profile = it.next().unwrap_or(0).min(4);
        self.caps = it.next().unwrap_or(0) % 4;
        self.studio.saved = read(h, "cosmetics.txt")
            .trim()
            .parse::<u64>()
            .map(Look::decode)
            .unwrap_or_else(|_| Look {
                back: [0, 4, 2, 3][self.caps],
                ..Look::default()
            });
        self.studio.show = self.studio.saved;
        self.studio.slots =
            std::array::from_fn(|i| Studio::slot_read(&read(h, &Studio::slot_file(i))));
        self.gallery = it.next().unwrap_or(0) % 12;
        self.us = it.next() == Some(1);
        self.keyview.size = it.next().filter(|n| *n < SIZES.len()).unwrap_or_default();
        let a = read(h, "ansicht.txt");
        (self.hud_at, self.symbols) = decode_view(&a);
        self.shape_radius = num(h, "radius", 4.).clamp(1, 10) as i32;
        self.group = 2;
        self.stars = read(h, "favorites.txt")
            .parse()
            .unwrap_or((1 << 17) | (1 << 8));
        if let Some(file) = server_file(h) {
            if let Ok(n) = read(h, &file).parse::<usize>() {
                self.profile = n.min(4)
            }
        }
        self.loaded = true;
        self.load_profile(h);
    }
    fn load_profile(&mut self, h: &dyn ClientHost) {
        self.layout = Layout::read(&read(h, &format!("hud-{}.txt", self.profile)));
        let tags = h
            .data_files()
            .read(&path(&format!("folders-{}.bin", self.profile)))
            .unwrap_or_default();
        self.tags = std::array::from_fn(|i| tags.get(i).copied().unwrap_or(1) as usize % 4);
        self.trace.clear();
        self.simulation = None;
        self.sim_line = None;
        self.block_offset = 0;
        self.undo.clear();
        self.redo.clear();
        self.debug_source = None;
        self.entries = (0..12)
            .map(|i| {
                let raw = read(h, &format!("key-{}-{i}.txt", self.profile));
                let mut it = raw.splitn(6, '\n');
                Entry {
                    name: it
                        .next()
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("Makro {}", i + 1)),
                    key: saved_key(it.next().unwrap_or_default()).into(),
                    mods: it.next().and_then(|s| s.parse().ok()).unwrap_or(0),
                    block: it.next() == Some("1"),
                    event: it.next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0) % 4,
                    code: it.next().unwrap_or("").into(),
                }
            })
            .collect();
        self.saved = self.entries.clone();
        self.index = 0;
        self.cursor = 0;
        self.dirty = false;
    }
    fn config(&self, h: &dyn ClientHost) -> bool {
        h.data_files()
            .write(
                &path("classic.txt"),
                format!(
                    "{} {} {} {} {}",
                    self.profile, self.caps, self.gallery, self.us as u8, self.keyview.size
                )
                .as_bytes(),
            )
            .is_ok()
    }
    fn save(&mut self, h: &dyn ClientHost, i: usize) {
        let e = &self.entries[i];
        let s = format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            e.name, e.key, e.mods, e.block as u8, e.event, e.code
        );
        self.note = if h
            .data_files()
            .write(
                &path(&format!("key-{}-{i}.txt", self.profile)),
                s.as_bytes(),
            )
            .is_ok()
        {
            self.saved[i] = self.entries[i].clone();
            self.dirty = self.entries != self.saved;
            "Gespeichert"
        } else {
            "Schreibfehler"
        }
        .into()
    }
    pub fn page(&mut self, n: usize) {
        if self.page != n && !(matches!(self.page, 8 | 11) && matches!(n, 8 | 11)) {
            self.argument.clear()
        }
        self.hits.clear();
        self.rebind_wheel = false;
        self.editor_ring = None;
        self.studio.drag = None;
        self.studio.confirm_slot = false;
        if n == 10 {
            self.studio.show = self.studio.saved;
        }
        self.net_input = NetworkInput::default();
        self.code_anchor = None;
        self.wind_drag = None;
        self.text_mouse = TextMouse::default();
        self.keyview.reset();
        self.page = n;
        if n == 0 {
            self.category = 0;
        }
        self.list = 0;
        self.focus = 0;
        self.capture = false;
        self.confirm = false;
        self.drag = None;
        self.note.clear();
        if n == 8 {
            self.network_focus();
        }
        if n != 8 && n != 11 && n != 7 {
            self.argument.clear()
        }
    }
    pub fn hit(&self, m: [f32; 2]) -> String {
        if let Some(i) = self.editor_ring.and_then(|r| r.sector(m, true)) {
            return format!("wheel:{i}");
        }
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| inside(*r, m))
            .map(|(_, a)| a.clone())
            .unwrap_or_default()
    }
    pub fn pause_escape(&self) -> &'static str {
        if self.pause_tab == 0 {
            "resume"
        } else {
            "pausehome"
        }
    }
    pub fn reset_pause(&mut self) {
        if self.last_view == Some(101) {
            self.last_view = None;
            self.hits.clear();
        }
        self.stock_pause = false;
        self.pause_tab = 0;
        self.pause_return = None;
        self.settings_child = None;
    }
    fn pause_navigation(&mut self, cmd: &str) -> bool {
        self.pause_tab = match cmd {
            "pausemore" => 1,
            "pauseoptions" => 2,
            "pausehome" => 0,
            _ => return false,
        };
        self.hits.clear();
        true
    }
    pub fn active(&self, h: &dyn ClientHost, id: &str) -> bool {
        id == "paused" && !self.stock_pause
            || id == "title"
            || id == "mod" && h.mod_screen() == Some(ID)
    }
    fn conflicts(&self, key: &str, m: u32) -> Vec<String> {
        if key.is_empty() {
            return vec![];
        }
        self.binds
            .iter()
            .filter(|b| b.key == key && b.modifiers == m)
            .map(|b| b.id.clone())
            .chain(
                self.entries
                    .iter()
                    .enumerate()
                    .filter(|(i, e)| *i != self.index && e.key == key && e.mods == m)
                    .map(|(_, e)| e.name.clone()),
            )
            .collect()
    }
    fn bind(&mut self, k: String, m: u32) {
        self.capture = false;
        let warn = !self.conflicts(&k, m).is_empty();
        let e = &mut self.entries[self.index];
        e.key = k;
        e.mods = m;
        e.event = 0;
        self.note.clear();
        self.dirty = true;
        self.note = if warn {
            "Konflikt! Belegung prüfen und speichern"
        } else {
            "Taste zugewiesen • Speichern"
        }
        .into()
    }
    fn checkpoint(&mut self) {
        if self.undo.len() >= 32 {
            self.undo.pop_front();
        }
        self.undo.push_back((
            self.index,
            self.entries[self.index].code.clone(),
            self.cursor,
        ));
        self.redo.clear();
    }
    fn rewind(&mut self, forward: bool) {
        let (from, to) = if forward {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some((i, code, c)) = from.pop_back() {
            to.push_back((
                i,
                std::mem::replace(&mut self.entries[i].code, code),
                if self.index == i { self.cursor } else { 0 },
            ));
            self.index = i;
            self.cursor = c;
            self.code_anchor = None;
            self.focus = 1;
            self.dirty = self.saved != self.entries;
            self.note.clear();
        }
    }
    fn save_view(&mut self, h: &dyn ClientHost) {
        let data = self
            .hud_at
            .iter()
            .map(|n| n.to_string())
            .chain(self.symbols.iter().map(|n| n.to_string()))
            .collect::<Vec<_>>()
            .join(" ");
        self.note = if h
            .data_files()
            .write(&path("ansicht.txt"), data.as_bytes())
            .is_ok()
        {
            "Ansicht gespeichert"
        } else {
            "Speichern fehlgeschlagen"
        }
        .into();
    }
    pub fn insert(&mut self, s: &str) {
        self.text_mouse.menu = None;
        self.text_mouse.last_click = None;
        self.text_mouse.drag = None;
        if self.page == 8 {
            if self.focus == 3 {
                self.network_insert(s);
            }
            return;
        }
        if self.focus == 1 && self.page == 6 && self.blocks {
            return;
        }
        if self.focus == 1 {
            self.replace_code(s);
            return;
        }
        if self.page == 6 && matches!(self.focus, 2 | 3) {
            self.paste_value(s);
            return;
        }
        let e = &mut self.entries[self.index];
        match self.focus {
            2 => {
                if e.name.len() + s.len() < 48 && !s.contains(['\n', '\r']) {
                    e.name.push_str(s);
                    self.note.clear();
                    self.dirty = true
                }
            }
            3 => {
                if self.argument.len() + s.len() <= 200 && !s.contains(['\n', '\r']) {
                    self.argument.push_str(s);
                    self.list = 0
                }
            }
            _ => (),
        }
    }
    pub fn press(&mut self, h: &dyn ClientHost, k: &str, m: u32) {
        if self.page == 1 {
            self.keyview.pulse(k, true);
        }
        if self.rebind_wheel {
            self.rebind_wheel = false;
            if k == "key.keyboard.escape" {
                self.note.clear()
            } else {
                self.pending = format!("setwheel:{k}");
            }
            return;
        }
        self.text_mouse.last_click = None;
        self.text_mouse.drag = None;
        let name = k.trim_start_matches("key.keyboard.");
        if self.text_mouse.menu.take().is_some() && name == "escape" {
            return;
        }
        if name == "escape" {
            if self.capture {
                self.capture = false
            } else {
                self.pending = "back".into()
            }
            return;
        }
        if self.page == 13 && name != "f9" {
            let t = &mut self.layout.tiles[self.layout.sel];
            match name {
                "left" => t.x = (t.x - 2).max(0),
                "right" => t.x = (t.x + 2).min(1000),
                "up" => t.y = (t.y - 4).max(0),
                "down" => t.y = (t.y + 4).min(1000),
                "minus" => self.layout.change("hudedit", 5),
                "equal" => self.layout.change("hudedit", 6),
                "space" => self.layout.change("hudedit", 4),
                _ => return,
            }
            self.pending = "savelayout".into();
            return;
        }
        if name == "f9" {
            self.pending = "stop".into();
            return;
        }
        if self.capture {
            if !["control", "shift", "alt", "win"]
                .iter()
                .any(|a| name.ends_with(a))
            {
                self.bind(k.into(), m & 15)
            }
            return;
        }
        if matches!(self.page, 6 | 8) && m & 15 == 2 && matches!(name, "c" | "v" | "x") {
            self.editor_shortcut(h, name);
            return;
        }
        if self.page == 6
            && matches!(self.focus, 2 | 3)
            && matches!(
                name,
                "a" | "home" | "end" | "left" | "right" | "delete" | "backspace"
            )
        {
            self.network_key(name, m);
            return;
        }
        if self.page == 6 && m & 15 == 2 && name == "a" && self.focus == 1 && !self.blocks {
            self.code_anchor = Some(0);
            self.cursor = self.entries[self.index].code.len();
            return;
        }
        if self.page == 8 {
            if self.focus == 3 {
                self.network_key(name, m);
            }
            return;
        }
        if self.page == 4 {
            self.test = format!("{k}  + {m}");
            return;
        }
        if m & 2 != 0 {
            match name {
                "z" if self.page == 6 => self.rewind(false),
                "y" if self.page == 6 => self.rewind(true),
                "s" => self.pending = "save".into(),
                _ => (),
            }
            return;
        }
        if self.focus == 1 {
            if matches!(name, "left" | "right" | "up" | "down" | "home" | "end") {
                if m & 1 != 0 {
                    self.code_anchor.get_or_insert(self.cursor);
                } else {
                    self.code_anchor = None;
                }
            }
            if matches!(name, "backspace" | "delete") {
                if !span(
                    &self.entries[self.index].code,
                    self.cursor,
                    self.code_anchor,
                )
                .is_empty()
                {
                    self.replace_code("");
                    return;
                }
                self.code_anchor = None;
                self.checkpoint();
            }
            let s = &mut self.entries[self.index].code;
            let c = self.cursor.min(s.len());
            let before = s[..c].char_indices().last().map_or(0, |(i, _)| i);
            let after = s[c..].chars().next().map_or(c, |t| c + t.len_utf8());
            match name {
                "left" => self.cursor = before,
                "right" => self.cursor = after,
                "home" => self.cursor = s[..c].rfind('\n').map_or(0, |i| i + 1),
                "end" => self.cursor = c + s[c..].find('\n').unwrap_or(s.len() - c),
                "up" | "down" => {
                    let row = s[..c].matches('\n').count();
                    let col = s[..c].rsplit('\n').next().unwrap().chars().count();
                    let line = if name == "up" {
                        row.saturating_sub(1)
                    } else {
                        (row + 1).min(s.matches('\n').count())
                    };
                    self.cursor = position(s, line, col)
                }
                "backspace" => {
                    s.replace_range(before..c, "");
                    self.cursor = before;
                    self.note.clear();
                    self.dirty = true
                }
                "delete" => {
                    s.replace_range(c..after, "");
                    self.note.clear();
                    self.dirty = true
                }
                "enter" => self.insert("\n"),
                "tab" => {
                    let word = s[..c]
                        .split(|c: char| !c.is_ascii_alphabetic())
                        .next_back()
                        .unwrap()
                        .to_ascii_uppercase();
                    if !word.is_empty()
                        && let Some(&cmd) = vm::COMMANDS.iter().find(|a| a.starts_with(&word))
                    {
                        let suffix = if matches!(cmd, "ENDIF" | "ELSE" | "STOP" | "LOOP")
                            || s[c..].starts_with('(')
                        {
                            ""
                        } else {
                            "("
                        };
                        let text = format!("{}{}", &cmd[word.len()..], suffix);
                        self.insert(&text)
                    }
                }
                _ => (),
            }
        } else if name == "backspace" {
            if self.focus == 2 {
                self.entries[self.index].name.pop();
                self.note.clear();
                self.dirty = true;
            }
            if self.focus == 3 {
                self.argument.pop();
                self.list = 0;
            }
        }
    }
}
fn position(s: &str, row: usize, col: usize) -> usize {
    let mut start = 0;
    for (i, line) in s.split('\n').enumerate() {
        if i == row {
            return start + line.chars().take(col).map(char::len_utf8).sum::<usize>();
        }
        start += line.len() + 1
    }
    s.len()
}
impl Ui {
    pub fn draw(&mut self, _h: &dyn ClientHost, e: &mut ScreenRenderPreEvent<'_>, map: [usize; 8]) {
        if self.page == 1 && e.screen.id == "mod" {
            let code = self.hit(e.screen.mouse);
            self.keyview.frame(
                _h.millis() as u64,
                code.strip_prefix("key:").unwrap_or(""),
                |k| _h.is_key_down(k),
            );
        }
        if self.page == 12 {
            let k = _h
                .mod_key(ID, "wheel")
                .map(|(k, _)| k)
                .unwrap_or_else(|| KEYS[0].1.into());
            self.wheel_key = if let Some(b) = k.strip_prefix("key.mouse.") {
                format!("Maustaste {b}")
            } else {
                night::short(&k)
            };
        }
        if e.screen.id == "title" {
            self.pan = (_h.millis() as f32 * 0.00015).sin() * 23. + 24.
        } else if self.page == 0 {
            self.enabled = ["vision", "hud", "motion", "nature", "foliage"].map(|k| flag(_h, k));
        }
        if self.page == 10 && self.studio.moving {
            self.studio.time = (_h.millis() as u64 % 3600000) as f32 * 0.0032;
        }
        if self.page == 14 {
            self.update_prefs(_h);
            self.wind_values = std::array::from_fn(|i| {
                num(_h, WIND_KEYS[i], WIND_DEFAULTS[i] as f64).min(WIND_MAX[i])
            });
            self.options = FLAGS.map(|(k, _)| flag(_h, k));
            self.numbers = RANGES.map(|(k, _, _, _, d)| num(_h, k, d as f64));
        }
        if e.screen.id == "paused" {
            self.local_world = _h
                .client_session()
                .client_server()
                .is_some_and(|s| s.integrated_local);
        }
        let view = match e.screen.id {
            "paused" => 101,
            "title" => 100,
            _ => self.page,
        };
        if self.last_view != Some(view) {
            self.opened_at = _h.millis() as u64;
            self.last_view = Some(view);
        }
        self.fade =
            (1. - (_h.millis() as u64).saturating_sub(self.opened_at) as f32 / 135.).clamp(0., 1.);
        if self.page == 10
            && let Some((s, b)) = _h.local_player_arm_skin()
        {
            self.studio.skin = Some((s.to_owned(), b));
        }
        self.text_mouse.now = _h.millis() as u64;
        self.paint(e.draw, e.screen.mouse, e.screen.id, map)
    }
    fn paint(&mut self, draw: &mut dyn DrawContext, mouse: [f32; 2], id: &str, map: [usize; 8]) {
        if id == "mod" {
            self.update_text_drag(mouse);
        } else {
            self.text_mouse.drag = None;
            self.text_mouse.last_click = None;
        }
        self.text_mouse.rows.clear();
        self.text_mouse.widths.clear();
        let [w, b] = draw.size();
        let scale = (w / 480.).min(b / 270.);
        let (x, y) = if id == "title" {
            (w / 480., b / 270.)
        } else {
            if id != "paused" {
                draw.fill([0., 0., w, b], 0xff08061a);
            }
            (scale, scale)
        };
        let mut p = Paint {
            d: draw,
            x,
            y,
            origin: [(w - 480. * x) * 0.5, (b - 270. * y) * 0.5],
            hits: vec![],
            mouse,
        };
        if id == "title" {
            self.title(&mut p);
        } else if id == "paused" {
            self.pause(&mut p);
        } else {
            if self.page != 14 {
                self.header(&mut p);
            }
            match self.page {
                0 => self.dashboard(&mut p),
                1 => self.keyboard(&mut p),
                2 | 3 => {
                    let rows: Vec<_> = if self.page == 2 {
                        self.binds
                            .iter()
                            .map(|b| format!("{}    {}    +{}", b.id, b.key, b.modifiers))
                            .collect()
                    } else {
                        self.entries
                            .iter()
                            .enumerate()
                            .flat_map(|(i, e)| {
                                self.binds
                                    .iter()
                                    .filter(move |b| {
                                        !e.key.is_empty() && b.key == e.key && b.modifiers == e.mods
                                    })
                                    .map(move |b| format!("{}  /  {}", e.name, b.id))
                                    .chain(
                                        self.entries
                                            .iter()
                                            .skip(i + 1)
                                            .filter(move |b| {
                                                !e.key.is_empty()
                                                    && b.key == e.key
                                                    && b.mods == e.mods
                                            })
                                            .map(move |b| format!("{}  /  {}", e.name, b.name)),
                                    )
                            })
                            .collect()
                    };
                    for (i, s) in rows.iter().skip(self.list).take(11).enumerate() {
                        p.text(
                            18.,
                            68. + 13. * i as f32,
                            &s.chars().take(78).collect::<String>(),
                            WHITE,
                            0.88,
                        )
                    }
                    p.grid(0, 3, 218., "<", "prev", false);
                    p.grid(1, 3, 218., &format!("{} Einträge", rows.len()), "p1", false);
                    p.grid(2, 3, 218., ">", "next", false);
                }
                4 => {
                    p.text(
                        25.,
                        80.,
                        "Drücke eine Taste oder bewege das Mausrad",
                        0xffb7a5ff,
                        1.25,
                    );
                    p.text(25., 110., &self.test, WHITE, 1.15);
                    p.text(
                        25.,
                        145.,
                        "Modifikatoren   Shift 1   Strg 2   Alt 4   Win 8",
                        WHITE,
                        0.94,
                    )
                }
                5 => {
                    for i in 0..5 {
                        p.grid(
                            i,
                            2,
                            68.,
                            &format!("Profil {}  /  12 Makros", i + 1),
                            format!("profile:{i}"),
                            self.profile == i,
                        )
                    }
                    p.text(
                        16.,
                        158.,
                        "Profile werden je Horizon-Instanz gespeichert.",
                        WHITE,
                        1.,
                    );
                    p.text(
                        16.,
                        180.,
                        "Vor dem Wechsel Änderungen speichern.",
                        0xffb7a5ff,
                        1.,
                    )
                }
                6 => {
                    p.chip(
                        [261., 43., 96., 15.],
                        if self.blocks { "Zum Code" } else { "Bausteine" },
                        "mode",
                        VIOLET,
                        WHITE,
                    );
                    if !self.blocks {
                        p.chip(
                            [361., 43., 100., 15.],
                            if self.debug_panel {
                                "Meine Makros"
                            } else {
                                "Debugger"
                            },
                            "debugpanel",
                            0xff352954,
                            WHITE,
                        );
                    }
                    if self.blocks {
                        self.block_view(&mut p)
                    } else {
                        self.editor(&mut p);
                    }
                }
                7 | 8 | 11 => {
                    if self.page == 8 {
                        self.network_field(&mut p)
                    } else {
                        p.button(
                            [15., 54., 450., 17.],
                            if self.argument.is_empty() {
                                if self.page == 7 {
                                    "Argumente eingeben, z.B. stone"
                                } else {
                                    "Spielername oder Nachricht eingeben"
                                }
                            } else {
                                &self.argument
                            },
                            "arg",
                            self.focus == 3,
                        );
                    }
                    if self.page == 7 {
                        for (i, l) in WE.iter().enumerate() {
                            p.grid(i, 4, 77., &format!("//{l}"), format!("we:{l}"), false)
                        }
                        for (i, (l, a)) in [
                            ("Punkt A", "a"),
                            ("Punkt B", "b"),
                            ("Spiegel X", "mx"),
                            ("Spiegel Z", "mz"),
                            ("Auto", "auto"),
                            ("Aus", "off"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            p.grid(i, 6, 211., l, *a, *a == "auto" && self.auto)
                        }
                    } else if self.page == 8 {
                        let commands = match self.social {
                            1 => [
                                ("Kreis", "circle"),
                                ("Karriere", "career"),
                                ("Rangliste", "ranking32"),
                                ("Übersicht", "dashboard"),
                                ("Online", "presence Online"),
                                ("Beschäftigt", "presence Beschäftigt"),
                                ("AFK", "presence AFK"),
                                ("Unsichtbar", "presence Unsichtbar"),
                                ("Duell", "duel"),
                                ("Annehmen", "acceptduel"),
                                ("Duell ablehnen", "decline duel"),
                                ("Gruppe ablehnen", "decline invite"),
                            ],
                            2 => [
                                ("Status", "status32"),
                                ("Team merken", "remember32"),
                                ("Aufgabe fertig", "done"),
                                ("Journal", "journal"),
                                ("Projekt", "project"),
                                ("Fortschritt", "progress"),
                                ("Material", "mat"),
                                ("Notiz", "memo"),
                                ("Abstimmung Ja", "vote31 yes"),
                                ("Abstimmung Nein", "vote31 no"),
                                ("Antwort", "answer31"),
                                ("Melden", "report"),
                            ],
                            _ => [
                                ("Aktualisieren", "info"),
                                ("Freund +", "friend"),
                                ("Entfernen", "remove"),
                                ("Einladen", "invite"),
                                ("Beitreten", "join"),
                                ("Verlassen", "leave"),
                                ("Teamchat", "team"),
                                ("Nachricht", "dm"),
                                ("Post", "mail"),
                                ("Gruppe", "groupname"),
                                ("Bereit", "ready32"),
                                ("Spielen", "game"),
                            ],
                        };
                        self.social_panel(&mut p, &commands);
                    } else {
                        for i in 0..9 {
                            let c = self.board.chars().nth(i).unwrap_or('.');
                            p.button(
                                [
                                    150. + (i % 3) as f32 * 37.,
                                    79. + (i / 3) as f32 * 37.,
                                    35.,
                                    35.,
                                ],
                                &c.to_string(),
                                format!("playcell:{i}"),
                                c != '.',
                            )
                        }
                        for (i, (l, a)) in [
                            ("Lokal neu", "local"),
                            ("Einladen", "net:invite31"),
                            ("Annehmen", "net:accept31"),
                            ("Beenden", "net:stop31"),
                            ("Rangliste", "net:ranking32"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            p.button([15., 79. + 21. * i as f32, 116., 18.], l, *a, false)
                        }
                        p.text(
                            17.,
                            206.,
                            &self.match_text.chars().take(40).collect::<String>(),
                            0xffb7a5ff,
                            1.,
                        );
                        p.button(
                            [300., 79., 154., 18.],
                            "Paare finden  /  Neu",
                            "pairs",
                            false,
                        );
                        if self.cards[0] != 0 {
                            for j in 0..12 {
                                let up = self.show & (1 << j) != 0 || self.pair.contains(&j);
                                let txt = if up {
                                    self.cards[j].to_string()
                                } else {
                                    "?".into()
                                };
                                p.button(
                                    [
                                        300. + 39. * (j % 4) as f32,
                                        102. + 31. * (j / 4) as f32,
                                        36.,
                                        28.,
                                    ],
                                    &txt,
                                    format!("card:{j}"),
                                    up,
                                )
                            }
                            p.text(
                                300.,
                                206.,
                                &format!(
                                    "{}  /  {} Züge",
                                    if self.show == 4095 {
                                        "Gewonnen"
                                    } else {
                                        "Paare"
                                    },
                                    self.attempts
                                ),
                                WHITE,
                                0.9,
                            );
                        }
                    }
                }
                9 => {
                    if !self.thumb.is_empty() {
                        p.d.sprite(
                            "unitedlizard:gallery",
                            [0., 0., 160., 90.],
                            p.rect([110., 56., 260., 146.]),
                            None,
                        );
                    } else {
                        p.text(88., 115., "Kein Vorschaubild • F2 im Spiel", WHITE, 1.)
                    }
                    for (i, (l, a)) in [
                        ("<", "older"),
                        ("Ordner öffnen", "folder"),
                        ("Neues Foto", "foto"),
                        (">", "newer"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        p.grid(i, 4, 215., l, *a, false)
                    }
                }
                10 => self.studio.panel(&mut p),
                13 => self.layout.editor(&mut p),
                14 => self.preferences(&mut p),
                15 => {
                    p.text(18., 51., "Radius auswählen", WHITE, 1.);
                    for i in 1..=10 {
                        p.grid(
                            i - 1,
                            10,
                            69.,
                            &i.to_string(),
                            format!("radius:{i}"),
                            self.shape_radius == i as i32,
                        );
                    }
                    for (i, label) in SHAPES.iter().enumerate() {
                        let count = if i == 0 {
                            0
                        } else {
                            shapes(i, self.shape_radius.clamp(1, 10)).len()
                        };
                        p.grid(
                            i,
                            3,
                            104.,
                            &format!("{label}   {count} Blöcke"),
                            format!("shape:{i}"),
                            false,
                        );
                    }
                    p.text(
                        18.,
                        164.,
                        "Die Vorschau beginnt am anvisierten Block.",
                        WHITE,
                        0.86,
                    );
                    p.grid(0, 2, 193., "WorldEdit", "p7", false);
                    p.grid(1, 2, 193., "Marker", "mark", false);
                }
                12 => self.wheel_editor(&mut p, map),
                _ => (),
            }
            let note = if self.capture {
                "Taste drücken • Esc bricht ab".into()
            } else if self.vm.running() {
                format!("Makro   {}", self.vm.status())
            } else if !self.note.is_empty() {
                self.note.clone()
            } else if self.page == 10 {
                if self.studio.saved == self.studio.show {
                    if self.wardrobe.ready > 0 {
                        "Bridge aktiv • F5 im Spiel".into()
                    } else {
                        "Lokal • F5 im Spiel".into()
                    }
                } else {
                    "Vorschau • noch nicht gespeichert".into()
                }
            } else if self.page == 12 {
                "Links ein Feld wählen, rechts die Aktion zuweisen".into()
            } else if self.dirty {
                "Ungespeichert   /   Strg + S".into()
            } else {
                String::new()
            };
            p.chip([16., 250., 50., 14.], "Esc  Zurück", "back", 0, 0xffb3acce);
            p.label([70., 250., 284., 14.], &note, 0.77, 0xffb7a5ff);
            p.chip(
                [357., 250., 107., 14.],
                "F9   Alle Makros stoppen",
                "stop",
                0,
                0xffb3acce,
            );
        }
        if id != "paused" && self.fade > 0. {
            p.fill(
                [0., 0., 480., 270.],
                ((self.fade * 110.) as u32) << 24 | 0x09071b,
            );
        }
        if id == "mod" {
            self.draw_text_menu(&mut p);
        } else {
            self.text_mouse.menu = None;
        }
        self.hits = p.hits
    }
}
fn wire(s: &str) -> Vec<u8> {
    let n = s.len();
    let mut b = vec![CHANNEL.len() as u8];
    b.extend(CHANNEL.as_bytes());
    if n >= 128 {
        b.extend([n as u8 | 128, (n >> 7) as u8])
    } else {
        b.push(n as u8)
    }
    b.extend(s.as_bytes());
    b
}
fn decode(b: &[u8]) -> Option<&str> {
    let mut n = 0;
    for (i, &k) in b.iter().take(2).enumerate() {
        n |= ((k & 127) as usize) << (7 * i);
        if k < 128 && n == b.len() - i - 1 && n <= 8192 {
            return std::str::from_utf8(&b[i + 1..]).ok();
        }
    }
    None
}
fn local_move(board: &mut String, n: usize) -> String {
    if n > 8 || board.len() != 9 || !board.is_ascii() || board.as_bytes()[n] != b'.' {
        return "Feld belegt".into();
    }
    let x = if board.matches('.').count() % 2 == 1 {
        "X"
    } else {
        "O"
    };
    board.replace_range(n..n + 1, x);
    for l in ["012", "345", "678", "036", "147", "258", "048", "246"] {
        if l.bytes()
            .all(|i| board.as_bytes()[(i - 48) as usize] == x.as_bytes()[0])
        {
            return format!("{x} gewinnt");
        }
    }
    if !board.contains('.') {
        "Remis".into()
    } else if x == "X" {
        "O ist dran".into()
    } else {
        "X ist dran".into()
    }
}
impl Ui {
    pub fn receive(&mut self, c: &str, b: &[u8]) {
        if c != CHANNEL {
            return;
        }
        let Some(s) = decode(b) else { return };
        if self.wardrobe.accept(s) {
            return;
        }
        self.online = true;
        self.network.accept(s);
        if let Some((board, text)) = s.strip_prefix("game31 ").and_then(|v| v.split_once(' ')) {
            if board.len() == 9 && board.bytes().all(|x| b"XO.".contains(&x)) {
                self.board = board.into();
                self.match_text = text.into();
                self.offline = false
            }
        }
        if let Some(n) = s.strip_prefix("match31 ") {
            self.match_text = format!("{n} lädt ein")
        }
        if matches!(
            s.split_whitespace().next(),
            Some(
                "msg"
                    | "staff"
                    | "stats"
                    | "report"
                    | "event"
                    | "buddy"
                    | "plot"
                    | "afk"
                    | "info"
                    | "circle"
                    | "roster"
                    | "groupinfo"
                    | "rank"
                    | "task"
                    | "progress"
                    | "mat"
                    | "mark"
                    | "career"
                    | "duel"
                    | "dashboard"
                    | "journal"
                    | "inbox"
                    | "myinbox"
                    | "friendslog"
                    | "status32"
                    | "project"
                    | "vote31"
                    | "party"
                    | "users"
                    | "friends"
                    | "friend"
                    | "invite"
                    | "request"
                    | "match31"
                    | "game31"
                    | "mail"
                    | "rank32"
                    | "alert31"
                    | "dm"
                    | "groupname"
            )
        ) {
            let text = s
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .take(512)
                .collect::<Vec<_>>();
            for line in text.chunks(78).rev() {
                self.log.push_back(line.iter().collect());
            }
            self.history_offset = 0;
            while self.log.len() > 64 {
                self.log.pop_front();
            }
            self.note = s.chars().take(80).collect();
        }
    }
    fn send(&mut self, h: &mut dyn ClientHost, s: &str) {
        if s.len() > 250 || s.chars().any(char::is_control) || h.local_player().is_none() {
            self.note = "Server mit UnitedLizardBridge erforderlich".into();
            return;
        }
        let pkt = ServerboundPlayPacket::new(
            Identifier::parse("minecraft:custom_payload").unwrap(),
            wire(s),
        );
        self.note = if h.send_packet(pkt).is_err() {
            "Bridge nicht erreichbar"
        } else if self.online {
            "Anfrage versendet"
        } else {
            "Warte auf Paper-Bridge"
        }
        .into()
    }
    pub fn open(&mut self, h: &mut dyn ClientHost, n: usize) {
        if h.mod_screen() != Some(ID) && !h.mod_screen_open(ID) {
            self.note = "Bitte F8 im Spiel drücken".into();
            return;
        }
        if !self.loaded {
            self.load(h)
        }
        self.page(n);
        if n == 10 {
            self.studio.skin = None;
            let name = "unitedlizard:profile36";
            let tex = Identifier::parse(name).unwrap();
            let _ = h.free_dynamic_texture(&tex);
            if let Ok(bytes) = h.data_files().read(&path("profile36.bin"))
                && bytes.len() == 16385
                && bytes[0] <= 1
                && h.create_dynamic_texture(&tex, 64, 64, &bytes[1..]).is_ok()
            {
                self.studio.skin = Some((name.into(), bytes[0] == 1))
            }
        }
        self.binds = h.all_keybinds();
        if n == 8 {
            self.send(h, "info")
        }
        if n == 9 {
            self.shot = (self.gallery + 11) % 12;
            self.preview(h)
        }
    }
    fn preview(&mut self, h: &mut dyn ClientHost) {
        let tex = Identifier::parse("unitedlizard:gallery").unwrap();
        self.thumb = h
            .data_files()
            .read(&path(&format!("shot{}.bin", self.shot)))
            .unwrap_or_default();
        if self.thumb.len() != 57600 {
            self.thumb.clear();
            return;
        }
        let _ = h.free_dynamic_texture(&tex);
        if h.create_dynamic_texture(&tex, 160, 90, &self.thumb)
            .is_err()
        {
            self.thumb.clear();
            self.note = "Vorschau nicht verfügbar".into()
        }
    }
    pub fn shot(&mut self, h: &dyn ClientHost, img: &ScreenshotImage) {
        let (w, b) = (img.width as usize, img.height as usize);
        if w == 0
            || b == 0
            || w.checked_mul(b).and_then(|n| n.checked_mul(4)) != Some(img.rgba.len())
        {
            return;
        }
        let mut v = Vec::with_capacity(57600);
        for y in 0..90 {
            for x in 0..160 {
                let i = ((y * b / 90) * w + x * w / 160) * 4;
                v.extend(&img.rgba[i..i + 4])
            }
        }
        if h.data_files()
            .write(&path(&format!("shot{}.bin", self.gallery)), &v)
            .is_ok()
        {
            self.gallery = (self.gallery + 1) % 12;
            self.config(h);
        }
    }
    pub fn click(&mut self, _h: &dyn ClientHost, m: [f32; 2], button: i32, mods: u32) {
        if self.page == 10 && self.hit(m) == "spin" && button == 0 {
            self.studio.drag = Some(m[0]);
            return;
        }
        if self.page == 13 && !self.layout.preview && button == 0 {
            if let Some(&([x, y, _, _], i)) =
                self.layout.boxes.iter().rev().find(|(r, _)| inside(*r, m))
            {
                self.layout.sel = i;
                self.layout.offset = i / 6 * 6;
                self.layout.drag = Some([m[0] - x, m[1] - y]);
                self.layout.tiles[i].on = true;
                return;
            }
        }
        let a = self.hit(m);
        if self.page == 14 && button == 0 {
            if let Some(i) = a.strip_prefix("wind:").and_then(|n| n.parse::<usize>().ok())
                && i < WIND_KEYS.len()
                && let Some((r, _)) = self.hits.iter().find(|(_, id)| id == &a)
            {
                self.focus = 0;
                self.wind_drag = Some((i, *r));
                return;
            }
            if a == "resetwind" {
                self.wind_drag = None;
                for (key, value) in WIND_KEYS.into_iter().zip(WIND_DEFAULTS) {
                    _h.set_setting(ID, key, &value.to_string());
                }
                self.wind_values = WIND_DEFAULTS;
                return;
            }
        }
        if self.text_menu_click(_h, m, button, &a) {
            return;
        }
        if button != 0 || self.capture || self.rebind_wheel
            || !matches!((self.page, a.as_str()), (8, "arg") | (6, "code" | "name" | "arg"))
        {
            self.text_mouse.last_click = None;
        }
        if self.page == 0 && a != "arg" {
            self.focus = 0;
        }
        if self.confirm && a != "delete" {
            self.confirm = false;
        }
        let k = format!(
            "key.mouse.{}",
            match button {
                0 => "left".into(),
                1 => "right".into(),
                2 => "middle".into(),
                _ => format!("{}", button + 1),
            }
        );
        if self.page == 1 {
            self.keyview.pulse(&k, true);
            if button == 0
                && !self.capture
                && let Some(code) = a.strip_prefix("key:")
            {
                self.keyview.pulse(code, false);
            }
        }
        if self.rebind_wheel {
            self.rebind_wheel = false;
            self.pending = format!("setwheel:{k}");
            return;
        }
        if self.capture {
            self.bind(k, mods & 15);
            return;
        }
        if self.page == 4 {
            self.test = format!("{k} + {mods}")
        }
        if button != 0 {
            return;
        }
        if self.page == 8 {
            // Text events may arrive before the next tick dispatches a queued action.
            if a == "arg" {
                self.start_text_drag(3, m, mods & 1 != 0);
                return;
            }
            if let Some(i) = a
                .strip_prefix("buddyselect:")
                .and_then(|n| n.parse::<usize>().ok())
            {
                if let Some(name) = self.network.friends.get(i) {
                    self.net_input.retry = None;
                    self.argument = format!("{name} ");
                    self.network_focus();
                    self.note.clear();
                }
                return;
            }
            self.focus = 0;
            self.net_input.retry = None;
        }
        if self.page == 6 {
            if matches!(a.as_str(), "code" | "name" | "arg") {
                let field = match a.as_str() {
                    "code" => 1,
                    "name" => 2,
                    _ => 3,
                };
                self.start_text_drag(field, m, mods & 1 != 0);
                return;
            }
            self.code_anchor = None;
            self.net_input.anchor = None;
        }
        if self.page == 6 && self.blocks {
            for (prefix, part) in [("part:", true), ("bline:", false)] {
                if let Some(n) = a.strip_prefix(prefix).and_then(|v| v.parse().ok()) {
                    self.block_drag = Some((part, n));
                    return;
                }
            }
        }
        if let Some(code) = a.strip_prefix("key:") {
            if let Some(i) = self
                .entries
                .iter()
                .position(|e| e.key == code && e.mods == self.mods)
            {
                self.index = i;
                self.cursor = 0;
                self.drag = Some(i);
                self.note = self.entries[i].name.clone()
            } else {
                self.bind(code.into(), self.mods)
            }
            return;
        }
        if self.page == 12 {
            self.wheel_drag = a.strip_prefix("assign:").and_then(|v| v.parse().ok());
            if self.wheel_drag.is_some() {
                return;
            }
        }
        self.pending = a;
    }
    pub fn release(&mut self, m: [f32; 2]) {
        if self.text_mouse.drag.is_some() {
            self.update_text_drag(m);
            self.text_mouse.drag = None;
            return;
        }
        self.studio.drag = None;
        if let Some((part, n)) = self.block_drag.take() {
            let a = self.hit(m);
            if let Some(j) = a.strip_prefix("bline:").and_then(|v| v.parse().ok()) {
                if part {
                    self.change_line(None, j, Some(n))
                } else if n != j {
                    self.change_line(Some(n), j, None)
                } else {
                    self.pending = a
                }
            } else if part && a == format!("part:{n}") {
                self.pending = a
            }
            return;
        }
        if self.layout.drag.is_some() {
            self.layout.drag_to(m);
            self.layout.drag = None;
            self.pending = "savelayout".into();
            return;
        }
        if let Some(i) = self.wheel_drag.take() {
            let dest = self.hit(m);
            if let Some(n) = dest.strip_prefix("wheel:").and_then(|v| v.parse().ok()) {
                self.wheel = n;
            } else if dest != format!("assign:{i}") {
                return;
            }
            self.pending = format!("assign:{i}");
            return;
        }
        if let Some(i) = self.drag.take() {
            if let Some(code) = self.hit(m).strip_prefix("key:") {
                if self.entries[i].key != code {
                    self.index = i;
                    self.bind(code.into(), self.mods)
                }
            }
        }
    }
    pub fn stop(&mut self, h: &mut dyn ClientHost) {
        self.vm.stop(h);
        self.next = None;
        self.note = "Gestoppt".into()
    }
    pub fn run(&mut self, h: &mut dyn ClientHost, i: usize, debug: bool, auto: bool) {
        if h.local_player().is_none() {
            self.note = "Zuerst eine Welt betreten".into();
            return;
        }
        if !debug
            || !self.vm.running()
            || !self.vm.debug
            || !self
                .debug_source
                .as_ref()
                .is_some_and(|(slot, src)| *slot == i && src == &self.entries[i].code)
        {
            match Vm::compile(if auto {
                &self.saved[i].code
            } else {
                &self.entries[i].code
            }) {
                Ok(v) => {
                    self.stop(h);
                    self.vm = v;
                    self.debug_source = debug.then(|| (i, self.entries[i].code.clone()));
                    self.vm.debug = debug
                }
                Err(s) => {
                    self.note = s;
                    return;
                }
            }
        }
        if debug {
            self.vm.paused = false;
            self.advance(h)
        } else if h.mod_screen() == Some(ID) {
            h.mod_screen_close(ID)
        }
    }
    pub fn advance(&mut self, h: &mut dyn ClientHost) {
        if self.vm.running() {
            match self.vm.tick(h) {
                Ok(true) => (),
                r => {
                    self.vm.stop(h);
                    self.note = r.err().unwrap_or_else(|| "Beendet".into());
                    say(h, self.note.clone())
                }
            }
        }
    }
    pub fn action(&mut self, h: &mut dyn ClientHost, s: &mut State) -> Option<usize> {
        let a = std::mem::take(&mut self.pending);
        if a.is_empty() {
            return None;
        }
        let arg = self.argument.trim().to_owned();
        let (cmd, val) = a.split_once(':').unwrap_or((&a, ""));
        let n = val.parse::<usize>().unwrap_or(0);
        if cmd != "delete" {
            self.confirm = false
        }
        // Inputs are processed on the next frame. Never act on a replacement screen.
        if matches!(
            cmd,
            "pauseleave"
                | "resume"
                | "stockpause"
                | "frompause"
                | "pausehome"
                | "pauseoptions"
                | "pausemore"
        ) && (self.stock_pause
            || !h
                .current_screen()
                .is_some_and(|screen| screen.id == "paused"))
        {
            return None;
        }
        if matches!(cmd, "multi" | "closehome" | "otherlist" | "rejoin") {
            self.hits.clear();
            self.home_list = cmd == "multi";
            if cmd == "otherlist" {
                h.request_title(TitleRequest::ServerList);
            }
            if cmd == "rejoin" && h.current_screen().is_some_and(|s| s.id == "disconnected") {
                self.retry = matches!(
                    h.request_title(TitleRequest::MainPage),
                    NativeTitleResult::Queued
                );
            }
            return None;
        }
        if self.page == 10 {
            if cmd == "store14" {
                let i = self.studio.slot;
                let a = self.studio.show;
                self.note = if !self.studio.arm_slot() {
                    "Zum Überschreiben erneut klicken"
                } else if h
                    .data_files()
                    .write(
                        &path(&Studio::slot_file(i)),
                        a.encode().to_string().as_bytes(),
                    )
                    .is_ok()
                {
                    self.studio.slots[i] = Some(a);
                    "Outfit gespeichert"
                } else {
                    "Speichern fehlgeschlagen"
                }
                .into();
                return None;
            }
            if self.studio.change(cmd, n) {
                if cmd == "load14" {
                    self.note = if self.studio.slots[self.studio.slot].is_some() {
                        "Outfit geladen • mit Übernehmen anlegen"
                    } else {
                        "Dieser Platz ist noch leer"
                    }
                    .into();
                    return None;
                }
                self.note.clear();
                return None;
            }
            if cmd == "save13" {
                let look = self.studio.show;
                self.note = if h
                    .data_files()
                    .write(&path("cosmetics.txt"), look.encode().to_string().as_bytes())
                    .is_ok()
                {
                    self.studio.saved = look;
                    "Lokal gespeichert"
                } else {
                    "Speichern fehlgeschlagen"
                }
                .into();
                return None;
            }
        }
        if self.page == 6 && self.macro_action(h, cmd, n) {
            return None;
        }
        if self.page == 14 && self.prefs_action(h, cmd, n) {
            return None;
        }
        if self.pause_navigation(cmd) {
            return None;
        }
        if cmd == "pauseleave" {
            self.hits.clear();
            if h.disconnect(None).is_err() {
                self.stock_pause = true;
            }
            return None;
        }
        if cmd == "resume" {
            self.reset_pause();
            h.close_screen();
            return None;
        }
        if cmd == "stockpause" {
            self.stock_pause = true;
            self.hits.clear();
            return None;
        }
        if cmd == "frompause" {
            let tab = self.pause_tab;
            if h.close_screen() {
                self.open(h, n);
                if h.mod_screen() == Some(ID) {
                    self.pause_return = Some((n, tab));
                } else {
                    h.open_pause_screen();
                }
            }
            return None;
        }
        if cmd == "natureprefs" {
            self.open(h, 14);
            self.group = 12;
            return None;
        }
        if cmd == "back" && self.vm.debug {
            self.stop(h);
        }
        if let Some(i) = cmd.strip_prefix('p').and_then(|x| x.parse::<usize>().ok()) {
            if self.page == 14 && h.mod_screen() == Some(ID) {
                self.settings_child = Some(i);
            }
            self.open(h, i);
            return None;
        }
        let i = self.index;
        match cmd {
            "play" | "world" | "options" | "quit" | "language" | "skin" | "settings"
            | "graphics" | "shader_packs" | "packs" => {
                if h.mod_screen() == Some(ID) {
                    h.mod_screen_close(ID)
                }
                if h.playing() {
                    if !h.open_mod_settings(ID) {
                        h.open_pause_screen();
                    }
                } else if matches!(
                    cmd,
                    "language" | "skin" | "graphics" | "shader_packs" | "packs"
                ) {
                    if !matches!(
                        h.request_title_options_page(cmd.into()),
                        NativeTitleResult::Queued
                    ) {
                        h.request_title(TitleRequest::Options);
                    }
                } else {
                    self.home_list = false;
                    let result = h.request_title(title_command(cmd));
                    if cmd == "play" && matches!(result, NativeTitleResult::Queued) {
                        self.connecting = h.millis() as u64 + 3500;
                    }
                    self.join_failed =
                        cmd == "play" && !matches!(result, NativeTitleResult::Queued);
                }
            }
            "cat" => {
                self.category = n;
                self.list = 0;
                self.focus = 0;
                self.argument.clear()
            }
            "first" => self.list = 0,
            "more" => self.list = 7,
            "tools" => self.more_tools ^= true,
            "new" => {
                if let Some(j) = self
                    .entries
                    .iter()
                    .position(|e| e.code.is_empty() && e.key.is_empty())
                {
                    self.index = j;
                    self.folder = 0;
                    self.blocks = false;
                    self.debug_panel = false;
                    self.argument.clear();
                    self.cursor = 0;
                    self.focus = 1;
                    self.note = "Name und Skript eingeben".into()
                } else {
                    self.note = "Alle zwölf Plätze sind belegt".into()
                }
            }

            "back" => {
                if let Some(root) = self.settings_child {
                    if self.page != root {
                        self.open(h, root);
                    } else {
                        self.settings_child = None;
                        self.open(h, 14);
                    }
                } else if let Some((root, tab)) = self.pause_return {
                    if self.page != root {
                        self.open(h, root);
                    } else {
                        self.pause_return = None;
                        h.mod_screen_close(ID);
                        if h.open_pause_screen() {
                            self.pause_tab = tab;
                            self.last_view = None;
                            self.hits.clear();
                        }
                    }
                } else if self.page != 0 {
                    self.page(0)
                } else {
                    h.mod_screen_close(ID)
                }
            }
            "stop" => {
                s.job.clear();
                s.wait = 0;
                self.stop(h)
            }
            "debugpanel" => {
                self.debug_panel ^= true;
            }
            "entry" => {
                self.block_offset = 0;
                self.simulation = None;
                self.sim_line = None;
                self.trace.clear();
                self.index = n;
                self.note.clear();
                self.cursor = 0;
                self.focus = if self.blocks { 0 } else { 1 }
            }
            "profile" => {
                if self.saved != self.entries {
                    self.note = "Bitte zuerst speichern".into()
                } else {
                    self.stop(h);
                    self.profile = n;
                    self.config(h);
                    self.load_profile(h);
                    self.page(1)
                }
            }
            "keysize" if n < SIZES.len() => {
                self.keyview.size = n;
                self.keyview.reset();
                self.hits.clear();
                self.config(h);
            }
            "keymouse" => {
                self.keyview.mouse = !self.keyview.mouse;
                self.keyview.hover.clear();
                self.hits.clear();
            }
            "layout" => {
                self.keyview.reset();
                self.hits.clear();
                self.us = !self.us;
                self.config(h);
            }
            "mod" => self.mods ^= n as u32,
            "capture" => {
                self.capture = true;
                self.focus = 0
            }
            "unbind" => self.bind(String::new(), 0),
            "name" => self.focus = 2,
            "arg" => self.focus = 3,
            "event" => {
                self.entries[i].event = (self.entries[i].event + 1) % 4;
                self.note.clear();
                self.dirty = true
            }
            "block" => {
                self.entries[i].block ^= true;
                self.note.clear();
                self.dirty = true
            }
            "cmd" => {
                self.focus = 1;
                if val == "XYZ" {
                    self.insert("%X% %Y% %Z%");
                    return None;
                }

                let t = match val {
                    "IF" => "IF(%HEALTH%<10)\nNOTIFY(Warnung)\nENDIF",
                    "DO" => "DO(3)\nWAIT(1s)\nLOOP",
                    "SET" => "SET(name,Wert)",
                    "WAIT" => "WAIT(1s)",
                    "SLOT" => "SLOT(1)",
                    "KEY" => "KEY(jump)",
                    "KEYDOWN" => "KEYDOWN(forward)",
                    "KEYUP" => "KEYUP(forward)",
                    "LOG" => "LOG(%X% %Y% %Z%)",
                    "NOTIFY" => "NOTIFY(Hallo)",
                    "ECHO" => "ECHO(Hallo)",
                    "CHAT" => "CHAT(Hallo)",
                    _ => val,
                };
                self.insert(&format!("{t}\n"))
            }
            "save" | "check" => match Vm::compile(&self.entries[i].code) {
                Ok(_) => {
                    if cmd == "save" {
                        self.save(h, i)
                    } else {
                        self.note = "Syntax korrekt".into()
                    }
                }
                Err(t) => self.note = t,
            },
            "run" | "step" => {
                s.job.clear();
                self.run(h, i, cmd == "step", false)
            }
            "discard" => {
                self.entries[i] = self.saved[i].clone();
                self.cursor = 0;
                self.dirty = self.saved != self.entries;
                self.note = "Änderungen verworfen".into()
            }
            "delete" => {
                if self.confirm {
                    self.entries[i] = Entry {
                        name: format!("Makro {}", i + 1),
                        ..Default::default()
                    };
                    self.cursor = 0;
                    self.save(h, i);
                    self.confirm = false
                } else {
                    self.note = "Zum Löschen erneut klicken".into();
                    self.confirm = true
                }
            }
            "copy" => {
                if let Some(j) = self
                    .entries
                    .iter()
                    .enumerate()
                    .position(|(k, e)| k != i && e.code.is_empty() && e.key.is_empty())
                {
                    self.entries[j] = self.entries[i].clone();
                    self.entries[j].name.push_str(" +");
                    self.index = j;
                    self.bind(String::new(), 0)
                } else {
                    self.note = "Kein freier Platz".into()
                }
            }
            "import" => {
                let t = read(h, "makro.txt");
                match Vm::compile(&t) {
                    Ok(_) => {
                        self.entries[i].code = t;
                        self.entries[i].event = 3;
                        self.cursor = 0;
                        self.note.clear();
                        self.dirty = true;
                        self.note = "Importiert • vor Ausführung prüfen".into()
                    }
                    Err(_) => {
                        h.open_folder(ClientFolder::Data);
                        self.note = "Gültiges Skript als makro.txt ablegen".into()
                    }
                }
            }
            "export" => {
                if h.data_files()
                    .write(&path("makro.txt"), self.entries[i].code.as_bytes())
                    .is_ok()
                {
                    h.open_folder(ClientFolder::Data);
                    self.note = "makro.txt exportiert".into()
                }
            }
            "prev" => self.list = self.list.saturating_sub(11),
            "next" => self.list = (self.list + 11).min(self.binds.len()),
            "toggle" => {
                let v = flag(h, val);
                h.set_setting(ID, val, if v { "false" } else { "true" });
                self.note = if v { "Deaktiviert" } else { "Aktiviert" }.into()
            }
            "wire" => {
                self.wire ^= true;
                self.note = format!("Drahtgitter {}", if self.wire { "an" } else { "aus" })
            }
            "vision" | "hud" | "foto" | "a" | "b" | "mx" | "mz" | "we" => {
                if h.local_player().is_none() {
                    self.note = "Welt erforderlich".into();
                    return None;
                }
                if cmd == "we" {
                    let args = match val {
                        "pos1" | "pos2" => {
                            let pt = if val == "pos1" { s.a } else { s.b };
                            let Some([x, y, z]) = pt else {
                                self.note = "Zuerst Punkt setzen".into();
                                return None;
                            };
                            format!("{x},{y},{z}")
                        }
                        _ => arg,
                    };
                    h.mod_screen_close(ID);
                    let _ = h.open_chat(format!("//{val} {args}").trim());
                } else {
                    h.mod_screen_close(ID);
                    if cmd == "a" {
                        s.a = aim(h)
                    } else if cmd == "b" {
                        s.b = aim(h)
                    } else {
                        return Some(match cmd {
                            "vision" => 2,
                            "hud" => 7,
                            "foto" => 8,
                            "mx" => 14,
                            _ => 15,
                        });
                    }
                }
            }
            "auto" => {
                self.auto ^= true;
                self.note = format!(
                    "Automatisch spiegeln {}",
                    if self.auto { "an" } else { "aus" }
                )
            }
            "off" => {
                self.auto = false;
                s.pivot = None;
                self.shadow = None
            }
            "social" => {
                self.net_input = NetworkInput::default();
                self.social = n;
                self.network_focus();
                self.history_offset = 0;
                self.note.clear();
            }
            "target" => {
                if let Some(target) = self.network.servers.get(n) {
                    self.send(h, &format!("switch11 {target}"));
                }
            }
            "fprev" => self.network.offset = self.network.offset.saturating_sub(5),
            "fnext" => {
                if self.network.offset + 5 < self.network.friends.len() {
                    self.network.offset += 5;
                }
            }

            "logolder" => {
                self.history_offset =
                    (self.history_offset + 8).min(self.log.len().saturating_sub(1) / 8 * 8)
            }
            "lognewer" => self.history_offset = self.history_offset.saturating_sub(8),
            "net" => {
                self.offline = false;
                let use_arg = matches!(
                    val,
                    "friend"
                        | "buddy"
                        | "assign"
                        | "event"
                        | "remove"
                        | "invite"
                        | "team"
                        | "dm"
                        | "groupname"
                        | "invite31"
                        | "accept31"
                        | "duel"
                        | "acceptduel"
                        | "journal"
                        | "project"
                        | "progress"
                        | "mat"
                        | "memo"
                        | "answer31"
                        | "report"
                );
                if self.page == 8 {
                    self.net_input.retry = None;
                    let incomplete = matches!(val, "dm" | "assign") && !arg.contains(' ');
                    if use_arg && (arg.is_empty() || incomplete) {
                        self.network_focus();
                        if matches!(
                            val,
                            "dm" | "team" | "friend" | "invite" | "buddy" | "assign"
                        ) {
                            self.net_input.retry = Some(val.to_owned());
                        }
                        self.note = match val {
                            "dm" => "Name und Nachricht eingeben • Enter sendet",
                            "assign" => "Name und Aufgabe eingeben • Enter vergibt die Aufgabe",
                            _ if self.net_input.retry.is_some() => {
                                "Eingabe ergänzen und mit Enter bestätigen"
                            }
                            _ => "Eingabe ergänzen und Aktion erneut anklicken",
                        }
                        .into();
                        return None;
                    }
                    if val == "dm" && arg.encode_utf16().count() > 120 {
                        self.network_focus();
                        self.note = "Name und Nachricht zusammen höchstens 120 Zeichen".into();
                        return None;
                    }
                    if val == "resolve" && arg != "OK" {
                        self.network_focus();
                    }
                }
                if use_arg && arg.is_empty() {
                    self.note = "Bitte zuerst das Eingabefeld ausfüllen".into();
                    return None;
                }
                if val == "resolve" && arg != "OK" {
                    self.note = "Zum Erledigen OK eingeben".into();
                    return None;
                }
                self.send(
                    h,
                    if use_arg {
                        format!("{val} {arg}")
                    } else {
                        val.into()
                    }
                    .trim(),
                )
            }
            "pairs" => {
                self.pair.clear();
                self.attempts = 0;
                self.show = 0;
                self.cards = [1, 2, 3, 4, 5, 6, 1, 2, 3, 4, 5, 6];
                let mut r = h.millis() as usize;
                for j in (1..12).rev() {
                    r = r.wrapping_mul(1664525).wrapping_add(1013904223);
                    self.cards.swap(j, (r >> 8) % (j + 1))
                }
            }
            "card" => {
                if self.pair.len() == 2 {
                    self.pair.clear()
                }
                if !self.pair.contains(&n) && self.show & (1 << n) == 0 {
                    self.pair.push(n);
                    if self.pair.len() == 2 {
                        self.attempts += 1;
                        let j = self.pair[0];
                        if self.cards[n] == self.cards[j] {
                            self.show |= (1 << j) | (1 << n);
                            self.pair.clear()
                        }
                    }
                }
            }
            "local" => {
                self.offline = true;
                self.board = ".........".into();
                self.match_text = "X beginnt".into()
            }
            "playcell" => {
                if self.offline {
                    if !self.match_text.contains("gewinnt") && self.match_text != "Remis" {
                        self.match_text = local_move(&mut self.board, n)
                    }
                } else {
                    self.send(h, &format!("play31 {n}"))
                }
            }
            "cap" => {
                self.caps = n;
                self.config(h);
            }
            "older" | "newer" => {
                self.shot = (self.shot + if cmd == "older" { 11 } else { 1 }) % 12;
                self.preview(h)
            }
            "folder" => {
                h.open_folder(ClientFolder::Screenshots);
            }
            "place" => {
                self.hud_at = [(n % 17) as u8, (n / 17) as u8];
                self.save_view(h);
            }
            "radius" => self.shape_radius = n as i32,
            "shape" => {
                let origin = aim(h);
                if n > 0 && origin.is_none() {
                    self.note = "Bitte einen Block anvisieren".into();
                } else {
                    s.form = n;
                    s.radius = self.shape_radius.clamp(1, 10);
                    s.origin = origin;
                    s.shape = if n == 0 { vec![] } else { shapes(n, s.radius) };
                    h.mod_screen_close(ID);
                }
            }
            "mark" => {
                h.mod_screen_close(ID);
                return Some(1);
            }
            "plus" | "minus" => {
                let (k, _, min, max, _) = RANGES[n];
                let step = if matches!(n, 0 | 5) { 5 } else { 1 };
                let v = if cmd == "minus" {
                    self.numbers[n].saturating_sub(step)
                } else {
                    self.numbers[n] + step
                }
                .clamp(min, max);
                h.set_setting(ID, k, &v.to_string());
            }
            "element" | "hudedit" | "paint" => {
                self.layout.change(cmd, n);
                if cmd == "paint" || cmd == "hudedit" && matches!(n, 4..=8 | 10) {
                    self.save_layout(h)
                }
            }
            "savelayout" => self.save_layout(h),
            "wheelkey" => {
                self.rebind_wheel = true;
                self.note = "Taste oder Maustaste drücken   •   Esc bricht ab".into();
            }
            "setwheel" => {
                let conflict = h.all_keybinds().into_iter().find(|b| {
                    b.key == val && b.modifiers == 0 && !(b.owner == ID && b.id == "wheel")
                });
                if matches!(
                    val,
                    "key.keyboard.f8"
                        | "key.keyboard.f9"
                        | "key.mouse.left"
                        | "key.mouse.right"
                        | "key.keyboard.unknown"
                ) {
                    self.note = "Reservierte Taste. Bitte andere wählen.".into();
                } else if let Some(b) = conflict {
                    self.note = format!("Bereits belegt: {}", b.label);
                } else if self
                    .saved
                    .iter()
                    .any(|e| e.key == val && e.mods == 0 && !e.code.is_empty())
                {
                    self.note = "Bereits mit einem Makro belegt".into();
                } else if h.set_keybind(ID, "wheel", val, 0) {
                    self.binds = h.all_keybinds();
                    self.note = "Öffnungstaste gespeichert".into()
                } else {
                    self.note = "Taste konnte nicht gespeichert werden".into()
                }
            }
            "wheel" => {
                self.wheel = n;
                self.focus = 0;
                self.note.clear();
            }
            "sheet" => {
                self.sheet = n;
                self.focus = 0;
                self.note.clear();
            }
            "cmdfield" => {
                self.focus = 3;
                self.argument = self.decks.cmd(self.wheel).to_string();
            }
            "deck" | "assign" | "symbol" | "accent" | "resetdeck" | "bindcmd" => {
                let old = self.decks.clone();
                let deck = &mut self.decks.decks[self.decks.active];
                match cmd {
                    "deck" => self.decks.active = n,
                    "assign" => deck.map[self.wheel] = n,
                    "symbol" => deck.icons[self.wheel] = n,
                    "accent" => deck.color = n,
                    "resetdeck" => *deck = radial::Deck::preset(self.decks.active),
                    _ => {
                        if !arg.starts_with('/') || arg.len() < 2 {
                            self.note = "Befehl mit / beginnen".into();
                            return None;
                        }
                        deck.commands[self.wheel] = arg;
                        deck.map[self.wheel] = 23;
                    }
                }
                self.focus = 0;
                if self.decks.save(h) {
                    self.note = "Rad gespeichert".into()
                } else {
                    self.decks = old;
                    self.note = "Speichern fehlgeschlagen".into()
                }
            }
            _ => (),
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bridge() {
        for v in ["info".to_string(), "ü".repeat(90)] {
            assert_eq!(decode(&wire(&v)[1 + CHANNEL.len()..]), Some(v.as_str()))
        }
        assert_eq!(decode(&[2, 1]), None)
    }
    #[test]
    fn game() {
        let mut b = ".........".to_string();
        for i in [0, 3, 1, 4] {
            local_move(&mut b, i);
        }
        assert_eq!(local_move(&mut b, 2), "X gewinnt")
    }
    #[test]
    fn cursor() {
        assert_eq!(position("äö\nü", 1, 1), 7);
        assert_eq!(key("Z", true), "key.keyboard.y")
    }
}
#[cfg(test)]
mod harness {
    use mod_api::prelude::ClientInputClientHost;
    use super::*;
    struct Client;
    impl Host for Client {}
    mod_api::impl_host_areas!(Client);
    impl ClientHost for Client {}
    mod_api::impl_client_host_areas!(Client, except(client_input));
    impl mod_api::prelude::ClientInputClientHost for Client {
        fn editor_copy_text(&self, _: &str) -> bool {
            false
        }
        fn editor_paste_text(&self) -> Option<String> {
            None
        }
    }
    struct Canvas([f32; 2]);
    impl DrawContext for Canvas {
        fn quad(&mut self, q: [[f32; 2]; 4], _: u32) {
            for [x, y] in q {
                assert!(x >= 0. && x <= self.0[0] && y >= 0. && y <= self.0[1]);
            }
        }
        fn size(&self) -> [f32; 2] {
            self.0
        }
        fn text_width(&self, l: &str) -> f32 {
            l.chars().count() as f32 * 6.
        }
        fn text_scaled(&mut self, _: &str, _: [f32; 2], _: u32, _: bool, _: f32) {}
        fn triangles(&mut self, ts: &[[GuiVertex; 3]]) {
            for t in ts.iter().flatten() {
                let [x, y] = t.pos;
                assert!(x >= 0. && y >= 0. && x <= self.0[0] && y <= self.0[1]);
            }
        }
        fn fill(&mut self, _: Rect, _: u32) {}
        fn fill_gradient(&mut self, _: Rect, _: u32, _: u32) {}
        fn sprite(&mut self, _: &str, _: Rect, _: Rect, _: Option<u32>) -> bool {
            true
        }
    }
    #[test]
    fn keyboard_formats_and_mouse_targets() {
        for us in [false, true] {
            for size in [
                [320., 240.],
                [480., 270.],
                [1280., 720.],
                [1920., 1080.],
                [2560., 1080.],
            ] {
                for (format, n) in [105, 88, 83, 69, 62, 7].into_iter().enumerate() {
                    let mut u = Ui {
                        us,
                        entries: vec![Entry::default(); 12],
                        ..Default::default()
                    };
                    u.page(1);
                    u.keyview.mouse = format == 5;
                    u.keyview.size = format.min(4);
                    u.paint(&mut Canvas(size), [0., 0.], "mod", DEFAULT_MAP);
                    let keys: Vec<_> = u
                        .hits
                        .iter()
                        .filter(|(_, a)| {
                            a.starts_with(if format == 5 {
                                "key:key.mouse."
                            } else {
                                "key:key.keyboard."
                            })
                        })
                        .collect();
                    let unique: std::collections::BTreeSet<_> =
                        keys.iter().map(|(_, a)| a).collect();
                    assert_eq!(
                        unique.len(),
                        n - usize::from(us && format != 5),
                        "format {format}"
                    );
                    for (i, ([x, y, w, h], a)) in keys.iter().enumerate() {
                        assert_eq!(&u.hit([x + w / 2., y + h / 2.]), a);
                        assert!(*x >= 0. && *y >= 0. && x + w <= size[0] && y + h <= size[1]);
                        for ([l, t, b, d], other) in &keys[..i] {
                            assert!(
                                x + w <= l + 0.001
                                    || l + b <= x + 0.001
                                    || y + h <= t + 0.001
                                    || t + d <= y + 0.001,
                                "{format} {a} {other}"
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn live_press_and_wheel_capture() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            ..Default::default()
        };
        u.page(1);
        let k = "key.keyboard.a";
        u.press(&Client, k, 0);
        u.keyview.frame(500, k, |code| code == k);
        assert!(u.keyview.travel(k) > 1.);
        u.keyview.frame(600, k, |_| false);
        assert_eq!(u.keyview.since, 500);
        assert!(u.keyview.travel(k) > 0. && u.keyview.travel(k) < 1.);
        u.keyview.frame(690, "", |_| false);
        assert_eq!(u.keyview.travel(k), 0.);
        u.capture = true;
        assert!(u.screen_scroll(1., 2));
        assert_eq!(u.entries[0].key, WHEEL_UP);
        assert_eq!(u.entries[0].mods, 2);
        assert!(u.next.is_none());
        u.entries[0].code = "LOG(Test)".into();
        u.entries[0].block = true;
        u.saved = u.entries.clone();
        for (steps, m) in [(0, 2), (-1, 2), (1, 0)] {
            assert!(matches!(u.play_scroll(steps, m), Flow::Continue));
            assert!(u.next.is_none());
        }
        assert!(matches!(u.play_scroll(1, 2), Flow::Cancel));
        assert_eq!(u.next.take(), Some(0));
        u.saved[0].block = false;
        assert!(matches!(u.play_scroll(1, 2), Flow::Continue));
        assert_eq!(u.next.take(), Some(0));
    }
    #[test]
    fn keyboard_blocks_and_drag_targets() {
        for us in [false, true] {
            for size in [
                [320., 240.],
                [480., 270.],
                [1280., 720.],
                [1920., 1080.],
                [2560., 1080.],
            ] {
                let mut u = Ui {
                    us,
                    entries: vec![Entry::default(); 12],
                    ..Default::default()
                };
                u.page(1);
                u.paint(&mut Canvas(size), [0., 0.], "mod", DEFAULT_MAP);
                let keys: Vec<_> = u
                    .hits
                    .iter()
                    .filter(|(_, a)| a.starts_with("key:key.keyboard."))
                    .collect();
                let unique: std::collections::BTreeSet<_> = keys.iter().map(|(_, a)| a).collect();
                assert_eq!(unique.len(), if us { 104 } else { 105 });
                for (i, ([x, y, w, h], a)) in keys.iter().enumerate() {
                    assert_eq!(&u.hit([x + w / 2., y + h / 2.]), a);
                    for ([l, t, b, d], other) in &keys[..i] {
                        assert!(
                            x + w <= l + 0.001
                                || l + b <= x + 0.001
                                || y + h <= t + 0.001
                                || t + d <= y + 0.001,
                            "{a} {other}"
                        );
                    }
                }
                let s = (size[0] / 480.).min(size[1] / 270.);
                let at = |x: f32, y: f32| {
                    [
                        (size[0] - 480. * s) / 2. + x * s,
                        (size[1] - 270. * s) / 2. + y * s,
                    ]
                };
                for (x, y, k) in [
                    (348., 162., "up"),
                    (329., 177., "left"),
                    (348., 177., "down"),
                    (367., 177., "right"),
                    (391., 177., "keypad.0"),
                    (410., 177., "keypad.0"),
                    (428., 177., "keypad.period"),
                    (446., 132., "keypad.add"),
                    (446., 147., "keypad.add"),
                    (446., 162., "keypad.enter"),
                    (446., 177., "keypad.enter"),
                    (329., 117., "insert"),
                    (367., 132., "page.down"),
                ] {
                    assert_eq!(u.hit(at(x, y)), format!("key:key.keyboard.{k}"));
                }
                assert_eq!(u.hit(at(329., 162.)), "");
                assert_eq!(u.hit(at(367., 162.)), "");
                u.click(&Client, at(348., 162.), 0, 0);
                assert_eq!(u.entries[0].key, "key.keyboard.up");
                u.click(&Client, at(348., 162.), 0, 0);
                u.release(at(446., 177.));
                assert_eq!(u.entries[0].key, "key.keyboard.keypad.enter");
            }
        }
        assert_eq!(saved_key("key.keyboard.keypad.decimal"), key("N.", true));
        assert_eq!(saved_key("key.keyboard.<"), key("<", true));
    }
    #[test]
    fn network_click_accepts_typing_before_next_frame() {
        for size in [[320., 240.], [480., 270.], [1280., 720.]] {
            let mut u = Ui::default();
            u.page(8);
            for tab in 0..6 {
                u.social = tab;
                u.focus = 0;
                u.network.staff = true;
                u.paint(&mut Canvas(size), [0., 0.], "mod", DEFAULT_MAP);
                let ([x, y, w, h], _) = u.hits.iter().find(|(_, a)| a == "arg").unwrap();
                u.click(&Client, [x + w / 2., y + h / 2.], 0, 0);
                assert_eq!(u.focus, 3);
                u.insert("Mira Grüße");
                assert_eq!(u.argument, "Mira Grüße");
                for key in ["c", "v", "s"] {
                    u.press(&Client, key, 2);
                    assert!(u.pending.is_empty());
                }
                u.press(&Client, "backspace", 0);
                assert_eq!(u.argument, "Mira Grüß");
                u.press(&Client, "a", 2);
                u.insert("Noah");
                assert_eq!(u.argument, "Noah");
                u.press(&Client, "home", 0);
                u.press(&Client, "delete", 0);
                u.insert("N");
                assert_eq!(u.argument, "Noah");
                u.press(&Client, "a", 2);
                u.press(&Client, "delete", 0);
                assert!(u.argument.is_empty());
            }
        }
    }
    #[test]
    fn network_recipient_and_message() {
        let mut u = Ui::default();
        u.page(8);
        assert_eq!(u.focus, 3);
        u.network.friends.push("Mira".into());
        u.paint(&mut Canvas([480., 270.]), [0., 0.], "mod", DEFAULT_MAP);
        u.click(&Client, [132., 156.], 0, 0);
        assert_eq!(u.argument, "Mira ");
        let mut state = State::default();
        u.pending = "net:dm".into();
        u.action(&mut Client, &mut state);
        assert!(u.note.contains("Nachricht"));
        u.insert("Hallo 🦎");
        u.press(&Client, "left", 0);
        u.insert("liebe ");
        assert_eq!(u.argument, "Mira Hallo liebe 🦎");
        u.press(&Client, "enter", 0);
        assert_eq!(u.pending, "net:dm");
        u.pending.clear();
        u.press(&Client, "enter", 0);
        assert!(u.pending.is_empty());
        u.press(&Client, "a", 2);
        u.insert(&"ü".repeat(121));
        u.paint(&mut Canvas([320., 240.]), [0., 0.], "mod", DEFAULT_MAP);
        u.pending = "net:dm".into();
        u.argument.insert_str(0, "Mira ");
        u.action(&mut Client, &mut state);
        assert!(u.note.contains("120"));
        u.page(7);
        assert_eq!(u.focus, 0);
        assert!(u.argument.is_empty());
    }
    #[test]
    fn wheel_editor_and_title() {
        let mut u = Ui::default();
        u.paint(&mut Canvas([480., 270.]), [0., 0.], "title", DEFAULT_MAP);
        assert!(u.hits.iter().any(|(_, a)| a == "p12"));
        assert!(!u.hits.iter().any(|(_, a)| a == "stock"));
        for size in [[320., 240.], [480., 270.], [3440., 1440.]] {
            u.page(12);
            u.paint(&mut Canvas(size), [0., 0.], "mod", DEFAULT_MAP);
            let ring = u.editor_ring.unwrap();
            assert!(u.hit(ring.center).is_empty());
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                assert_eq!(
                    u.hit([
                        ring.center[0] + a.sin() * ring.radius * 0.7,
                        ring.center[1] - a.cos() * ring.radius * 0.7
                    ]),
                    format!("wheel:{i}")
                );
            }
            assert_eq!(
                u.hits
                    .iter()
                    .filter(|(_, a)| a.starts_with("assign:"))
                    .count(),
                16
            );
            assert_eq!(
                u.hits
                    .iter()
                    .filter(|(_, a)| a.starts_with("symbol:"))
                    .count(),
                20
            );
        }
    }
    #[test]
    fn play_and_server_list() {
        assert!(matches!(title_command("play"),TitleRequest::Connect(a) if a=="UnitedLizard.net"));
        assert!(matches!(title_command("multi"), TitleRequest::ServerList));
    }
    #[test]
    fn drag_network_both_directions_and_cut() {
        for size in [[320., 240.], [480., 270.], [1280., 720.], [3440., 1440.]] {
            let scale = f32::min(size[0] / 480., size[1] / 270.);
            let pos = |x: f32| {
                [
                    (size[0] - 480. * scale) * 0.5 + x * scale,
                    (size[1] - 270. * scale) * 0.5 + 62. * scale,
                ]
            };
            let mut u = Ui::default();
            let board = super::clipboard_tests::Clipboard::default();
            u.page(8);
            u.insert("Aü🦎B");
            let mut d = Canvas(size);
            u.paint(&mut d, pos(27.), "mod", DEFAULT_MAP);
            for (a, b) in [(27., 39.), (39., 27.)] {
                u.click(&Client, pos(a), 0, 0);
                u.paint(&mut d, pos(b), "mod", DEFAULT_MAP);
                assert_eq!(u.copy_value(true), Some("ü🦎"));
                u.release(pos(b));
                u.paint(&mut d, pos(21.), "mod", DEFAULT_MAP);
                assert_eq!(u.copy_value(true), Some("ü🦎"));
            }
            u.press(&Client, "x", 2); // clipboard unavailable
            assert_eq!(u.argument, "Aü🦎B");
            assert_eq!(u.copy_value(true), Some("ü🦎"));
            u.press(&board, "key.keyboard.x", 2);
            assert_eq!(u.argument, "AB");
            assert_eq!(u.net_input.cursor, 1);
            u.press(&board, "x", 2); // no selection
            assert_eq!(u.argument, "AB");
            u.press(&board, "v", 2);
            assert_eq!(u.argument, "Aü🦎B");
            assert!(u.pending.is_empty());
        }
    }

    fn open_menu(u: &mut Ui, d: &mut Canvas, m: [f32; 2]) -> [Rect; 4] {
        u.paint(d, m, "mod", DEFAULT_MAP);
        u.click(&Client, m, 1, 0);
        u.paint(d, m, "mod", DEFAULT_MAP);
        let rows = u.text_mouse.menu.as_ref().unwrap().rows;
        for [x, y, w, h] in rows {
            assert!(x >= 0. && y >= 0. && x + w <= d.0[0] && y + h <= d.0[1]);
        }
        rows
    }

    fn choose(u: &mut Ui, d: &mut Canvas, board: &dyn ClientHost, m: [f32; 2], i: usize) {
        let [x, y, w, h] = open_menu(u, d, m)[i];
        let pos = [x + w / 2., y + h / 2.];
        u.click(board, pos, 0, 0);
        u.release(pos);
        assert!(u.text_mouse.menu.is_none());
        assert!(u.pending.is_empty());
    }

    #[test]
    fn network_context_menu() {
        let mut u = Ui::default();
        let board = super::clipboard_tests::Clipboard::default();
        let mut d = Canvas([480., 270.]);
        u.page(8);
        u.insert("Aü🦎B");
        let m = [450., 62.];
        u.paint(&mut d, m, "mod", DEFAULT_MAP);
        u.click(&Client, [27., 62.], 0, 0);
        u.release([39., 62.]);
        choose(&mut u, &mut d, &board, m, 1);
        assert_eq!(board.editor_paste_text().as_deref(), Some("ü🦎"));
        choose(&mut u, &mut d, &Client, m, 0);
        assert_eq!(u.argument, "Aü🦎B");
        choose(&mut u, &mut d, &board, m, 0);
        assert_eq!(u.argument, "AB");
        choose(&mut u, &mut d, &board, [27., 62.], 2);
        assert_eq!(u.argument, "Aü🦎B");
        choose(&mut u, &mut d, &board, m, 3);
        assert_eq!(u.copy_value(true), Some("Aü🦎B"));
    }

    #[test]
    fn macro_context_menu() {
        let mut u = Ui { entries: vec![Entry::default(); 12], ..Default::default() };
        let mut d = Canvas([480., 270.]);
        let board = super::clipboard_tests::Clipboard::default();
        u.page(6);
        u.focus = 1;
        u.insert("A\nB");
        let m = [448., 196.];
        choose(&mut u, &mut d, &board, m, 3);
        choose(&mut u, &mut d, &board, m, 0);
        assert!(u.entries[0].code.is_empty());
        choose(&mut u, &mut d, &board, m, 2);
        assert_eq!(u.entries[0].code, "A\nB");
        u.press(&board, "z", 2);
        assert!(u.entries[0].code.is_empty());
        u.blocks = true;
        u.entries[0].name = "Name".into();
        u.argument = "Suche".into();
        for (x, expected) in [(178., "Name"), (67.5, "Suche")] {
            choose(&mut u, &mut d, &board, [x, 77.], 3);
            choose(&mut u, &mut d, &board, [x, 77.], 1);
            assert_eq!(board.editor_paste_text().as_deref(), Some(expected));
        }
        assert!(!u.vm.running());
    }

    #[test]
    fn context_menu_dismiss_and_disabled() {
        let mut u = Ui::default();
        let mut d = Canvas([960., 540.]);
        u.page(8);
        let m = [880., 124.];
        open_menu(&mut u, &mut d, m);
        assert!(!u.menu_enabled("x") && !u.menu_enabled("c") && !u.menu_enabled("a"));
        assert!(u.menu_enabled("v"));
        u.press(&Client, "key.keyboard.escape", 0);
        assert!(u.text_mouse.menu.is_none());
        open_menu(&mut u, &mut d, m);
        u.click(&Client, [64., 510.], 0, 0);
        assert!(u.text_mouse.menu.is_none());
        assert!(u.pending.is_empty());
        assert_eq!(u.page, 8);
    }

    #[test]
    fn nature_pages_and_separate_switches() {
        let mut u = Ui::default();
        u.page(14);
        u.group = 12;
        u.options = FLAGS.map(|(_, v)| v);
        u.numbers = RANGES.map(|(_, _, _, _, v)| v);
        let mut d = Canvas([480., 270.]);
        let mut shown = Vec::new();
        for first in [0, 7] {
            u.list = first;
            u.paint(&mut d, [0., 0.], "mod", DEFAULT_MAP);
            for (_, id) in &u.hits {
                if let Some(n) = id.strip_prefix("raise:") {
                    shown.push(n.parse::<usize>().unwrap());
                }
            }
        }
        shown.sort();
        assert_eq!(shown, [1, 2, 7, 8, 15, 44, 45, 46, 47, 48, 49, 50]);
        for (i, key) in ["grasswind", "fernwind", "flowerwind", "grasscolor", "windsound", "leafwind", "weatherwind"]
            .into_iter().enumerate()
        {
            assert_eq!(FLAGS[11 + i].0, key);
            let before = u.pref_value(44 + i);
            u.options[11 + i] = before == 0;
            assert_eq!(u.pref_value(44 + i), 1 - before);
        }
        assert_eq!(u.pref_value(1), 1);
        assert_eq!(u.pref_value(2), 0);
    }

    #[test]
    fn canopy_wind_is_independent() {
        let mut u = Ui::default();
        u.page(14);
        u.group = 12;
        u.options = FLAGS.map(|(_, v)| v);
        assert!(u.pref_list()[..7].contains(&49));
        assert_eq!(u.pref_value(49), 1);
        u.options[16] = false;
        assert_eq!(u.pref_value(49), 0);
        for id in [7, 8, 44, 45, 46] {
            assert_eq!(u.pref_value(id), 1);
        }
        u.options.fill(false);
        u.options[16] = true;
        assert_eq!(u.pref_value(49), 1);
        u.argument = "Baumblätter".into();
        assert_eq!(u.pref_list(), [49]);
    }

    #[test]
    fn weather_wind_has_its_own_toggle() {
        let mut u = Ui::default();
        u.page(14);
        u.group = 12;
        u.options = FLAGS.map(|(_, v)| v);
        u.wind_values = [0, 40, 100, 200, 0, 90];
        assert_eq!(u.pref_value(50), 1);
        assert!(u.pref_list()[..7].contains(&50));
        u.paint(&mut Canvas([480., 270.]), [0., 0.], "mod", DEFAULT_MAP);
        let [x, y, w, h] = u.hits.iter().find(|(_, id)| id == "raise:50").unwrap().0;
        u.click(&Client, [x + w / 2., y + h / 2.], 0, 0);
        assert_eq!(u.pending, "raise:50");
        assert_eq!(FLAGS[17].0, "weatherwind");
        u.options[17] = false;
        assert_eq!(u.pref_value(50), 0);
        assert_eq!(u.wind_values, [0, 40, 100, 200, 0, 90]);
        assert!([11, 12, 13, 16].iter().all(|&i| u.options[i]));
        u.argument = "Dynamischer Wind".into();
        assert_eq!(u.pref_list(), [50]);
    }

    #[test]
    fn drag_wind_controls_at_multiple_scales() {
        for size in [[320., 240.], [480., 270.], [1920., 1080.], [3440., 1440.]] {
            let mut u = Ui::default();
            u.page(14);
            u.group = 12;
            u.wind_values = WIND_DEFAULTS;
            let mut d = Canvas(size);
            for (i, expected) in [0, 55, 125, 200, 15, 85].into_iter().enumerate() {
                u.list = if i % 2 == 0 { 0 } else { 7 };
                u.paint(&mut d, [0., 0.], "mod", DEFAULT_MAP);
                let action = format!("wind:{i}");
                let [x, y, w, h] = u.hits.iter().find(|(_, id)| id == &action).unwrap().0;
                let start = [x + w / 2., y + h / 2.];
                u.click(&Client, start, 0, 0);
                let end = x + w * [-0.1, 0.274, 0.63, 1.2, 0.16, 0.84][i];
                u.paint(&mut d, [end, y], "mod", DEFAULT_MAP);
                assert_eq!(u.finish_wind(end), Some((WIND_KEYS[i], expected)));
                assert_eq!(u.finish_wind(x), None);
                assert!(u.pending.is_empty());
            }
            assert_eq!(u.wind_values, [0, 55, 125, 200, 15, 85]);
            assert_eq!(Ui::wind_percent(0, [4., 0., 90., 12.], 49.), 100);
        }
    }

    #[test]
    fn reset_wind_preserves_toggles() {
        #[derive(Default)]
        struct Settings(std::cell::RefCell<Vec<(String, String)>>);
        impl Host for Settings {}
        mod_api::impl_host_areas!(Settings, except(config));
        impl mod_api::prelude::ConfigHost for Settings {
            fn set_setting(&self, owner: &str, key: &str, value: &str) {
                assert_eq!(owner, ID);
                self.0.borrow_mut().push((key.into(), value.into()));
            }
        }
        impl ClientHost for Settings {}
        mod_api::impl_client_host_areas!(Settings);
        let host = Settings::default();
        let mut u = Ui::default();
        u.page(14);
        u.group = 12;
        u.options[12] = true;
        u.options[17] = true;
        let before = u.options;
        u.wind_values = [0, 50, 150, 200, 90, 0];
        u.paint(&mut Canvas([480., 270.]), [0., 0.], "mod", DEFAULT_MAP);
        u.click(&host, [400., 218.], 0, 0);
        assert_eq!(u.options, before);
        assert_eq!(u.wind_values, [85, 70, 55, 65, 30, 65]);
        assert_eq!(host.0.into_inner(), [
            ("grassstrength", "85"), ("fernstrength", "70"),
            ("flowerstrength", "55"), ("leafstrength", "65"),
            ("rainboost", "30"), ("stormboost", "65"),
        ].map(|(key, value)| (key.to_owned(), value.to_owned())));
    }

    fn tap_text(u: &mut Ui, d: &mut Canvas, m: [f32; 2], time: u64) {
        u.text_mouse.now = time;
        u.paint(d, m, "mod", DEFAULT_MAP);
        u.click(&Client, m, 0, 0);
        u.paint(d, m, "mod", DEFAULT_MAP);
        u.release(m);
    }

    #[test]
    fn network_multiple_clicks() {
        let mut u = Ui::default();
        u.page(8);
        u.insert("Los Grüße_2! 🦎");
        let mut d = Canvas([480., 270.]);
        let m = [86., 62.]; // right half of final digit
        tap_text(&mut u, &mut d, m, 10);
        tap_text(&mut u, &mut d, m, 600);
        assert_eq!(u.copy_value(true), Some(""));
        tap_text(&mut u, &mut d, m, 800);
        assert_eq!(u.copy_value(true), Some("Grüße_2"));
        tap_text(&mut u, &mut d, m, 950);
        assert_eq!(u.copy_value(true), Some("Los Grüße_2! 🦎"));
        tap_text(&mut u, &mut d, m, 1050);
        assert_eq!(u.copy_value(true), Some(""));
        tap_text(&mut u, &mut d, [23., 62.], 1100);
        assert_eq!(u.copy_value(true), Some(""));
        assert!(u.pending.is_empty());
    }

    #[test]
    fn macro_multiple_clicks() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            ..Default::default()
        };
        u.page(6);
        u.focus = 1;
        u.insert("a\n  hallo_Welt!\nende");
        let mut d = Canvas([480., 270.]);
        let m = [170., 132.];
        tap_text(&mut u, &mut d, m, 10);
        tap_text(&mut u, &mut d, m, 110);
        assert_eq!(u.copy_value(true), Some("hallo_Welt"));
        tap_text(&mut u, &mut d, m, 220);
        assert_eq!(u.copy_value(true), Some("  hallo_Welt!"));
        u.insert("neu");
        assert_eq!(u.entries[0].code, "a\nneu\nende");
        u.press(&Client, "z", 2);
        assert_eq!(u.entries[0].code, "a\n  hallo_Welt!\nende");
    }

    #[test]
    fn word_edges_and_empty_lines() {
        let s = "ä\n\nü\u{308} 🦎";
        assert_eq!(&s[click_span(s, 2, false)], "ä");
        assert_eq!(click_span(s, 3, true), 3..3);
        assert_eq!(click_span(s, 3, false), 3..3);
        assert_eq!(&s[click_span(s, 4, false)], "ü\u{308}");
        assert_eq!(&s[click_span(s, s.len(), false)], "🦎");
        assert_eq!(&s[click_span(s, s.len(), true)], "ü\u{308} 🦎");
    }

    #[test]
    fn drag_scrolled_fields() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            ..Default::default()
        };
        let mut d = Canvas([480., 270.]);
        u.page(8);
        u.insert(&"ü".repeat(120));
        u.paint(&mut d, [0., 0.], "mod", DEFAULT_MAP);
        u.click(&Client, [27., 62.], 0, 0);
        u.paint(&mut d, [45., 62.], "mod", DEFAULT_MAP);
        u.release([45., 62.]);
        assert_eq!(u.copy_value(true), Some("üüü"));
        u.page(6);
        u.focus = 1;
        u.entries[0].code = (0..12).map(|i| format!("L{i}")).collect::<Vec<_>>().join("\n");
        u.cursor = 0;
        u.paint(&mut d, [0., 0.], "mod", DEFAULT_MAP);
        u.click(&Client, [152., 122.], 0, 0);
        for n in 1..=4 {
            u.text_mouse.now = n * 100;
            u.paint(&mut d, [180., 205.], "mod", DEFAULT_MAP);
        }
        u.release([180., 205.]);
        assert_eq!(u.copy_value(true), Some(u.entries[0].code.as_str()));
    }

    #[test]
    fn drag_multiline_cut_and_undo() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            ..Default::default()
        };
        let board = super::clipboard_tests::Clipboard::default();
        u.page(6);
        u.focus = 1;
        u.insert("ABC\nüä\nXYZ");
        let mut d = Canvas([480., 270.]);
        u.paint(&mut d, [0., 0.], "mod", DEFAULT_MAP);
        u.click(&Client, [161.6, 141.6], 0, 0);
        u.release([156.8, 122.2]);
        assert_eq!(u.copy_value(true), Some("BC\nüä\nXY"));
        u.press(&board, "x", 2);
        assert_eq!(u.entries[0].code, "AZ");
        assert_eq!(u.cursor, 1);
        u.press(&board, "z", 2);
        assert_eq!(u.entries[0].code, "ABC\nüä\nXYZ");
        u.press(&board, "y", 2);
        u.press(&board, "v", 2);
        assert_eq!(u.entries[0].code, "ABC\nüä\nXYZ");
        assert!(!u.vm.running());
    }

    #[test]
    fn drag_macro_name_and_search() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            ..Default::default()
        };
        let board = super::clipboard_tests::Clipboard::default();
        u.page(6);
        u.blocks = true;
        u.entries[0].name = "Test".into();
        u.argument = "Test".into();
        let mut d = Canvas([480., 270.]);
        for x in [178., 67.5] {
            u.paint(&mut d, [0., 0.], "mod", DEFAULT_MAP);
            u.click(&Client, [x - 4.62, 77.], 0, 0);
            u.release([x + 4.62, 77.]);
            assert_eq!(u.copy_value(true), Some("es"));
            u.press(&board, "x", 2);
            assert_eq!(u.copy_value(false), Some("Tt"));
            u.press(&board, "v", 2);
            assert_eq!(u.copy_value(false), Some("Test"));
        }
    }
    #[test]
    fn scrolled_script_click() {
        let mut u = Ui {
            entries: vec![
                Entry {
                    code: "W".repeat(120),
                    ..Default::default()
                };
                12
            ],
            ..Default::default()
        };
        u.page(6);
        u.cursor = 120;
        u.focus = 1;
        u.paint(&mut Canvas([480., 270.]), [0., 0.], "mod", DEFAULT_MAP);
        u.click(&Client, [152., 119.], 0, 0);
        assert_eq!(u.cursor, 64);
    }
    #[test]
    fn undo_unicode_and_completion() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            ..Default::default()
        };
        u.page(6);
        u.focus = 1;
        u.insert("LOG(ü)\nEND");
        u.press(&Client, "key.keyboard.tab", 0);
        assert_eq!(u.entries[0].code, "LOG(ü)\nENDIF");
        u.rewind(false);
        assert!(u.entries[0].code.ends_with("END"));
        u.rewind(true);
        assert!(u.entries[0].code.ends_with("ENDIF"));
    }
    #[test]
    fn bridge_history() {
        let mut u = Ui::default();
        for i in 0..80 {
            let data = wire(&format!("info {i}"));
            u.receive(CHANNEL, &data[CHANNEL.len() + 1..]);
        }
        assert_eq!(u.log.len(), 64);
        assert_eq!(u.log.back().unwrap(), "info 79");
    }
    #[test]
    fn view_bounds() {
        assert_eq!(decode_view("99 200 70").0, [16, 8]);
        assert_eq!(decode_view("").0, [0, 3]);
        assert!(decode_view("0 1 555").1[0] < SYMBOLS.len());
    }
    #[test]
    fn classic_pause_navigation() {
        let mut probe = Ui::default();
        assert!(probe.active(&Client, "paused"));
        assert!(!probe.active(&Client, "pause"));
        probe.stock_pause = true;
        assert!(!probe.active(&Client, "paused"));
        let mut u = Ui::default();
        for local in [true, false] {
            u.local_world = local;
            for fade in [1., 0.5, 0.] {
                u.fade = fade;
                for size in [[320., 240.], [480., 270.], [3440., 1440.], [270., 480.]] {
                    for (tab, actions) in [
                        (
                            "pausehome",
                            [
                                "frompause:8",
                                "frompause:0",
                                "frompause:9",
                                "frompause:14",
                                "pausemore",
                            ],
                        ),
                        (
                            "pausemore",
                            [
                                "pausehome",
                                "frompause:6",
                                "frompause:14",
                                "frompause:7",
                                "frompause:8",
                            ],
                        ),
                        (
                            "pauseoptions",
                            [
                                "pausehome",
                                "frompause:14",
                                "frompause:13",
                                "frompause:1",
                                "stockpause",
                            ],
                        ),
                    ] {
                        assert!(u.pause_navigation(tab));
                        assert!(u.hits.is_empty());
                        u.paint(&mut Canvas(size), [0., 0.], "paused", DEFAULT_MAP);
                        assert_eq!(u.hits.len(), 9);
                        assert_eq!(
                            u.pause_escape(),
                            if tab == "pausehome" {
                                "resume"
                            } else {
                                "pausehome"
                            }
                        );
                        for (([x, y, w, h], cmd), expected) in u
                            .hits
                            .iter()
                            .skip(2)
                            .zip(actions.into_iter().chain(["resume", "pauseleave"]))
                        {
                            assert_eq!(cmd, expected);
                            assert_eq!(u.hit([x + w * 0.5, y + h * 0.5]), expected);
                            assert!(
                                *x >= 0. && x + w < size[0] * 0.55 && *y >= 0. && y + h < size[1]
                            );
                        }
                    }
                }
            }
        }
        u.reset_pause();
        assert_eq!(u.pause_escape(), "resume");
    }
    #[test]
    fn separate_controls() {
        let mut u = Ui {
            entries: vec![
                Entry {
                    code: "W".repeat(120),
                    ..Default::default()
                };
                12
            ],
            cards: [1; 12],
            ..Default::default()
        };
        for size in [
            [320., 240.],
            [480., 270.],
            [854., 480.],
            [1280., 1024.],
            [3440., 1440.],
        ] {
            for n in 0usize..=32 {
                u.pause_tab = n.saturating_sub(17) as u8;
                u.page(match n {
                    20..=25 => 8,
                    26..=29 => 12,
                    30 | 31 => 6,
                    32 => 13,
                    _ => n.min(15),
                });
                u.network.staff = true;
                u.social = n.saturating_sub(20) % 6;
                u.sheet = n.saturating_sub(26) % 4;
                u.blocks = n == 30;
                u.debug_panel = n == 31;
                u.layout.wide = n == 32;
                assert!(u.hits.is_empty());
                u.paint(
                    &mut Canvas(size),
                    [0., 0.],
                    if (17..=19).contains(&n) {
                        "paused"
                    } else if n == 16 {
                        "title"
                    } else {
                        "mod"
                    },
                    DEFAULT_MAP,
                );
                for (i, ([x, y, w, h], a)) in u.hits.iter().enumerate() {
                    assert!(
                        *x >= 0. && *y >= 0. && x + w <= size[0] + 0.01 && y + h <= size[1] + 0.01,
                        "{n} {a}"
                    );
                    for ([l, t, b, d], c) in &u.hits[..i] {
                        assert!(
                            x + w <= l + 0.01
                                || l + b <= x + 0.01
                                || y + h <= t + 0.01
                                || t + d <= y + 0.01,
                            "{n} {a} {c}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn panels_and_taps() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            cards: [1; 12],
            ..Default::default()
        };
        for n in 0..=13 {
            u.page(n.min(12));
            let mut canvas = Canvas([480., 270.]);
            u.paint(
                &mut canvas,
                [0., 0.],
                if n == 13 { "title" } else { "mod" },
                DEFAULT_MAP,
            );
            assert!(u.hits.len() >= 4);
            for (r, id) in &u.hits {
                let [x, y, w, h] = *r;
                assert!(x >= 0. && y >= 0. && x + w <= 480. && y + h <= 270.);
                assert_eq!(&u.hit([x + w / 2., y + h / 2.]), id)
            }
            if n == 13 {
                assert_eq!(u.hit([240., 135.]), "play")
            }
            if n == 6 {
                u.click(&Client, [154., 119.], 0, 0);
                u.insert("LOG(ü)");
                u.press(&Client, "key.keyboard.left", 0);
                u.press(&Client, "key.keyboard.backspace", 0);
                assert_eq!(u.entries[0].code, "LOG()");
            }
        }
    }
    #[test]
    fn simulated_no_effects() {
        let mut vm =
            Vm::compile("IF(%HEALTH%<10)\nKEY(jump)\nCHAT(/test)\nSLOT(2)\nNOTIFY(Test)\nENDIF")
                .unwrap();
        vm.sim = true;
        assert!(!vm.tick(&mut Client).unwrap());
    }
    #[test]
    fn execute() {
        let mut v = Vm::compile(
            "SET(a,2);DO(2);IF(%a%==2);SET(a,3);ELSE;SET(b,ok);ENDIF;LOOP;WAIT(2t);STOP",
        )
        .unwrap();
        assert!(v.tick(&mut Client).unwrap());
        assert!(v.tick(&mut Client).unwrap());
        assert!(!v.tick(&mut Client).unwrap());
        let mut v = Vm::compile("DO();LOOP").unwrap();
        assert!(v.tick(&mut Client).unwrap());
        v.stop(&mut Client);
        assert!(!v.running())
    }
}
#[cfg(test)]
mod design_test {
    use super::*;
    #[derive(Default)]
    struct Screen(String);
    fn color(c: u32) -> String {
        format!("#{:08x}", c.rotate_left(8))
    }
    impl DrawContext for Screen {
        fn quad(&mut self, q: [[f32; 2]; 4], c: u32) {
            self.0 += &format!(
                "<polygon points='{}' fill='{}'/>",
                q.map(|[x, y]| format!("{x},{y}")).join(" "),
                color(c)
            );
        }
        fn size(&self) -> [f32; 2] {
            [480., 270.]
        }
        fn text_width(&self, l: &str) -> f32 {
            l.chars()
                .map(|k| if " .:il!|".contains(k) { 3. } else { 6. })
                .sum()
        }
        fn text_scaled(&mut self, l: &str, [x, y]: [f32; 2], c: u32, _: bool, z: f32) {
            let s = l
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            self.0 += &format!(
                "<text x='{x}' y='{}' fill='{}' font-size='{}' font-weight='{}' textLength='{}' lengthAdjust='spacingAndGlyphs'>{s}</text>",
                y + 7.6 * z,
                color(c),
                9.5 * z,
                if z > 0.8 { 650 } else { 450 },
                self.text_width(l) * z
            )
        }
        fn triangles(&mut self, ts: &[[GuiVertex; 3]]) {
            for t in ts {
                let vertices = t
                    .iter()
                    .map(|v| format!("{},{}", v.pos[0], v.pos[1]))
                    .collect::<Vec<_>>()
                    .join(" ");
                self.0 += &format!(
                    "<polygon points='{vertices}' fill='{}' stroke='{}' stroke-width='0.4'/>",
                    color(t[0].argb),
                    color(t[0].argb)
                );
            }
        }
        fn fill(&mut self, [x, y, w, h]: Rect, c: u32) {
            self.0 += &format!(
                "<rect x='{x}' y='{y}' width='{w}' height='{h}' fill='{}'/>",
                color(c)
            )
        }
        fn fill_gradient(&mut self, [x, y, w, h]: Rect, c: u32, d: u32) {
            let id = self.0.len();
            self.0 += &format!(
                "<defs><linearGradient id='g{id}' x2='0' y2='1'><stop stop-color='{}'/><stop offset='1' stop-color='{}'/></linearGradient></defs><rect x='{x}' y='{y}' width='{w}' height='{h}' fill='url(#g{id})'/>",
                color(c),
                color(d)
            )
        }
        fn sprite(
            &mut self,
            l: &str,
            [a, b, sw, sh]: Rect,
            [x, y, w, h]: Rect,
            _: Option<u32>,
        ) -> bool {
            let n = l.split(':').next_back().unwrap();
            let (i, j) = if n == "castle" {
                (960, 540)
            } else {
                (sw as usize, sh as usize)
            };
            self.0 += &format!(
                "<svg x='{x}' y='{y}' width='{w}' height='{h}' viewBox='{a} {b} {sw} {sh}'><image width='{i}' height='{j}' href='{n}.png'/></svg>"
            );
            true
        }
    }
    #[test]
    fn night_screens() {
        let mut u = Ui {
            entries: vec![Entry::default(); 12],
            enabled: [true; 5],
            pan: 24.,
            ..Default::default()
        };
        for (i, (name, k)) in [
            ("Koordinaten", "J"),
            ("Lebenswarnung", "H"),
            ("Baupalette", "M4"),
            ("Begrüßung", "G"),
        ]
        .iter()
        .enumerate()
        {
            u.entries[i].name = name.to_string();
            u.entries[i].key = key(k, true);
        }
        u.entries[1].code="IF(%HEALTH%<10)\n  LOG(Wenig Leben!)\n  WAIT(1s)\n  NOTIFY(Deckung suchen)\nELSE\n  LOG(Alles in Ordnung)\nENDIF".into();
        u.entries[1].block = true;
        for (i, n) in [
            (10, "Cosmetics"),
            (16, "Menu"),
            (16, "Servers"),
            (6, "Blocks"),
            (17, "Pause"),
            (18, "Weitere"),
            (19, "Spieloptionen"),
            (8, "Social"),
            (13, "Hud"),
            (14, "Options"),
            (15, "Build"),
            (12, "Wheel"),
            (0, "Dashboard"),
            (1, "Keyboard"),
            (1, "KeyboardUS"),
            (1, "KeyboardTKL"),
            (1, "Keyboard75"),
            (1, "Keyboard65"),
            (1, "Keyboard60"),
            (1, "KeyMouse"),
            (1, "KeyHint"),
            (6, "Editor"),
        ] {
            if i == 8 {
                u.network.accept("friends Mira,Noah,Elli");
                u.network.accept("online11 Mira,Elli");
                u.network.accept("info Spieler · 8 online · 20 TPS");
                u.online = true;
                u.log.push_back("Beispielansicht • Testprofil".into());
            }
            u.wheel_key = "Maustaste 4".into();
            u.symbols = decode_view("").1;
            u.us = n == "KeyboardUS";
            u.home_list = n == "Servers";
            u.blocks = n == "Blocks";
            u.page(i);
            u.keyview.size = match n {
                "KeyboardTKL" => 1,
                "Keyboard75" => 2,
                "Keyboard65" => 3,
                "Keyboard60" => 4,
                _ => 0,
            };
            u.keyview.mouse = n == "KeyMouse";
            if n == "KeyHint" {
                u.entries[4].name = "Heilung".into();
                u.entries[4].key = key("H", true);
                u.keyview.frame(0, "key.keyboard.h", |_| false);
                u.keyview.frame(400, "key.keyboard.h", |_| false);
                u.keyview.pulse("key.keyboard.w", true);
            } else {
                u.entries[4] = Entry::default();
            }
            if n == "Cosmetics" {
                u.studio.show.pet = true;
                u.studio.show.back = 1;
            }
            u.pause_tab = if i >= 17 { (i - 17) as u8 } else { 0 };
            u.group = 2;
            u.native_values = [16, 10, 75, 60, 55, 1, 0, 1, 0, 1, 0, 1, 1, 0, 0];
            u.stars = 1 << 17;
            u.options = FLAGS.map(|(_, v)| v);
            u.numbers = RANGES.map(|(_, _, _, _, v)| v);
            u.hud_at = [0, 3];
            u.shape_radius = 4;
            if i == 6 {
                u.index = 1
            }
            let mut d = Screen::default();
            u.paint(
                &mut d,
                if n == "KeyHint" {
                    [164., 147.]
                } else {
                    [0., 0.]
                },
                if i >= 17 {
                    "paused"
                } else if i == 16 {
                    "title"
                } else {
                    "mod"
                },
                DEFAULT_MAP,
            );
            if n == "Servers" {
                assert_eq!(u.hit([300., 160.]), "play");
                assert_eq!(u.hit([270., 190.]), "otherlist");
                assert_eq!(u.hits.len(), 3);
            }
            if i == 0 {
                assert_eq!(u.hit([425., 80.]), "p1");
                u.argument = "flügel".into();
                u.paint(&mut Screen::default(), [0., 0.], "mod", DEFAULT_MAP);
                assert_eq!(u.hit([425., 80.]), "p10");
            }
            if i == 1 {
                assert!(
                    u.hits.iter().filter(|(_, a)| a.starts_with("key:")).count()
                        >= if u.keyview.mouse {
                            14
                        } else if u.keyview.size == 0 {
                            104
                        } else {
                            61
                        }
                )
            }
            if i == 6 && !u.blocks {
                assert_eq!(u.hit([426., 222.]), "save");
                assert_eq!(u.hit([156., 124.]), "code")
            }
            if let Ok(dir) = std::env::var("UL_RENDER_TEST") {
                if i == 1 {
                    let hits = u
                        .hits
                        .iter()
                        .filter(|(_, a)| a.starts_with("key:") || a == "layout")
                        .map(|([x, y, w, h], a)| format!("{x} {y} {w} {h} {a}"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    std::fs::write(std::path::Path::new(&dir).join(format!("{n}.keys")), hits)
                        .unwrap();
                }
                std::fs::write(std::path::Path::new(&dir).join(format!("{n}.html")),format!("<style>body{{margin:0}}svg{{font-family:Arial,sans-serif}}text{{white-space:pre}}</style><svg width='100%' viewBox='0 0 480 270'>{}</svg>",d.0)).unwrap()
            }
        }
    }
}

const RANGES: [(&str, &str, usize, usize, usize); 6] = [
    ("target", "Ziel-FPS", 30, 240, 60),
    ("radius", "Bauradius", 1, 10, 4),
    ("pose", "Bewegungsstil", 0, 4, 3),
    ("fog", "Nebel", 0, 4, 3),
    ("tint", "Pflanzenfarbe", 0, 3, 1),
    ("scale", "Handgröße (%)", 65, 130, 100),
];
fn decode_view(data: &str) -> ([u8; 2], [usize; 8]) {
    let mut it = data.split_whitespace().map(|n| n.parse::<usize>().ok());
    (
        [
            it.next().flatten().unwrap_or(0).min(16) as u8,
            it.next().flatten().unwrap_or(3).min(8) as u8,
        ],
        std::array::from_fn(|i| it.next().flatten().unwrap_or(i) % SYMBOLS.len()),
    )
}

include!("settings11.rs");

include!("hud11.rs");

include!("blocks11.rs");

include!("social11.rs");
include!("edit_clipboard.rs");
include!("text_mouse.rs");
include!("text_menu.rs");
