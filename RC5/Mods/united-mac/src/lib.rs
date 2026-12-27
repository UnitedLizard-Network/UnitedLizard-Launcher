mod atelier;
mod rig;
mod radial;
use radial::{Choice, LiveWheel, Ring};
mod ui;
mod vm;
use mod_api::*;
use std::collections::VecDeque;
use std::sync::Mutex;
const ID: &str = "unitedlizard";
const ORANGE: u32 = 0xffb7a5ff;
const SYMBOLS: [&str; 12] = [
    "layers",
    "terminal",
    "play",
    "square",
    "house",
    "archive",
    "folder-open",
    "user-round",
    "shield-check",
    "wrench",
    "package",
    "puzzle",
];
const WHITE: u32 = 0xfff7f7f8;
const DARK: u32 = 0xe714102b;
type Pos = [i32; 3];
const MENU: [&str; 42] = [
    "Auswahl",
    "Marker",
    "Vision",
    "Makro 1",
    "Kamera",
    "Form",
    "Benchmark",
    "HUD",
    "Foto",
    "Makro 2",
    "Makro 3",
    "Makro 4",
    "Makro 5",
    "Palette",
    "Spiegel X",
    "Spiegel Z",
    "Makro 6",
    "Makro 7",
    "Makro 8",
    "Makro 9",
    "Makro 10",
    "Makro 11",
    "Makro 12",
    "Befehl",
    "Hauptrad",
    "Bauen",
    "PvP",
    "Makros",
    "Emotes",
    "Winken",
    "Jubel",
    "Tanz",
    "Gruß",
    "Nicken",
    "Zeigen",
    "Klatschen",
    "Wirbel",
    "Editor",
    "Freunde",
    "Galerie",
    "Inventar",
    "Werkzeuge",
];
const SHAPES: [&str; 6] = ["Aus", "Kreis", "Kugel", "Kuppel", "Bogen X", "Bogen Z"];
const KEYS: [(&str, &str); 9] = [
    ("wheel", "key.mouse.4"),
    ("vision", "key.keyboard.f7"),
    ("corner", "key.keyboard.k"),
    ("mark", "key.keyboard.m"),
    ("macro1", "key.keyboard.j"),
    ("macro2", "key.keyboard.unknown"),
    ("macro3", "key.keyboard.unknown"),
    ("macro4", "key.keyboard.unknown"),
    ("macro5", "key.keyboard.unknown"),
];
// The first four settings match the renderer's strength bytes. Weather boosts are independent.
const WIND_KEYS: [&str; 6] = [
    "grassstrength", "fernstrength", "flowerstrength", "leafstrength", "rainboost", "stormboost",
];
const WIND_DEFAULTS: [usize; WIND_KEYS.len()] = [85, 70, 55, 65, 30, 65];
const WIND_MAX: [usize; WIND_KEYS.len()] = [200, 200, 200, 200, 100, 100];
fn wind_settings() -> [SettingSpec; WIND_KEYS.len()] {
    std::array::from_fn(|i| {
        let key = WIND_KEYS[i];
        SettingSpec::range(key, format!("ul.{key}"), 0., WIND_MAX[i] as f64, 5., WIND_DEFAULTS[i] as f64)
    })
}
const FLAGS: [(&str, bool); 18] = [
    ("auto", false),
    ("fireflies", true),
    ("audio", false),
    ("hud", true),
    ("vision", false),
    ("weather", false),
    ("water", true),
    ("nature", true),
    ("foliage", true),
    ("motion", true),
    ("meter", true),
    ("grasswind", true),
    ("fernwind", true),
    ("flowerwind", true),
    ("grasscolor", true),
    ("windsound", false),
    ("leafwind", true),
    ("weatherwind", true),
];
fn flag(h: &dyn ClientHost, k: &str) -> bool {
    h.setting_bool(k)
        .unwrap_or_else(|| FLAGS.iter().any(|&(n, v)| n == k && v))
}
fn num(h: &dyn ClientHost, k: &str, d: f64) -> usize {
    h.setting_f64(k).unwrap_or(d) as usize
}
fn say(h: &mut dyn ClientHost, t: impl Into<String>) {
    let _ = h.show_action_bar(Text::literal(t.into()));
}
fn chat(h: &mut dyn ClientHost, t: impl Into<String>) {
    let _ = h.chat_line(Text::literal(t.into()));
}
fn aim(h: &dyn ClientHost) -> Option<Pos> {
    let a = h.raycast(80.)?;
    Some([a.block_x, a.block_y, a.block_z])
}
fn player(h: &dyn ClientHost) -> Option<[f64; 3]> {
    h.local_player()?.entity().position(h)
}
fn fmt([x, y, z]: Pos) -> String {
    format!("{x} {y} {z}")
}
fn dims(a: Pos, b: Pos) -> [u64; 3] {
    std::array::from_fn(|i| a[i].abs_diff(b[i]) as u64 + 1)
}
fn extent(a: Pos, b: Pos) -> String {
    let [x, y, z] = dims(a, b);
    format!(
        "{x} × {y} × {z}  |  {} Blöcke",
        x as u128 * y as u128 * z as u128
    )
}
fn shapes(kind: usize, r: i32) -> Vec<Pos> {
    let mut out = vec![];
    if kind == 0 {
        return out;
    }
    for y in -r..=r {
        for z in -r..=r {
            for x in -r..=r {
                let d = x * x + y * y + z * z;
                if d <= r * r
                    && d + 2 * x.abs().max(y.abs()).max(z.abs()) + 1 > r * r
                    && match kind {
                        1 => y == 0,
                        2 => true,
                        3 => y >= 0,
                        4 => z == 0 && y >= 0,
                        5 => x == 0 && y >= 0,
                        _ => false,
                    }
                {
                    out.push([x, y, z]);
                }
            }
        }
    }
    out
}
fn line(v: &mut Vec<WorldLine>, a: [f64; 3], b: [f64; 3], c: u32) {
    v.push(WorldLine::new(a, b, c, 2., WorldDepth::Tested));
}
fn outline(v: &mut Vec<WorldLine>, a: Pos, b: Pos, c: u32) {
    let lo: [f64; 3] = std::array::from_fn(|i| a[i].min(b[i]) as f64 - 0.007);
    let hi: [f64; 3] = std::array::from_fn(|i| a[i].max(b[i]) as f64 + 1.007);
    for k in 0..8 {
        let p = std::array::from_fn(|i| if k & (1 << i) == 0 { lo[i] } else { hi[i] });
        for i in 0..3 {
            if k & (1 << i) == 0 {
                let mut end = p;
                end[i] = hi[i];
                line(v, p, end, c);
            }
        }
    }
}
#[derive(Default, Clone)]
struct State {
    steps: Footwork,
    ui: ui::Ui,
    wheel: Option<LiveWheel>,
    wheel_requested: bool,
    gesture: Option<(usize, u64)>,
    pivot: Option<(Pos, usize)>,
    photo: Option<(u8, HudMode)>,
    perf: Performance,
    seconds: f32,
    elapsed: f32,
    frames_sec: usize,
    bag: Vec<u8>,
    weights: [u8; 9],
    seed: u32,
    a: Option<Pos>,
    b: Option<Pos>,
    mark: Option<Pos>,
    form: usize,
    origin: Option<Pos>,
    radius: i32,
    shape: Vec<Pos>,
    tick: u32,
    trees: VecDeque<Pos>,
    leaf_light: std::collections::BTreeMap<Pos, u32>,
    night: bool,
    grass: VecDeque<Pos>,
    frames: Option<Vec<f32>>,
    result: String,
    job: VecDeque<String>,
    wait: u32,
}
#[derive(Default)]
struct Lizard(Mutex<State>, std::sync::Arc<rig::WardrobeLayer>);
fn macro_path(slot: usize) -> ConfigPath {
    ConfigPath::new(&format!("slot{slot}.txt")).unwrap()
}
fn script(text: &str) -> Option<VecDeque<String>> {
    let steps: VecDeque<_> = text.split(';').map(str::trim).map(str::to_string).collect();
    if steps.len() > 24 || text.len() > 512 {
        return None;
    }
    for s in &steps {
        let (cmd, arg) = s.split_once(' ').unwrap_or((s, ""));
        if !match cmd {
            "warte" => arg.parse::<u32>().is_ok_and(|v| v > 0 && v <= 600),
            "slot" => arg.parse::<u8>().is_ok_and(|v| (1..=9).contains(&v)),
            "chat" | "info" => !arg.is_empty(),
            "marker" | "vision" | "auswahl" | "kamera" | "hud" | "form" => arg.is_empty(),
            _ => false,
        } {
            return None;
        }
    }
    Some(steps)
}
fn benchmark(mut t: Vec<f32>) -> String {
    if t.is_empty() {
        return String::new();
    }
    let fps = t.len() as f32 / t.iter().sum::<f32>();
    t.sort_by(|a, b| b.total_cmp(a));
    let low = |n: usize| {
        let n = t.len().div_ceil(n);
        n as f32 / t[..n].iter().sum::<f32>()
    };
    format!(
        "{fps:.0} FPS | 1 % {:.0} | 0,1 % {:.0} | >50 ms: {}",
        low(100),
        low(1000),
        t.iter().filter(|v| **v > 0.05).count()
    )
}
impl Lizard {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn start_macro(&self, h: &mut dyn ClientHost, n: usize) {
        let text = h
            .data_files()
            .read(&macro_path(n))
            .ok()
            .and_then(|v| String::from_utf8(v).ok());
        if let Some(q) = text.as_deref().and_then(script) {
            let mut s = self.state();
            s.wait = 0;
            s.job = q;
        } else {
            say(h, format!("Makro {n} leer • /ul makro {n} info Hallo"));
        }
    }
    fn act(&self, h: &mut dyn ClientHost, i: usize) {
        match i {
            0 => {
                let Some(p) = aim(h) else {
                    return say(h, "Bitte einen Block anvisieren");
                };
                let text = {
                    let mut s = self.state();
                    match (s.a, s.b) {
                        (Some(a), None) => {
                            s.b = Some(p);
                            extent(a, p)
                        }
                        _ => {
                            s.a = Some(p);
                            s.b = None;
                            format!("Punkt A • {}", fmt(p))
                        }
                    }
                };
                say(h, text);
            }
            1 => {
                let Some(p) = aim(h).or_else(|| player(h).map(|p| p.map(|x| x.floor() as i32)))
                else {
                    return;
                };
                self.state().mark = Some(p);
                say(h, format!("Marker • {}", fmt(p)));
            }
            2 | 7 => {
                let k = if i == 2 { "vision" } else { "hud" };
                let next = !flag(h, k);
                h.set_setting(ID, k, if next { "true" } else { "false" });
                say(
                    h,
                    format!("{} • {}", MENU[i], if next { "An" } else { "Aus" }),
                );
            }
            3 => self.start_macro(h, 1),
            4 => {
                let next = match h.camera_type() {
                    CameraType::FirstPerson => CameraType::ThirdPersonBack,
                    CameraType::ThirdPersonBack => CameraType::ThirdPersonFront,
                    _ => CameraType::FirstPerson,
                };
                h.set_camera_type(next);
            }
            5 => {
                let k = (self.state().form + 1) % 6;
                let r = num(h, "radius", 4.) as i32;
                self.form(h, k, r);
            }
            8 => {
                let old = h.hud_mode();
                if self.state().photo.is_none() {
                    self.state().photo = Some((5, old));
                    h.set_hud_mode(HudMode::AllHidden);
                }
            }
            9..=12 => self.start_macro(h, i - 7),
            13 => self.palette(h),
            14 | 15 => {
                if let Some(p) = aim(h) {
                    self.state().pivot = Some((p, if i == 14 { 0 } else { 2 }));
                    say(h, format!("{} • {}", MENU[i], fmt(p)));
                }
            }
            6 => {
                let start = {
                    let mut s = self.state();
                    s.seconds = 0.;
                    s.result.clear();
                    s.frames = if s.frames.is_some() {
                        None
                    } else {
                        Some(vec![])
                    };
                    s.frames.is_some()
                };
                say(
                    h,
                    if start {
                        "Benchmark • 15 Sekunden"
                    } else {
                        "Benchmark beendet"
                    },
                );
            }
            _ => {}
        }
    }
    fn form(&self, h: &mut dyn ClientHost, k: usize, r: i32) {
        let p = aim(h);
        if k != 0 && p.is_none() {
            return say(h, "Bitte einen Block anvisieren");
        }
        let points = shapes(k, r);
        let count = points.len();
        {
            let mut s = self.state();
            s.shape = points;
            s.origin = p;
            s.form = k;
            s.radius = r;
        }
        say(h, format!("{} • {count} Blöcke", SHAPES[k]));
    }
    fn run_step(&self, h: &mut dyn ClientHost) {
        let step = {
            let mut s = self.state();
            if s.wait > 0 {
                s.wait -= 1;
                return;
            }
            s.job.pop_front()
        };
        let Some(step) = step else { return };
        let (cmd, value) = step.split_once(' ').unwrap_or((&step, ""));
        match cmd {
            "info" => say(h, value),
            "chat" => {
                let _ = h.open_chat(value);
            }
            "warte" => self.state().wait = value.parse::<u32>().unwrap_or(1) - 1,
            "slot" => {
                let _ = h.select_hotbar_slot(value.parse::<u8>().unwrap_or(1) - 1);
            }
            "marker" => self.act(h, 1),
            "vision" => self.act(h, 2),
            "auswahl" => self.act(h, 0),
            "kamera" => self.act(h, 4),
            "hud" => self.act(h, 7),
            "form" => self.act(h, 5),
            _ => {}
        }
    }
}
#[mod_api::horizon_mod]
impl Hooks for Lizard {
    fn client_setup(&self, h: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        if h.on(ID) {
            h.set_window_title(Some("UnitedLizard Launcher"));
        }
    }
    fn render_frame_pre(&self, h: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        self.1.clear();
        if !h.on(ID) {
            return;
        }
        static ICON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !ICON.load(std::sync::atomic::Ordering::Relaxed) {
            // The first loading window can predate client setup. Reapply once when rendered.
            h.set_window_title(None);
            h.set_window_title(Some("UnitedLizard Launcher"));
            ICON.store(
                h.set_window_icon(include_bytes!("window.png")),
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        let mut s = self.state();
        if s.ui.retry
            && h.current_screen()
                .is_some_and(|screen| screen.id == "title")
        {
            s.ui.retry = false;
            s.ui.pending = "play".into();
        }
        if h.playing() {
            s.ui.retry = false;
            s.ui.connecting = 0;
        }
        if !s.ui.decks.loaded {
            s.ui.decks.load(h);
        }
        if let Some(w) = &mut s.wheel {
            if h.mod_screen() != Some(ID) {
                s.wheel = None;
                return;
            }
            if let Some(choice) = w.poll(h) {
                s.wheel = None;
                if let Choice::Edit(slot) = choice {
                    s.ui.wheel = slot;
                    s.ui.open(h, 12);
                } else {
                    let map = s.ui.decks.map();
                    if let Choice::Run(slot) = choice {
                        if (24..=28).contains(&map[slot]) {
                            s.ui.decks.active = map[slot] - 24;
                            s.wheel = Some(LiveWheel::start(String::new(), false));
                            return;
                        }
                    }
                    let command = if let Choice::Run(slot) = choice {
                        s.ui.decks.cmd(slot).to_owned()
                    } else {
                        String::new()
                    };
                    drop(s);
                    h.mod_screen_close(ID);
                    if let Choice::Run(slot) = choice {
                        if h.playing() {
                            let action = map[slot];
                            match action {
                                3 | 9..=12 | 16..=22 => {
                                    let i = match action {
                                        3 => 0,
                                        9..=12 => action - 8,
                                        _ => action - 11,
                                    };
                                    let mut s = self.state();
                                    if s.ui.saved.get(i).is_some_and(|e| !e.code.is_empty()) {
                                        s.ui.next = Some(i)
                                    } else {
                                        say(h, "Makroplatz ist leer")
                                    }
                                }
                                23 => {
                                    if command.starts_with('/')
                                        && command.len() > 1
                                        && !command.contains(['\n', '\r'])
                                    {
                                        if h.send_chat(&command).is_err() {
                                            say(h, "Befehl nicht gesendet");
                                        }
                                    } else {
                                        say(h, "Zuerst einen Befehl eintragen");
                                    }
                                }
                                29..=36 => {
                                    self.state().gesture = Some((action - 29, h.millis() as u64))
                                }
                                37..=39 | 41 => self.state().ui.open(
                                    h,
                                    match action {
                                        37 => 6,
                                        38 => 8,
                                        39 => 9,
                                        _ => 7,
                                    },
                                ),
                                40 => {
                                    h.open_inventory();
                                }
                                _ => self.act(h, action),
                            }
                        }
                    }
                }
            }
            return;
        }
        let request = std::mem::take(&mut s.wheel_requested);
        if h.playing()
            && !h.is_paused()
            && h.window_focused()
            && (h.consume_click(ID, "wheel") || request)
        {
            let key = h
                .mod_key(ID, "wheel")
                .map(|(key, _)| key)
                .unwrap_or_else(|| KEYS[0].1.into());
            let held = h.is_key_down(&key);
            if h.mod_screen_open(ID) {
                s.ui.pending.clear();
                s.ui.hits.clear();
                s.ui.reset_pause();
                s.wheel = Some(LiveWheel::start(key, held));
                return;
            }
        }
        if h.current_screen().is_none() && s.ui.pending.is_empty() {
            s.ui.reset_pause();
        }
        if s.ui.pending.is_empty() {
            return;
        }
        let mut u = std::mem::take(&mut s.ui);
        let act = u.action(h, &mut s);
        s.ui = u;
        drop(s);
        if let Some(i) = act {
            self.act(h, i)
        }
    }
    fn server_list_row_decorations(
        &self,
        h: &dyn ClientHost,
        e: &mut ServerListRowDecorationsEvent<'_>,
    ) {
        if !h.on(ID) {
            return;
        }
        let [x, y, w, b] = e.rect;
        let home = e
            .address
            .trim()
            .trim_end_matches(":25565")
            .eq_ignore_ascii_case("UnitedLizard.net");
        if e.mouse.is_some() {
            e.draw.fill([x, y, w, b], 0x207655ff);
        }
        e.draw
            .fill([x, y, 2., b], if home { 0xff72dfbf } else { 0xff7655ff });
        if home && e.mouse.is_some() {
            e.tooltip.push(Text::literal("UnitedLizard • Heimatserver"));
        }
    }
    fn screen_render_pre(&self, h: &dyn ClientHost, e: &mut ScreenRenderPreEvent<'_>) -> Flow {
        if !h.on(ID) {
            return Flow::Continue;
        }
        let mut s = self.state();
        if e.screen.id != "title" {
            s.ui.home_list = false;
        }
        if e.screen.id != "disconnected" {
            s.ui.retry_button = None;
            if e.screen.id != "title" {
                s.ui.retry = false;
            }
        }
        if e.screen.id != "paused" {
            s.ui.stock_pause = false;
        }
        if !s.ui.active(h, e.screen.id) {
            return Flow::Continue;
        }
        let map = s.ui.decks.map();
        let icons = s.ui.decks.icons();
        let style = s.ui.decks.style();
        if let Some(w) = &mut s.wheel {
            w.draw(h, e.draw, e.screen.mouse, map, icons, &style);
        } else {
            s.ui.draw(h, e, map);
        }
        Flow::Cancel
    }
    fn screen_render_post(&self, h: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
        if !h.on(ID) {
            return;
        }
        let mut s = self.state();
        let [w, b] = e.draw.size();
        if e.screen.id == "disconnected" && b >= 180. {
            s.ui.connecting = 0;
            let r = [(w - 150.) * 0.5, b - 19., 150., 16.];
            s.ui.retry_button = Some(r);
            e.draw.fill(
                r,
                if s.ui.retry_hit(e.screen.mouse) {
                    0xff9167ed
                } else {
                    0xff5038a2
                },
            );
            e.draw.text_scaled(
                "Zu UnitedLizard.net",
                [r[0] + 22., b - 15.],
                0xffffffff,
                false,
                0.86,
            );
        } else if e.screen.id == "title" && s.ui.connecting > h.millis() as u64 {
            let x = (w - 154.) / 2.;
            e.draw.fill([x, b - 24., 154., 15.], 0xff241934);
            e.draw.text_scaled(
                "Verbinde mit UnitedLizard.net",
                [x + 6., b - 21.],
                0xffffffff,
                false,
                0.76,
            );
        }
    }
    fn screen_mouse_scrolled_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if !h.on(ID) || h.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut s = self.state();
        if let Some(w) = &mut s.wheel {
            w.scroll(e.scroll[1] as f32);
            return Flow::Cancel;
        }
        if s.ui.screen_scroll(e.scroll[1], e.modifiers) {
            return Flow::Cancel;
        }
        if s.ui.page == 0 && e.scroll[1] != 0. {
            s.ui.list = if e.scroll[1] < 0. { 7 } else { 0 };
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn screen_key_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if !h.on(ID) {
            return Flow::Continue;
        }
        let mut s = self.state();
        if e.screen.id == "paused" {
            if e.key == "key.keyboard.f8" {
                s.ui.stock_pause = !s.ui.stock_pause;
                s.ui.pending.clear();
                s.ui.hits.clear();
                return Flow::Cancel;
            }
            if s.ui.stock_pause {
                return Flow::Continue;
            }
            if e.key == "key.keyboard.escape" {
                s.ui.pending = s.ui.pause_escape().into();
            } else if e.key == "key.keyboard.escape" && s.ui.home_list {
                s.ui.pending = "closehome".into()
            } else if e.key == "key.keyboard.enter" {
                s.ui.pending = "resume".into();
            }
            return Flow::Cancel;
        }
        if let Some(w) = &mut s.wheel {
            if h.mod_screen() == Some(ID) {
                if e.key == "key.keyboard.tab" {
                    s.ui.decks.active = (s.ui.decks.active + 1) % 5;
                    s.wheel = Some(LiveWheel::start(String::new(), false));
                    return Flow::Cancel;
                }
                w.press(e.key);
                return Flow::Cancel;
            }
        }
        if !s.ui.active(h, e.screen.id) {
            return Flow::Continue;
        }
        if e.screen.id == "title" {
            if e.key == "key.keyboard.escape" && s.ui.home_list {
                s.ui.pending = "closehome".into()
            } else if e.key == "key.keyboard.enter" {
                s.ui.pending = "play".into()
            }
        } else {
            s.ui.press(h, e.key, e.modifiers)
        }
        Flow::Cancel
    }
    fn screen_char_typed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if !h.on(ID) || h.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut s = self.state();
        if s.wheel.is_some() {
            return Flow::Cancel;
        }
        if !s.ui.capture && !e.c.is_control() && e.modifiers & 2 == 0 {
            s.ui.insert(&e.c.to_string())
        }
        Flow::Cancel
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if !h.on(ID) {
            return Flow::Continue;
        }
        let mut s = self.state();
        if e.screen.id == "disconnected" && e.button == 0 && s.ui.retry_hit(e.screen.mouse) {
            s.ui.pending = "rejoin".into();
            return Flow::Cancel;
        }
        if !s.ui.active(h, e.screen.id) {
            return Flow::Continue;
        }
        if e.screen.id == "paused" {
            if e.button == 0 {
                s.ui.pending = s.ui.hit(e.screen.mouse);
            }
            return Flow::Cancel;
        }
        if let Some(w) = &mut s.wheel {
            w.click(e.screen.mouse, e.button);
            return Flow::Cancel;
        }
        if e.screen.id == "title" {
            if e.button == 0 {
                s.ui.pending = s.ui.hit(e.screen.mouse);
            }
            return Flow::Cancel;
        }
        s.ui.click(h, e.screen.mouse, e.button, e.modifiers);
        Flow::Cancel
    }
    fn screen_mouse_button_released_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if !h.on(ID) || !self.state().ui.active(h, e.screen.id) {
            return Flow::Continue;
        }
        let mut s = self.state();
        if s.wheel.is_none() && e.button==0 {
            if let Some((key, value)) = s.ui.finish_wind(e.screen.mouse[0]) {
                h.set_setting(ID, key, &value.to_string());
            } else {
                s.ui.release(e.screen.mouse);
            }
        }
        Flow::Cancel
    }
    fn input_key(&self, h: &mut dyn ClientHost, e: &mut InputKeyEvent<'_>) {
        if !h.on(ID) || !matches!(e.action, KeyAction::Press) {
            return;
        }
        if e.key == "key.keyboard.f9" {
            let mut s = self.state();
            s.ui.stop(h);
            s.job.clear();
            s.wait = 0;
            return;
        }
        if !h.playing() {
            return;
        }
        if h.key_mapping_matches(ID, "wheel", e.key, e.modifiers & 15) {
            self.state().wheel_requested = true;
            return;
        }
        if e.key == "key.keyboard.f8" && h.current_screen().is_none() {
            self.state().ui.pending = "p0".into();
            return;
        }
        let mut s = self.state();
        let u = &mut s.ui;
        if let Some(i) = u.saved.iter().position(|a| {
            a.event == 0 && a.key == e.key && a.mods == e.modifiers & 15 && !a.code.is_empty()
        }) {
            u.next = Some(i)
        }
    }
    fn key_mapping_pre(&self, h: &mut dyn ClientHost, e: &mut KeyMappingPreEvent<'_>) -> Flow {
        if !e.pressed || !h.on(ID) {
            return Flow::Continue;
        }
        let s = self.state();
        let m = h.modifiers().bits & 15;
        if s.ui.binds.iter().any(|b| {
            b.id == e.mapping
                && s.ui.saved.iter().any(|a| {
                    a.block && a.event == 0 && !a.code.is_empty() && a.mods == m && a.key == b.key
                })
        }) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn mouse_scrolling(&self, h: &mut dyn ClientHost, e: &mut MouseScrollingEvent) -> Flow {
        if !h.on(ID) || !h.playing() || e.accumulated[1] == 0 {
            return Flow::Continue;
        }
        let mods = h.modifiers().bits & 15;
        self.state().ui.play_scroll(e.accumulated[1], mods)
    }
    fn mouse_button_pre(&self, h: &mut dyn ClientHost, e: &mut MouseButtonPreEvent) -> Flow {
        if !h.on(ID) || !e.pressed || !h.playing() {
            return Flow::Continue;
        }
        if h.key_mapping_matches_mouse(ID, "wheel", e.button, e.modifiers & 15) {
            self.state().wheel_requested = true;
            return Flow::Cancel;
        }
        let k = format!(
            "key.mouse.{}",
            match e.button {
                0 => "left".into(),
                1 => "right".into(),
                2 => "middle".into(),
                _ => format!("{}", e.button + 1),
            }
        );
        let mut s = self.state();
        let u = &mut s.ui;
        if let Some(i) = u.saved.iter().position(|a| {
            a.event == 0 && a.key == k && a.mods == e.modifiers & 15 && !a.code.is_empty()
        }) {
            u.next = Some(i);
            if u.saved[i].block {
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }
    fn screenshot(&self, h: &mut dyn ClientHost, e: &mut ScreenshotEvent<'_>) -> Flow {
        if h.on(ID) {
            self.state().ui.shot(h, e.image)
        }
        Flow::Continue
    }
    fn client_packet(&self, h: &mut dyn ClientHost, e: &mut ClientPacketEvent<'_>) {
        if let Some(p) = &e.packet.custom_payload {
            if h.on(ID) {
                self.state().ui.receive(&p.channel, &p.data)
            }
        }
    }
    fn right_click_block(&self, host: HostSide<'_>, e: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Client(h) = host {
            if h.on(ID) && matches!(e.click.hand, Hand::Main) && e.click.stack.is_some() {
                let mut s = self.state();
                if let Some((p, i)) = s.pivot.filter(|_| s.ui.auto) {
                    let mut f = e.click.hit.face;
                    let a = e.click.pos;
                    let q = std::array::from_fn(|j| a[j] + f[j]);
                    let b = reflect(p, a, i);
                    f[i] *= -1;
                    if b != a && air(h, q) == Some(true) {
                        if let Some(face) = FACES.iter().position(|v| *v == f) {
                            s.ui.shadow =
                                Some((q, b, face as u8, 8, h.local_selected_slot().unwrap_or(99)))
                        }
                    }
                }
            }
        }
        Flow::Continue
    }
    fn register_entity_layers(&self, _: &RegistrationContext, e: &mut RegisterEntityLayersEvent<'_>) {
        self.1.install(e.layers);
    }
    fn render_player_pre(&self, h: &dyn ClientHost, e: &mut RenderPlayerPreEvent<'_>) -> Flow {
        let id = e.player.id;
        let outfit = if !h.on(ID) {
            None
        } else if e.who.local {
            Some(self.state().ui.equipped())
        } else {
            self.state().ui.wardrobe.remote(h, id)
        };
        let outfit = outfit.filter(|_| !h.entity(id).is_some_and(|v| v.is_invisible(h) == Some(true)));
        if outfit.is_some_and(|a| a.back != 0) {
            let _ = e.hidden.hide_named("cape");
        }
        let ticks = h.entity(id).and_then(|v| h.living(v))
            .and_then(|v| v.gliding_ticks(h)).unwrap_or(0);
        let motion = rig::spread(ticks, e.player.partial, e.player.walk_speed);
        self.1.update(id, outfit.map(|look| rig::Outfit { look, motion }));
        Flow::Continue
    }
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (k, v) in KEYS {
            r.register_key_mapping(
                KeyRegistration::new(k, v)
                    .label(&format!("key.unitedlizard.{k}"))
                    .context(KeyConflictContext::InGame),
            );
        }
        for (k, v) in FLAGS {
            let _ = r.register_setting(SettingSpec::toggle(k, format!("ul.{k}"), v));
        }
        for spec in wind_settings() {
            let _ = r.register_setting(spec);
        }
        for (k, min, max, d) in [
            ("target", 30., 240., 60.),
            ("radius", 1., 10., 4.),
            ("pose", 0., 4., 3.),
            ("fog", 0., 4., 3.),
            ("tint", 0., 3., 1.),
            ("scale", 65., 130., 100.),
        ] {
            let _ = r.register_setting(SettingSpec::range(k, format!("ul.{k}"), min, max, 1., d));
        }
    }
    fn register_client_commands(
        &self,
        _: &mut dyn ClientHost,
        e: &mut RegisterClientCommandsEvent<'_>,
    ) {
        e.commands.push(Command::new("ul [aktion:text]"));
    }
    fn command(&self, h: &mut dyn ClientHost, e: &mut CommandEvent<'_>) -> Flow {
        let mut w = e.command.split_whitespace();
        if w.next() != Some("ul") || !h.on(ID) {
            return Flow::Continue;
        }
        let cmd = w.next().unwrap_or("");
        match cmd {
            "menu" | "editor" | "build" | "social" | "wheel" => {
                self.state().ui.pending = match cmd {
                    "editor" => "p6",
                    "build" => "p7",
                    "social" => "p8",
                    "wheel" => "p12",
                    _ => "p0",
                }
                .into()
            }
            "a" | "b" => {
                if let Some(p) = aim(h) {
                    let mut s = self.state();
                    if cmd == "a" {
                        s.a = Some(p)
                    } else {
                        s.b = Some(p)
                    }
                    drop(s);
                    say(h, fmt(p));
                }
            }
            "foto" => self.act(h, 8),
            "mix" => {
                let v: Vec<_> = w
                    .map(|a| a.parse::<u8>().unwrap_or(0).min(9))
                    .take(9)
                    .collect();
                if !v.is_empty() {
                    let mut s = self.state();
                    s.weights = [0; 9];
                    s.weights[..v.len()].copy_from_slice(&v);
                    s.bag.clear();
                }
                self.palette(h);
            }
            "spiegel" => match w.next() {
                Some("x") => self.act(h, 14),
                Some("z") => self.act(h, 15),
                _ => self.state().pivot = None,
            },
            "rad" => {
                let a = w.next().and_then(|v| v.parse::<usize>().ok());
                let b = w.next().and_then(|v| v.parse::<usize>().ok());
                if let (Some(i @ 1..=8), Some(k @ 1..=16)) = (a, b) {
                    let mut m = self.state().ui.decks.map();
                    m[i - 1] = k - 1;
                    if h.data_files()
                        .write(&ConfigPath::new("rad.bin").unwrap(), &m.map(|x| x as u8))
                        .is_ok()
                    {
                        let mut st = self.state();
                        st.ui.decks.set_map(m);
                        st.ui.decks.save(h);
                        drop(st);
                        say(h, format!("Platz {i} • {}", MENU[k - 1]));
                    } else {
                        say(h, "Speichern fehlgeschlagen");
                    }
                } else {
                    for i in [0, 4, 8, 12] {
                        chat(
                            h,
                            (i..i + 4)
                                .map(|k| format!("{} {}", k + 1, MENU[k]))
                                .collect::<Vec<_>>()
                                .join(" | "),
                        );
                    }
                }
            }
            "reset" => {
                let mut s = self.state();
                s.a = None;
                s.b = None;
                s.mark = None;
                s.pivot = None;
                s.form = 0;
                s.origin = None;
                s.ui.stop(h);
                s.ui.auto = false;
                s.job.clear();
                s.shape.clear();
                s.frames = None;
                s.result.clear();
                s.bag.clear();
                s.weights = [0; 9];
                drop(s);
                say(h, "Auswahl, Marker und laufende Aktionen gelöscht");
            }
            "stop" => {
                self.state().ui.stop(h);
                self.state().job.clear();
                self.state().wait = 0;
                say(h, "Makro gestoppt");
            }
            "makro" | "start" => {
                if let Some(n) = w
                    .next()
                    .and_then(|x| x.parse::<usize>().ok())
                    .filter(|v| (1..=5).contains(v))
                {
                    if cmd == "start" {
                        self.start_macro(h, n);
                    } else {
                        let body = w.collect::<Vec<_>>().join(" ");
                        if script(&body).is_some()
                            && h.data_files()
                                .write(&macro_path(n), body.as_bytes())
                                .is_ok()
                        {
                            say(h, format!("Makro {n} gespeichert"));
                        } else {
                            chat(h, "Beispiel: /ul makro 1 slot 2; warte 10; info Bereit");
                        }
                    }
                } else {
                    chat(h, "Makroplatz 1 bis 5 wählen");
                }
            }
            "form" => {
                let k = w
                    .next()
                    .and_then(|x| x.parse().ok())
                    .unwrap_or(1usize)
                    .min(5);
                let r = w
                    .next()
                    .and_then(|x| x.parse().ok())
                    .unwrap_or(4i32)
                    .clamp(1, 10);
                self.form(h, k, r);
            }
            "profil" => {
                if let Some(n) = w
                    .next()
                    .and_then(|x| x.parse::<usize>().ok())
                    .filter(|v| (1..=5).contains(v))
                {
                    let (a, b, c) =
                        [(8, 5, 2), (10, 6, 1), (12, 8, 1), (16, 10, 0), (24, 12, 0)][n - 1];
                    let mut ok = true;
                    for (opt, v) in [
                        (ClientOption::RenderDistance, a),
                        (ClientOption::SimulationDistance, b),
                        (ClientOption::Particles, c),
                    ] {
                        ok &= h.set_client_option(opt, ClientOptionValue::Int(v)).is_ok();
                    }
                    say(
                        h,
                        if ok {
                            "Grafikprofil angewendet"
                        } else {
                            "Profil nur teilweise übernommen"
                        },
                    );
                } else {
                    chat(h, "1 FPS • 2 PvP • 3 Balanced • 4 Qualität • 5 Ultra");
                }
            }
            "we" => {
                let (a, b) = {
                    let s = self.state();
                    (s.a, s.b)
                };
                match w.next() {
                    Some("1") if a.is_some() => {
                        let [x, y, z] = a.unwrap();
                        let _ = h.open_chat(&format!("//pos1 {x},{y},{z}"));
                    }
                    Some("2") if b.is_some() => {
                        let [x, y, z] = b.unwrap();
                        let _ = h.open_chat(&format!("//pos2 {x},{y},{z}"));
                    }
                    _ => chat(
                        h,
                        "Zuerst Punkte A und B markieren, dann /ul we 1 oder /ul we 2",
                    ),
                }
            }
            "marker" => self.act(h, 1),
            "vision" => self.act(h, 2),
            "hud" => self.act(h, 7),
            "benchmark" => self.act(h, 6),
            _ => {
                chat(
                    h,
                    "UnitedLizard • Maustaste 4 halten, scrollen und loslassen",
                );
                chat(h, "/ul a | b | marker | form 1–5 4 | reset | we 1–2");
                chat(h, "/ul vision | hud | benchmark | profil 1–5 | foto");
                chat(h, "/ul rad | rad 1–8 1–16 | spiegel x/z/aus | mix 2 1 1");
                chat(
                    h,
                    "/ul makro 1 slot 2; warte 10; info Bereit • /ul start 1 • /ul stop",
                );
            }
        }
        Flow::Cancel
    }
    fn client_level_unload(&self, h: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        let mut old = std::mem::take(&mut *self.state());
        if let Some((_, mode)) = old.photo {
            h.set_hud_mode(mode);
        }
        old.ui.stop(h);
        old.perf.restore(h);
    }
    fn client_level_load(&self, h: &mut dyn ClientHost, _: &mut ClientLevelLoadEvent<'_>) {
        *self.state() = State::default();
        if h.on(ID) {
            {
                let mut s = self.state();
                s.ui.load(h);
                s.ui.binds = h.all_keybinds();
                s.ui.next = s.ui.saved.iter().position(|e| e.event == 1);
            }
            h.refresh_biome_colors();
        }
    }
    fn setting_changed(&self, h: &mut dyn ClientHost, e: &mut SettingChangedEvent<'_>) {
        if e.mod_id == ID && matches!(e.key, "tint" | "foliage" | "grasscolor") {
            h.refresh_biome_colors();
        }
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if !h.on(ID) {
            return;
        }
        let capture = {
            let mut s = self.state();
            s.photo.take()
        };
        if let Some((n, old)) = capture {
            if n == 0 {
                h.set_hud_mode(old);
            } else {
                if n == 3 {
                    let _ = h.request_screenshot();
                }
                self.state().photo = Some((n - 1, old));
            }
        }
        if !h.playing() || h.is_paused() {
            return;
        }
        {
            let mut s = self.state();
            s.tick = s.tick.wrapping_add(1);
        }
        for (i, (k, _)) in KEYS.iter().enumerate().skip(1) {
            if h.consume_click(ID, k) {
                match i {
                    1 => self.act(h, 2),
                    2 => self.act(h, 0),
                    3 => self.act(h, 1),
                    _ => self.start_macro(h, i - 3),
                }
            }
        }
        self.classic_tick(h);
        if h.playing() {
            let mut s = self.state();
            let look = s.ui.equipped();
            s.ui.wardrobe.tick(h, look);
            let kind = look.steps;
            if kind != 0 || s.steps.kind != 0 {
                s.steps.sample(player(h), h.local_is_on_ground(), kind);
            }
        }
        self.run_step(h);
        self.nature(h);
    }
    fn render_frame_post(&self, h: &mut dyn ClientHost, e: &mut RenderFramePostEvent) {
        if !h.on(ID) || !h.playing() {
            return;
        }
        let dt = e.elapsed.as_secs_f32();
        if dt <= 0. || !dt.is_finite() || h.is_paused() {
            return;
        }
        let mut s = self.state();
        if s.frames.is_some() {
            s.seconds += dt;
            let done = s.seconds >= 15.;
            let v = s.frames.as_mut().unwrap();
            v.push(dt);
            if v.len() > 50000 || done {
                let data = s.frames.take().unwrap();
                s.result = benchmark(data);
            }
        } else {
            s.frames_sec += 1;
            s.elapsed += dt;
            if s.elapsed >= 1.0 {
                let fps = s.frames_sec as f32 / s.elapsed;
                s.elapsed = 0.;
                s.frames_sec = 0;
                let mut perf = std::mem::take(&mut s.perf);
                drop(s);
                if flag(h, "auto") {
                    let target = num(h, "target", 60.) as f32;
                    perf.update(h, fps / target);
                } else {
                    perf.restore(h);
                }
                self.state().perf = perf;
            }
        }
    }
    fn render_gui_post(&self, h: &dyn ClientHost, e: &mut RenderGuiPostEvent<'_>) {
        if h.mod_screen() == Some(ID) || !h.on(ID) || !h.playing() {
            return;
        }
        let (a, b, mark, form, rad, result, bench) = {
            let s = self.state();
            (
                s.a,
                s.b,
                s.mark,
                s.form,
                s.radius,
                s.result.clone(),
                s.frames.is_some(),
            )
        };
        let d = &mut *e.draw;
        if !flag(h, "hud") {
            return;
        }
        let mut lines = Vec::new();
        if let Some(p) = a {
            lines.push(b.map_or_else(|| format!("A  {} • K für B", fmt(p)), |end| extent(p, end)));
        }
        if let (Some(p), Some(pos)) = (mark, player(h)) {
            let dist = (0..3)
                .map(|i| (pos[i] - p[i] as f64).powi(2))
                .sum::<f64>()
                .sqrt();
            lines.push(format!("Marker  {}  |  {dist:.1} m", fmt(p)));
        }
        if form > 0 {
            lines.push(format!("{} • Radius {rad}", SHAPES[form]));
        }
        if flag(h, "vision") && flag(h, "meter") {
            if let Some((dist, hit)) = h.view_hit() {
                lines.push(format!(
                    "{}  |  {dist:.1} m",
                    hit.block.id(h).trim_start_matches("minecraft:")
                ));
            }
        }
        if bench {
            lines.push("Benchmark läuft …".into());
        } else if !result.is_empty() {
            lines.push(result);
        }
        self.state().ui.overlays(h, d, &lines);
        self.state().ui.toast(h, d);
    }
    fn render_level_stage(&self, h: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
        if e.stage != RenderLevelStage::AfterLevel || !h.on(ID) {
            return;
        }
        let mut lines = vec![];
        let mut quads = vec![];
        let flies = flag(h, "fireflies");
        let leaves = flag(h, "nature");
        let target = if self.state().pivot.is_some() {
            aim(h)
        } else {
            None
        };
        let s = self.state();
        s.steps
            .draw(&mut quads, atelier::COLORS[s.ui.equipped().hue]);
        for p in s.ui.wardrobe.peers.values() {
            p.steps.draw(&mut quads, atelier::COLORS[p.look.hue]);
        }
        if s.ui.wire {
            for p in &s.ui.mesh {
                outline(&mut lines, *p, *p, 0xaa83e0ff)
            }
        }
        if let (Some((p, i)), Some(a)) = (s.pivot, target) {
            let q = reflect(p, a, i);
            outline(&mut lines, q, q, 0xff58c0ff);
        }
        if let Some(a) = s.a {
            outline(&mut lines, a, s.b.unwrap_or(a), ORANGE);
        }
        if let Some(p) = s.mark {
            outline(&mut lines, p, p, 0xff55ffbc);
            let [x, y, z] = p.map(|v| v as f64 + 0.5);
            line(&mut lines, [x, y, z], [x, y + 5., z], 0xff55ffbc);
        }
        if let Some(p) = s.origin {
            for offset in &s.shape {
                let a: [f64; 3] = std::array::from_fn(|i| p[i] as f64 + offset[i] as f64 + 0.5);
                let [x, y, z] = a;
                line(&mut lines, [x - 0.42, y, z], [x + 0.42, y, z], 0xccffb560);
                line(&mut lines, [x, y, z - 0.42], [x, y, z + 0.42], 0xccffb560);
            }
        }
        let t = s.tick as f64 + e.view.partial_tick as f64;
        if flies && s.night {
            for (i, p) in s.grass.iter().take(10).enumerate() {
                let a = t * 0.044 + i as f64;
                let x = p[0] as f64 + 0.5 + a.cos();
                let y = p[1] as f64 + 1.6 + 0.34 * a.sin();
                let z = p[2] as f64 + 0.5 + (a * 0.8).cos();
                if a.sin() > -0.35 {
                    line(&mut lines, [x, y, z], [x + 0.025, y + 0.02, z], 0xffffee88);
                }
            }
        }
        if leaves {
            for (i, p) in s.trees.iter().enumerate() {
                let [x, y, z] = p.map(|i| i as f64);
                let a = t * 0.08 + i as f64;
                let x = x + 0.5 + a.sin() * 0.55;
                let z = z + 0.5 + a.cos() * 0.31;
                let y = y - (t * 0.028 + i as f64 * 0.7) % 3.5;
                let r = 0.075 * a.cos();
                quads.push(WorldQuad::new(
                    [
                        [x - r, y, z],
                        [x, y + 0.055, z + 0.06],
                        [x + r, y, z],
                        [x, y - 0.055, z - 0.06],
                    ],
                    s.leaf_light.get(p).copied().unwrap_or(0xdd302710),
                    WorldDepth::Tested,
                ));
            }
        }
        drop(s);
        if !lines.is_empty() {
            let _ = e.draw.lines(&lines);
        }
        if !quads.is_empty() {
            let _ = e.draw.quads(&quads);
        }
    }
    fn biome_colors(&self, h: &dyn ClientHost, e: &mut BiomeColorsEvent<'_>) {
        if !h.on(ID) {
            return;
        }
        let (grass, leaf) = match num(h, "tint", 1.) {
            1 => (0x85b854, 0x68ab44),
            2 => (0xbdb05b, 0xe68b3d),
            3 => (0x9caead, 0x77999e),
            _ => return,
        };
        if flag(h, "grasscolor") {
            e.colors.grass = tint(e.colors.grass, grass);
        }
        if flag(h, "foliage") {
            e.colors.foliage = tint(e.colors.foliage, leaf);
        }
    }
    fn render_hand(&self, h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
        if !h.on(ID) || !flag(h, "motion") {
            return Flow::Continue;
        }
        let mode = num(h, "pose", 3.).min(4);
        let r = &mut e.render;
        r.scale *= num(h, "scale", 100.) as f32 / 100.;
        if let Some((id, start)) = self.state().gesture {
            let t = (h.millis() as u64).saturating_sub(start) as f32 / 1800.;
            if t < 1. {
                let f = (t * std::f32::consts::PI).sin();
                let swing = (t * std::f32::consts::TAU * (2. + (id % 4) as f32)).sin() * f;
                let side = if r.hand == Hand::Main { 1. } else { -1. };
                r.translation[1] +=
                    f * [0.22, 0.33, 0.12, 0.26, 0.05, 0.08, 0.11, 0.14][id] + swing * 0.06;
                r.translation[0] += side * swing * if id == 6 { 0.25 } else { 0.07 };
                r.rotation[id % 3] += swing * [36., 23., 44., 15., 12., 16., 25., 80.][id];
            }
        }

        if mode == 0 {
            return Flow::Continue;
        }
        let side = if r.hand == Hand::Main { 1. } else { -1. };
        let speed = [1.0, 1.12, 1.48, 1.08, 0.85][mode];
        let f = r.swing.clamp(0., 1.);
        let f = if speed >= 1.0 {
            (f * speed).min(1.0)
        } else {
            f.powf(1.0 / speed)
        };
        let t = (f * std::f32::consts::PI).sin();
        let name = h
            .local_held_item_translation_key(r.hand)
            .unwrap_or_default();
        let used = h.local_item_use().is_some();
        if name.ends_with("_sword") {
            r.translation[0] -= side * 0.07 * t;
            r.translation[1] += 0.04 * t;
            r.rotation[2] += side
                * match mode {
                    1 => -15. - 28. * t,
                    2 => -8. - 16. * t,
                    _ => -24. * t,
                };
        } else if name.ends_with("fishing_rod") {
            r.rotation[0] -= 24. * t;
            r.rotation[2] += side
                * if mode < 3 {
                    15. + 18. * t
                } else {
                    -8. + 30. * t
                };
        } else if name.ends_with("bow") {
            if used {
                r.translation[0] += side * 0.04;
                r.translation[1] -= 0.04;
            }
            r.rotation[2] += side
                * match (mode < 3, used) {
                    (true, true) => -24.,
                    (true, false) => -12.,
                    (false, true) => -12.,
                    _ => 5.,
                };
        } else if name.ends_with("shield") && used {
            r.rotation[2] -= side * if mode < 3 { 12. } else { 24. };
        }
        Flow::Continue
    }
    fn hurt_camera(&self, h: &dyn ClientHost, e: &mut HurtCameraEvent) -> Flow {
        if h.on(ID) && flag(h, "motion") {
            e.strength *= [1., 0.75, 0.15, 0.65, 0.45][num(h, "pose", 3.).min(4)];
        }
        Flow::Continue
    }
    fn render_fog(&self, h: &dyn ClientHost, e: &mut RenderFogEvent<'_>) {
        if !h.on(ID) || !flag(h, "vision") {
            return;
        }
        let f = &mut e.fog;
        if e.fog_type == FogType::Water && flag(h, "water") {
            f.environmental_end = f.environmental_end.max(72.);
            f.environmental_start = 12.;
        }
        if e.fog_type == FogType::Atmospheric {
            let end = match num(h, "fog", 3.) {
                1 => 48.,
                2 => 96.,
                3 => 192.,
                4 => 4096.,
                _ => return,
            };
            f.render_distance_start = end * 0.8;
            f.render_distance_end = end;
        }
    }
    fn render_weather(&self, h: &mut dyn ClientHost, _: &mut RenderWeatherEvent<'_>) -> Flow {
        weather(h)
    }
    fn tick_weather_effects(
        &self,
        h: &mut dyn ClientHost,
        _: &mut TickWeatherEffectsEvent<'_>,
    ) -> Flow {
        weather(h)
    }
}
fn weather(h: &dyn ClientHost) -> Flow {
    if h.on(ID) && flag(h, "vision") && flag(h, "weather") {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
fn tint(a: u32, b: u32) -> u32 {
    ((a & 0xfefefe) >> 1) + ((b & 0xfefefe) >> 1)
}
fn night_time(day: i64) -> bool {
    (13000..23000).contains(&day.rem_euclid(24000))
}

fn leaf_color(day: i64, sky: i32, block: i32) -> u32 {
    let time = day.rem_euclid(24000) as f32;
    let daylight = ((time - 6000.).abs().min(24000. - (time - 6000.).abs()) - 5500.) / 1800.;
    let sunlight = sky.clamp(0, 15) as f32 * (1. - 0.84 * daylight.clamp(0., 1.));
    let brightness = 0.09 + 0.91 * sunlight.max(block.clamp(0, 15) as f32) / 15.;
    let channel = |c: f32| (c * brightness).round() as u32;
    0xdd000000 | (channel(192.) << 16) | (channel(155.) << 8) | channel(66.)
}

impl Lizard {
    fn nature(&self, h: &dyn ClientHost) {
        let t = self.state().tick;
        if t % 2 != 0 {
            return;
        }
        let leaves = flag(h, "nature");
        let birds = flag(h, "audio");
        let wind = flag(h, "windsound");
        let flies = flag(h, "fireflies");
        let trees = leaves || birds || wind;
        if !(trees || flies) {
            return;
        }
        let Some(player) = h.local_player() else {
            return;
        };
        let Some(level) = player.level(h) else { return };
        let Some(pos) = player.entity().position(h) else {
            return;
        };
        let [x, y, z] = pos.map(|a| a.floor() as i32);
        let day = level.day_time(h).unwrap_or(t as i64);
        let night = night_time(day);
        self.state().night = night;
        let n = (t / 2).wrapping_mul(2654435761);
        for p in [
            [
                x + (n % 13) as i32 - 6,
                y + 2 + ((n >> 12) % 5) as i32,
                z + ((n >> 16) % 13) as i32 - 6,
            ],
            [
                x + ((n >> 4) % 9) as i32 - 4,
                y - 1,
                z + ((n >> 9) % 9) as i32 - 4,
            ],
        ] {
            let Some(key) = level.block(h, p) else {
                continue;
            };
            let name = key.id(h);
            let leaf = name.ends_with("_leaves");
            if (leaf && !trees) || (!leaf && !(flies && night && name == "minecraft:grass_block")) {
                continue;
            }
            let below = [p[0], p[1] + if leaf { -1 } else { 1 }, p[2]];
            if !level
                .block(h, below)
                .is_some_and(|k| k.id(h) == "minecraft:air")
            {
                continue;
            }
            let mut s = self.state();
            let q = if leaf { &mut s.trees } else { &mut s.grass };
            if !q.contains(&p) {
                q.push_back(p);
                if q.len() > 24 {
                    q.pop_front();
                }
            }
        }
        let tree = {
            let mut s = self.state();
            let near =
                |p: &Pos| p[0].abs_diff(x) < 10 && p[2].abs_diff(z) < 10 && p[1].abs_diff(y) < 9;
            s.trees.retain(near);
            s.grass.retain(near);
            if t % 20 == 0 {
                s.trees.pop_front();
                s.grass.pop_front();
            }
            s.trees.back().copied()
        };
        // Cache light under the canopy twice a second, outside the draw callback.
        if leaves && t % 10 == 0 {
            let sites = self.state().trees.clone();
            let colors = sites.into_iter().map(|p| {
                let below = [p[0], p[1] - 1, p[2]];
                let sky = level.brightness(h, LightLayer::Sky, below).unwrap_or(8);
                let block = level.brightness(h, LightLayer::Block, below).unwrap_or(0);
                (p, leaf_color(day, sky, block))
            }).collect();
            self.state().leaf_light = colors;
        }
        if t % 220 == 0 {
            if let Some(p) = tree {
                let name = if t % 440 == 0 && birds && !night {
                    "unitedlizard:bird"
                } else if wind {
                    "unitedlizard:wind"
                } else {
                    return;
                };
                let _ = h.play_local_sound(
                    &SoundPlay::at(name, SoundSource::Ambient, p.map(|v| v as f64 + 0.5))
                        .with_volume(0.35),
                    0,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wind_defaults_preserve_saved_values() {
        for (spec, default) in wind_settings().iter().zip([85., 70., 55., 65.]) {
            assert_eq!(spec.read(None), SettingValue::Range(default));
            for value in [0., 100., 125., 200.] {
                assert_eq!(spec.read(Some(&value.to_string())), SettingValue::Range(value));
            }
        }
    }

    #[test]
    fn weather_controls_preserve_saved_values() {
        for (spec, default) in wind_settings()[4..].iter().zip([30., 65.]) {
            assert_eq!(spec.read(None), SettingValue::Range(default));
            assert_eq!(spec.read(Some("105")), SettingValue::Range(default));
            for value in [0., 35., 100.] {
                assert_eq!(spec.read(Some(&value.to_string())), SettingValue::Range(value));
            }
        }
    }

    #[test]
    fn nature_day_cycle_and_light() {
        assert!(!night_time(12999));
        assert!(night_time(13000) && night_time(24000 + 18000));
        assert!(!night_time(23000) && !night_time(0));
        assert_eq!(leaf_color(6000, 15, 0), 0xddc09b42);
        assert!(leaf_color(6000, 15, 0) > leaf_color(18000, 15, 0));
        assert!(leaf_color(6000, 4, 0) < leaf_color(6000, 15, 0));
        assert!(leaf_color(18000, 0, 12) > leaf_color(18000, 0, 0));
        assert_eq!(leaf_color(23999, 15, 0), leaf_color(0, 15, 0));
    }

    #[test]
    fn placement() {
        assert_eq!(dims([-2, 6, 2], [5, 4, 0]), [8, 3, 3]);
        assert_eq!(dims([1; 3], [1; 3]), [1; 3]);
    }
    #[test]
    fn preview() {
        for r in 1..=10 {
            let shell = shapes(2, r);
            let dome = shapes(3, r);
            assert!(shell.contains(&[0, -r, 0]));
            assert!(dome.iter().all(|p| p[1] >= 0 && shell.contains(p)));
            assert!(shapes(4, r).iter().all(|p| p[2] == 0));
            assert!(shapes(5, r).iter().all(|p| p[0] == 0));
            assert!(shapes(1, r).iter().all(|p| p[1] == 0));
        }
    }
    #[test]
    fn macro_limits() {
        assert_eq!(script("slot 9; warte 4; info Hi").unwrap().len(), 3);
        for bad in [
            "slot 0",
            "slot 10",
            "warte 0",
            "warte 601",
            "",
            "auswahl;",
            "falsch",
        ] {
            assert!(script(bad).is_none());
        }
        assert!(script(&vec!["hud"; 25].join(";")).is_none());
    }
    #[test]
    fn stats() {
        assert!(benchmark(vec![0.01; 1500]).starts_with("100 FPS"));
        assert!(benchmark(vec![0.02, 0.12]).ends_with("ms: 1"));
    }
    #[test]
    fn solids() {
        let mut v = vec![];
        outline(&mut v, [0; 3], [2; 3], ORANGE);
        assert_eq!(v.len(), 12);
        assert_eq!(tint(0xffffff, 0x000000), 0x7f7f7f);
    }
}

const DEFAULT_MAP: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
fn reflect(p: Pos, mut q: Pos, axis: usize) -> Pos {
    q[axis] = 2 * p[axis] - q[axis];
    q
}
impl Lizard {
    fn palette(&self, h: &mut dyn ClientHost) {
        let Some(inv) = h.local_inventory() else {
            return;
        };
        let choice = {
            let mut s = self.state();
            let w = if s.weights == [0; 9] {
                [1; 9]
            } else {
                s.weights
            };
            if s.bag.is_empty() {
                for i in 0..9 {
                    if inv.get(i).is_some_and(Option::is_some) {
                        for _ in 0..w[i] {
                            s.bag.push(i as u8);
                        }
                    }
                }
            }
            let mut chosen = None;
            while !s.bag.is_empty() {
                s.seed = s.seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let i = (s.seed as usize) % s.bag.len();
                let k = s.bag.swap_remove(i);
                if inv.get(k as usize).is_some_and(Option::is_some) {
                    chosen = Some(k);
                    break;
                }
            }
            chosen
        };
        if let Some(k) = choice {
            let _ = h.select_hotbar_slot(k);
            say(h, format!("Palette • Platz {}", k + 1));
        } else {
            say(h, "Keine belegten Plätze in der Palette");
        }
    }
}
#[derive(Default, Clone)]
struct Performance {
    base: Option<(i32, u8)>,
    low: u8,
    high: u8,
}
impl Performance {
    fn direction(&mut self, ratio: f32) -> i32 {
        if ratio < 0.83 {
            self.high = 0;
            self.low += 1;
            if self.low == 5 {
                self.low = 0;
                return -2;
            }
        } else if ratio >= 0.96 {
            self.low = 0;
            self.high += 1;
            if self.high == 10 {
                self.high = 0;
                return 2;
            }
        } else {
            self.low = 0;
            self.high = 0;
        }
        0
    }
    fn apply(h: &mut dyn ClientHost, r: i32, p: u8) {
        let _ = h.set_client_option(ClientOption::RenderDistance, ClientOptionValue::Int(r));
        let _ = h.set_client_option(ClientOption::Particles, ClientOptionValue::Int(p as i32));
    }
    fn restore(&mut self, h: &mut dyn ClientHost) {
        if let Some((r, p)) = self.base.take() {
            Self::apply(h, r, p);
        }
        self.low = 0;
        self.high = 0;
    }
    fn update(&mut self, h: &mut dyn ClientHost, ratio: f32) {
        let delta = self.direction(ratio);
        if delta == 0 {
            return;
        }
        let g = h.graphics_options();
        if delta < 0 {
            self.base.get_or_insert((g.render_distance, g.particles));
            Self::apply(
                h,
                (g.render_distance - 2).max(6).min(g.render_distance),
                g.particles.max(1),
            );
        } else if let Some((r, p)) = self.base {
            let now = (g.render_distance + 2).min(r);
            Self::apply(h, now, if now == r { p } else { g.particles });
            if now == r {
                self.base = None;
            }
        }
    }
}
#[cfg(test)]
mod more {
    use super::*;
    #[test]
    fn axes() {
        assert_eq!(reflect([3, 5, 2], [5, 4, 6], 0), [1, 4, 6]);
        assert_eq!(reflect([3, 5, 2], [5, 4, 6], 2), [5, 4, -2]);
    }
    #[test]
    fn adaptive() {
        let mut p = Performance::default();
        for _ in 0..4 {
            assert_eq!(p.direction(0.82), 0);
        }
        assert_eq!(p.direction(0.82), -2);
        for _ in 0..9 {
            assert_eq!(p.direction(0.96), 0);
        }
        assert_eq!(p.direction(0.96), 2);
    }
}
const FACES: [Pos; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];
fn air(h: &dyn ClientHost, p: Pos) -> Option<bool> {
    Some(h.local_player()?.level(h)?.block(h, p)?.id(h) == "minecraft:air")
}
impl Lizard {
    fn classic_tick(&self, h: &mut dyn ClientHost) {
        let mut s = self.state();
        if s.ui.wire && s.tick % 4 == 0 {
            s.ui.mesh.clear();
            if let Some(c) = aim(h) {
                for x in -2..=2 {
                    for z in -2..=2 {
                        for y in -1..=1 {
                            let p = [c[0] + x, c[1] + y, c[2] + z];
                            if air(h, p) == Some(false) {
                                s.ui.mesh.push(p)
                            }
                        }
                    }
                }
            }
        }
        let u = &mut s.ui;
        if let Some((q, b, f, n, slot)) = u.shadow.take() {
            if u.auto && h.local_selected_slot() == Some(slot) {
                if air(h, q) == Some(false) {
                    let dest = std::array::from_fn(|i| b[i] + FACES[f as usize][i]);
                    if air(h, dest) == Some(true)
                        && air(h, b) == Some(false)
                        && player(h).is_some_and(|p| {
                            (0..3)
                                .map(|i| (b[i] as f64 + 0.5 - p[i]).powi(2))
                                .sum::<f64>()
                                <= 20.25
                        })
                    {
                        h.send_use_item_on(b, f, false);
                    }
                } else if n > 1 {
                    u.shadow = Some((q, b, f, n - 1, slot))
                }
            }
        }
        if u.saved.iter().any(|a| a.event == 2) {
            let low = h
                .local_player()
                .and_then(|p| h.living(p.entity()))
                .and_then(|p| p.health(h))
                .is_some_and(|v| v < 10.);
            if low && !u.low {
                u.next = u.saved.iter().position(|e| e.event == 2)
            }
            u.low = low;
        }
        if let Some(i) = u.next.take() {
            u.run(h, i, false, true)
        }
        if !u.vm.debug {
            u.advance(h)
        }
    }
}

#[derive(Default, Clone)]
struct Footwork {
    last: Option<([f64; 3], bool)>,
    distance: f64,
    flip: bool,
    kind: usize,
    marks: VecDeque<([f64; 3], f64, u8)>,
}
impl Footwork {
    fn sample(&mut self, position: Option<[f64; 3]>, ground: bool, kind: usize) {
        if kind != self.kind || position.is_none() {
            *self = Self::default();
            self.kind = kind;
        }
        if kind == 0 {
            return;
        }
        for m in &mut self.marks {
            m.2 += 1
        }
        self.marks.retain(|m| {
            m.2 < match kind {
                36 => 46,
                37 => 12,
                _ => 17,
            }
        });
        let Some(p) = position else { return };
        let Some((prev, down)) = self.last.replace((p, ground)) else {
            return;
        };
        let dx = p[0] - prev[0];
        let dz = p[2] - prev[2];
        let len = dx.hypot(dz);
        let dy = p[1] - prev[1];
        if len > 2. || dy.abs() > 1.5 {
            self.marks.clear();
            self.distance = 0.;
            return;
        }
        if kind == 38 {
            if down && !ground && dy > 0.08 {
                self.marks.push_back((prev, 0., 0))
            }
        } else if ground && down && len > 0.001 {
            self.distance += len;
            if self.distance >= 0.58 {
                self.distance = 0.;
                self.flip = !self.flip;
                let angle = dz.atan2(dx);
                let offset = if self.flip { 0.12 } else { -0.12 };
                self.marks.push_back((
                    [
                        p[0] - offset * angle.sin(),
                        p[1] + 0.022,
                        p[2] + offset * angle.cos(),
                    ],
                    angle,
                    0,
                ));
            }
        } else if !ground {
            self.distance = 0.
        }
        while self.marks.len() > 16 {
            self.marks.pop_front();
        }
    }
    fn draw(&self, q: &mut Vec<WorldQuad>, color: u32) {
        for &([x, y, z], a, age) in &self.marks {
            let t = age as f64;
            match self.kind {
                36 => {
                    let point = |u: f64, v: f64| {
                        [
                            x + u * a.cos() - v * a.sin(),
                            y,
                            z + v * a.cos() + u * a.sin(),
                        ]
                    };
                    let argb = (((46 - age) as u32 * 4) << 24) | color;
                    for (lo, hi) in [(-0.15, -0.05), (-0.016, 0.15)] {
                        let v = [
                            point(lo, -0.072),
                            point(lo, 0.072),
                            point(hi, 0.072),
                            point(hi, -0.072),
                        ];
                        q.push(WorldQuad::new(v, argb, WorldDepth::Tested));
                    }
                }
                37 | 38 => {
                    let jump = self.kind == 38;
                    let f = t / if jump { 17. } else { 12. };
                    for k in 0..if jump { 14 } else { 5 } {
                        let u = k as f64 * 2.4;
                        let r = if jump {
                            0.22 + f * 0.94
                        } else {
                            0.04 + f * 0.34
                        };
                        let px = x + u.sin() * r;
                        let pz = z + u.cos() * r;
                        let py = y
                            + 0.07
                            + if jump {
                                0.55 * (f * 3.14).sin()
                            } else {
                                f * 0.37
                            };
                        let size = if jump { 0.038 } else { 0.065 } * (1. - f * 0.72);
                        let argb = (((200. * (1. - f)) as u32) << 24)
                            | if jump { color } else { 0xbcab98 };
                        for (dx, dz) in [(size, 0.), (0., size)] {
                            let v = [
                                [px - dx, py - size, pz - dz],
                                [px + dx, py - size, pz + dz],
                                [px + dx, py + size, pz + dz],
                                [px - dx, py + size, pz - dz],
                            ];
                            q.push(WorldQuad::new(v, argb, WorldDepth::Tested));
                            q.push(WorldQuad::new(
                                [v[3], v[2], v[1], v[0]],
                                argb,
                                WorldDepth::Tested,
                            ));
                        }
                    }
                }
                _ => (),
            }
        }
    }
}
#[test]
fn steps_follow_motion() {
    let mut f = Footwork::default();
    let p = Some([0., 2., 0.]);
    for _ in 0..80 {
        f.sample(p, true, 36)
    }
    assert!(f.marks.is_empty());
    f.sample(Some([0.75, 2., 0.]), true, 36);
    assert_eq!(f.marks.len(), 1);
    f.sample(p, true, 38);
    f.sample(Some([0., 2.4, 0.]), false, 38);
    assert_eq!(f.marks.len(), 1);
    for _ in 0..18 {
        f.sample(p, true, 38)
    }
    assert!(f.marks.is_empty());
    f.sample(Some([1., 2., 0.]), true, 37);
    f.sample(Some([1.7, 2., 0.]), true, 37);
    let mut q = Vec::new();
    f.draw(&mut q, 0xffaa44);
    assert!(!q.is_empty());
    f.sample(None, false, 37);
    assert!(f.marks.is_empty());
}
