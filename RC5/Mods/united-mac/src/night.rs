use super::*;
pub(super) const VIOLET: u32 = 0xff7655ff;
const WARN: u32 = 0xffff526d;
const FG: u32 = 0xfff4f2ff;
const MUTE: u32 = 0xffb3acce;
const LILAC: u32 = 0xffb7a5ff;
const PANEL: u32 = 0xff14102b;
const FIELD: u32 = 0xff211c38;
const SEL: u32 = 0xff312954;
const LINE: u32 = 0xff282143;
const INK: u32 = 0xff0a091d;
const GREEN: u32 = 0xff72dfbf;
const MODULES: [(&str, &str, &str, usize, &str); 13] = [
    ("LizardKeys", "Tasten, Maus und Makros", "p1", 1, "terminal"),
    (
        "LizardWheel",
        "Schnellmenü und Belegung",
        "p12",
        1,
        "layers",
    ),
    (
        "LizardBuild",
        "Bauformen, Spiegeln und WorldEdit",
        "p7",
        2,
        "package",
    ),
    (
        "LizardVision",
        "Sichtweite, Filter und Fotomodus",
        "vision",
        3,
        "square",
    ),
    (
        "LizardTools",
        "HUD, Marker und Leistung",
        "hud",
        3,
        "wrench",
    ),
    (
        "LizardAnimations",
        "Hände und Bewegungen",
        "toggle:motion",
        3,
        "play",
    ),
    (
        "LizardAtmosphere",
        "Fallende Blätter",
        "toggle:nature",
        3,
        "layers",
    ),
    (
        "LizardFoliage",
        "Blattfärbung",
        "toggle:foliage",
        3,
        "puzzle",
    ),
    (
        "Drahtgitter",
        "Blockkanten am Fadenkreuz",
        "wire",
        2,
        "package",
    ),
    (
        "Freunde & Gruppen",
        "Post, Einladungen und Teamchat",
        "p8",
        4,
        "user-round",
    ),
    ("Galerie", "Screenshots und Fotos", "p9", 4, "folder-open"),
    ("Cosmetics", "Capes und Flügel", "p10", 4, "shield-check"),
    (
        "Minispiele",
        "Tic-Tac-Toe und Paare finden",
        "p11",
        4,
        "play",
    ),
];
impl Paint<'_> {
    pub(super) fn use_area(&mut self, r: Rect, a: impl Into<String>) -> bool {
        let r = self.rect(r);
        self.hits.push((r, a.into()));
        inside(r, self.mouse)
    }
    pub(super) fn label(&mut self, [x, y, w, h]: Rect, l: &str, z: f32, c: u32) {
        let n = self.d.text_width(l).max(1.);
        let z = z.min((w - 3.) / n);
        self.text(x + (w - n * z) / 2., y + (h - 8. * z) / 2., l, c, z)
    }
    pub(super) fn chip(&mut self, r: Rect, l: &str, a: impl Into<String>, bg: u32, c: u32) {
        let hot = self.use_area(r, a);
        if hot || bg != 0 {
            self.fill(r, if hot { 0xff503e89 } else { bg })
        }
        self.label(r, l, 0.77, c)
    }
    pub(super) fn icon(&mut self, x: f32, y: f32, s: f32, n: &str) {
        self.d.sprite(
            &format!("unitedlizard:{n}"),
            [0., 0., 48., 48.],
            self.rect([x, y, s, s]),
            None,
        );
    }
}
pub(super) fn short(k: &str) -> String {
    match k {
        WHEEL_UP => return "Rad ↑".into(),
        WHEEL_DOWN => return "Rad ↓".into(),
        "key.mouse.left" => return "M1".into(),
        "key.mouse.right" => return "M2".into(),
        "key.mouse.middle" => return "M3".into(),
        _ => {}
    }
    if k.is_empty() {
        return "–".into();
    }
    if let Some(num) = k.strip_prefix("key.keyboard.keypad.") {
        let label = match num {
            "add" => "+",
            "subtract" => "-",
            "multiply" => "*",
            "divide" => "/",
            "period" => ".",
            "enter" => "Ent",
            other => other,
        };
        return format!("N{label}");
    }
    k.replace("key.keyboard.", "")
        .replace("key.mouse.", "M")
        .to_uppercase()
}
impl Ui {
    pub(super) fn title(&self, p: &mut Paint<'_>) {
        let [w, b] = p.d.size();
        p.d.fill_gradient([0., 0., w, b], 0xff573746, 0xff121523);
        let sw = (513. * w / b).min(912.);
        let sh = sw * b / w;
        p.d.sprite(
            "unitedlizard:castle",
            [(912. - sw) / 2. + self.pan, (540. - sh) / 2., sw, sh],
            [0., 0., w, b],
            None,
        );
        p.d.fill_gradient([0., 0., w, b], 0x380d092a, 0x08090617);
        p.d.fill_gradient([0., b * 0.49, w, b * 0.51], 0x0107041d, 0xc0060618);
        let size = (w * 0.32).min(b * 0.47);
        if !p.d.sprite(
            "unitedlizard:logo",
            [0., 0., 512., 512.],
            [(w - size) / 2., b * 0.001, size, size],
            None,
        ) {
            p.label([140., 51., 200., 30.], "UnitedLizard", 2., FG)
        }
        if self.home_list {
            p.fill([111., 120., 258., 94.], 0xec131026);
            p.label([121., 126., 100., 14.], "SERVERLISTE", 0.9, FG);
            p.fill([121., 145., 238., 33.], 0xff30294c);
            p.fill([121., 145., 2., 33.], 0xff76e3bc);
            p.label([127., 148., 114., 12.], "UnitedLizard", 1., FG);
            p.label(
                [127., 162., 114., 10.],
                "UnitedLizard.net",
                0.82,
                0xffccbfff,
            );
            p.chip([264., 151., 88., 21.], "Verbinden", "play", VIOLET, FG);
            p.chip([121., 187., 80., 17.], "Zurück", "closehome", FIELD, FG);
            p.chip(
                [246., 187., 113., 17.],
                "Eigene Server",
                "otherlist",
                FIELD,
                FG,
            );
            return;
        }
        let hot = p.use_area([191., 125., 98., 23.], "play");
        p.fill([191., 128., 98., 22.], 0xff3d2696);
        p.fill(
            [191., 125., 98., 22.],
            if hot { 0xff947aff } else { VIOLET },
        );
        p.icon(209., 132., 8., "play");
        p.label([218., 125., 64., 22.], "Jetzt Spielen", 1., FG);
        p.fill([201., 154., 78., 14.], 0xce070519);
        p.label([208., 154., 70., 14.], "UnitedLizard.net", 0.67, FG);
        for i in 0..3 {
            p.fill(
                [206. + 2. * i as f32, 162. - i as f32, 1., 2. + i as f32],
                GREEN,
            )
        }
        for (i, (l, a, g)) in [
            ("Einzelspieler", "world", "package"),
            ("Mehrspieler", "multi", "user-round"),
            ("LizardWheel", "p12", "layers"),
            ("Optionen", "p14", "settings-2"),
            ("Spiel beenden", "quit", "log-out"),
            ("Freunde", "p8", "user-round"),
            ("Skin & Cosmetics", "p10", "shield-check"),
            ("Screenshots", "p9", "folder-open"),
            ("Mods", "p0", "puzzle"),
            ("Sprache", "language", "terminal"),
        ]
        .iter()
        .enumerate()
        {
            let left = i < 5;
            let y = 167. + (i % 5) as f32 * 15.5;
            let x = if left { 12. } else { 363. };
            let hot = p.use_area([x, y, 105., 15.], *a);
            if hot {
                p.fill([x, y, 105., 15.], 0x997655ff)
            }
            p.icon(if left { 16. } else { 454. }, y + 3., 9., g);
            p.text(
                if left {
                    29.
                } else {
                    450. - p.d.text_width(l) * 0.89
                },
                y + 4.,
                l,
                FG,
                0.89,
            )
        }
        p.text(13., 12., "UnitedLizard   /   NIGHT", FG, 0.78);
        p.chip([451., 8., 17., 17.], "", "p0", 0x6008041c, FG);
        p.icon(455., 12., 9., "puzzle");
        if self.join_failed {
            p.fill([121., 174., 238., 16.], INK);
            p.label(
                [121., 174., 238., 16.],
                "Beitritt nicht gestartet. Bitte erneut versuchen.",
                0.75,
                FG,
            );
        }
        p.text(14., 258., "Minecraft 26.4.1", MUTE, 0.68);
        p.text(391., 258., "UnitedLizard 1.1 RC5", MUTE, 0.68);
    }
    pub(super) fn header(&self, p: &mut Paint<'_>) {
        p.d.fill_gradient(p.rect([0., 0., 480., 270.]), 0xff08061a, 0xff130e29);
        for i in 0..42 {
            p.fill(
                [
                    ((i * 179 + 17) % 479) as f32,
                    ((i * i * 31 + 6) % 153) as f32,
                    0.6,
                    0.6,
                ],
                0x448979da,
            )
        }
        p.chip([17., 15., 16., 16.], "<", "back", PANEL, FG);
        p.text(
            39.,
            8.,
            if self.page == 0 {
                "UNITEDLIZARD    /    ÜBERSICHT"
            } else if self.page <= 6 {
                "UNITEDLIZARD    /    EINGABE"
            } else {
                "UNITEDLIZARD    /    MODULE"
            },
            LILAC,
            0.65,
        );
        p.text(
            39.,
            18.,
            if (1..=6).contains(&self.page) {
                "LizardKeys"
            } else {
                PANELS[self.page]
            },
            FG,
            1.63,
        );
        if self.page == 12 {
            p.text(314., 20., "Rad öffnen", MUTE, 0.73);
            p.chip(
                [365., 14., 98., 17.],
                if self.rebind_wheel {
                    "Taste drücken …"
                } else {
                    &self.wheel_key
                },
                "wheelkey",
                if self.rebind_wheel { VIOLET } else { FIELD },
                FG,
            );
            return;
        }
        p.text(367., 20., "Profil", MUTE, 0.7);
        p.chip(
            [395., 14., 68., 17.],
            &format!("Profil {}   v", self.profile + 1),
            "p5",
            PANEL,
            FG,
        );
        if !(1..=6).contains(&self.page) {
            return;
        }
        let mut x = 17.;
        for (i, t) in TABS.iter().enumerate() {
            let on = self.page == i + 1;
            let r = [x, 42., self_width(i), 17.];
            p.chip(r, t, format!("p{}", i + 1), 0, if on { FG } else { MUTE });
            if on {
                p.fill([x, 59., r[2], 1.], LILAC)
            }
            x += r[2] + 3.;
        }
        p.fill([17., 60., 446., 0.5], LINE)
    }
    pub(super) fn dashboard(&self, p: &mut Paint<'_>) {
        p.fill([17., 41., 88., 199.], PANEL);
        p.fill([112., 41., 351., 199.], PANEL);
        p.text(26., 54., "BEREICHE", MUTE, 0.64);
        for (i, l) in ["Alle Module", "Eingabe", "Bauen", "Darstellung", "Netzwerk"]
            .iter()
            .enumerate()
        {
            let y = 68. + 18. * i as f32;
            let r = [22., y, 78., 17.];
            let on = self.category == i;
            if p.use_area(r, format!("cat:{i}")) || on {
                p.fill(r, SEL)
            }
            if on {
                p.fill([22., y, 1., 17.], LILAC)
            }
            p.text(26., y + 5., l, FG, 0.67);
            p.text(
                91.,
                y + 5.,
                &MODULES
                    .iter()
                    .filter(|v| i == 0 || v.3 == i)
                    .count()
                    .to_string(),
                MUTE,
                0.6,
            );
        }
        p.chip([22., 160., 78., 15.], "Bauvorschau", "p15", FIELD, FG);
        p.chip([22., 179., 78., 15.], "Einstellungen", "p14", FIELD, FG);
        p.chip([22., 198., 78., 15.], "Foto", "foto", FIELD, FG);
        p.chip(
            [22., 217., 78., 15.],
            "Einstellungen",
            "settings",
            FIELD,
            FG,
        );
        p.text(121., 53., "Module verwalten", MUTE, 0.92);
        p.chip(
            [344., 47., 111., 17.],
            if self.focus == 3 && self.argument.is_empty() {
                "|"
            } else if self.argument.is_empty() {
                "Module durchsuchen ..."
            } else {
                &self.argument
            },
            "arg",
            FIELD,
            if self.focus == 3 { FG } else { MUTE },
        );
        let filter = self.argument.to_lowercase();
        let rows: Vec<_> = MODULES
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                (self.category == 0 || self.category == r.3)
                    && format!("{} {}", r.0, r.1).to_lowercase().contains(&filter)
            })
            .collect();
        let off = if rows.len() > 7 { self.list.min(7) } else { 0 };
        if rows.len() > 7 {
            p.chip([287., 48., 20., 15.], "<", "first", FIELD, MUTE);
            p.chip([311., 48., 20., 15.], ">", "more", FIELD, MUTE)
        }
        if rows.is_empty() {
            p.text(123., 87., "Keine passenden Module", MUTE, 0.88)
        }
        for (j, (i, (name, desc, act, _, icon))) in rows.iter().skip(off).take(7).enumerate() {
            let y = 68. + 24. * j as f32;
            p.text(123., y + 8., &format!("{:02}", i + 1), MUTE, 0.63);
            p.icon(141., y + 7., 10., icon);
            p.text(158., y + 4., name, FG, 0.85);
            p.text(158., y + 14., desc, MUTE, 0.64);
            let state = match *i {
                3..=7 => Some(self.enabled[i - 3]),
                8 => Some(self.wire),
                _ => None,
            };
            if let Some(on) = state {
                p.chip(
                    [364., y + 5., 29., 14.],
                    if on { "An" } else { "Aus" },
                    *act,
                    FIELD,
                    if on { GREEN } else { MUTE },
                )
            } else {
                p.label([359., y + 5., 33., 14.], "Bereit", 0.63, GREEN)
            }
            p.chip(
                [398., y + 5., 56., 14.],
                if *i == 0 {
                    "Editor >"
                } else if state.is_some() {
                    "Optionen >"
                } else {
                    "Öffnen >"
                },
                if *i == 4 {
                    "p13"
                } else if matches!(*i, 6 | 7) {
                    "natureprefs"
                } else if state.is_some() {
                    "p14"
                } else {
                    *act
                },
                FIELD,
                FG,
            );
            p.fill([120., y + 23., 334., 0.55], LINE);
        }
    }
    fn cap(&self, p: &mut Paint<'_>, k: &str, r: Rect) {
        let code = key(k, !self.us);
        let count = self
            .entries
            .iter()
            .filter(|e| e.key == code && e.mods == self.mods)
            .count();
        let b = self
            .binds
            .iter()
            .find(|b| b.key == code && b.modifiers == self.mods);
        let conflict = count
            + self
                .binds
                .iter()
                .filter(|b| b.key == code && b.modifiers == self.mods)
                .count()
            > 1;
        let bg = if matches!(k, "Esc" | "F8" | "F9") {
            0xff211b38
        } else if count > 0 {
            VIOLET
        } else if let Some(b) = b {
            if b.owner.is_empty() || b.owner == "minecraft" {
                0xff51496e
            } else {
                0xff204942
            }
        } else {
            0xff302954
        };
        let selected =
            self.entries[self.index].key == code && self.mods == self.entries[self.index].mods;
        let [x, y, w, h] = r;
        if conflict || selected {
            p.fill(
                [x - 0.6, y - 0.6, w + 1.2, h + 1.2],
                if conflict { WARN } else { FG },
            )
        }
        let label = self.cap_label(k);
        let action = format!("key:{code}");
        let lip_w = (w + 1.6) * 0.2;
        let lip = [x - lip_w, y, lip_w, (h - 2.) * 0.5];
        let iso = !self.us && k == "Enter";
        let mut hot = p.use_area(r, action.clone());
        if iso {
            hot |= p.use_area(lip, action);
            if conflict || selected {
                p.fill(
                    [lip[0] - 0.6, y - 0.6, lip_w + 0.6, lip[3] + 1.2],
                    if conflict { WARN } else { FG },
                );
            }
        }
        let depth = self.keyview.travel(&code);
        let pressed = depth > 0.;
        let fill = if pressed {
            GREEN
        } else if hot {
            0xff503e89
        } else {
            bg
        };
        let mut draw = |rect: Rect| {
            let [x, y, w, h] = rect;
            if pressed {
                p.fill(rect, INK);
            }
            let face = [x, y + depth, w, h - depth];
            p.fill(face, fill);
            face
        };
        if iso {
            draw(lip);
        }
        let face = draw(r);
        p.label(face, label, 0.77, if pressed { INK } else { FG });
    }
    fn assignments(&self, code: &str) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.key == code && e.mods == self.mods)
            .map(|e| format!("Makro · {}", e.name))
            .chain(
                self.binds
                    .iter()
                    .filter(|b| b.key == code && b.modifiers == self.mods)
                    .map(|b| {
                        let owner = if b.owner.is_empty() {
                            "Minecraft"
                        } else {
                            &b.owner
                        };
                        format!(
                            "{} · {}",
                            owner,
                            if b.label.is_empty() { &b.id } else { &b.label }
                        )
                    }),
            )
            .collect()
    }
    fn mouse_panel(&self, p: &mut Paint<'_>) {
        for r in [
            [76., 94., 62., 91.],
            [69., 100., 76., 79.],
            [64., 109., 86., 61.],
        ] {
            p.fill(r, 0xff544679);
        }
        p.fill([68., 99., 78., 53.], INK);
        p.fill([47., 116., 21., 45.], INK);
        p.label([74., 156., 66., 20.], "LizardKeys", 0.76, LILAC);
        for (i, (k, name, r)) in [
            ("M1", "Linke Taste", [70., 101., 27., 48.]),
            ("M2", "Rechte Taste", [117., 101., 27., 48.]),
            ("M3", "Rad drücken", [99., 117., 16., 16.]),
            ("M4", "Seitentaste 1", [49., 140., 17., 19.]),
            ("M5", "Seitentaste 2", [49., 118., 17., 19.]),
            ("WheelUp", "Rad hoch", [99., 101., 16., 14.]),
            ("WheelDown", "Rad runter", [99., 135., 16., 14.]),
        ]
        .into_iter()
        .enumerate()
        {
            self.cap(p, k, r);
            let code = key(k, !self.us);
            let y = 94. + 13. * i as f32;
            let rect = [173., y, 282., 12.];
            let hot = p.use_area(rect, format!("key:{code}"));
            let names = self.assignments(&code);
            p.fill(rect, if hot { SEL } else { FIELD });
            p.label([174., y, 32., 12.], &short(&code), 0.73, LILAC);
            p.text(212., y + 3., name, FG, 0.72);
            let title = match names.len() {
                0 => "Frei".into(),
                1 => names[0].clone(),
                n => format!("Konflikt · {n} Belegungen"),
            };
            p.label(
                [295., y, 158., 12.],
                &title,
                0.72,
                if names.len() > 1 { WARN } else { MUTE },
            );
        }
    }
    fn key_tooltip(&self, p: &mut Paint<'_>) {
        let v = &self.keyview;
        if v.hover.is_empty()
            || v.now.saturating_sub(v.since) < 300
            || self.drag.is_some()
            || self.capture
        {
            return;
        }
        let mut names = self.assignments(&v.hover);
        let conflict = names.len() > 1;
        if names.is_empty() {
            names.push("Frei".into());
        }
        if names.len() > 4 {
            let n = names.len() - 3;
            names.truncate(3);
            names.push(format!("+ {n} weitere"));
        }
        let h = 17. + 11. * names.len() as f32;
        let x = ((p.mouse[0] - p.origin[0]) / p.x + 5.).clamp(4., 314.);
        let y = (p.mouse[1] - p.origin[1]) / p.y;
        let y = if y > h + 18. { y - h - 15. } else { y + 15. };
        let c = if conflict { WARN } else { LILAC };
        p.fill([x - 0.7, y - 0.7, 163.4, h + 1.4], c);
        p.fill([x, y, 162., h], INK);
        let mut title = String::new();
        for (bit, label) in [(2, "Strg"), (1, "Shift"), (4, "Alt"), (8, "Win")] {
            if self.mods & bit != 0 {
                title.push_str(label);
                title.push_str(" + ");
            }
        }
        title.push_str(&self.key_label(&v.hover));
        if conflict {
            title.push_str(" · Konflikt");
        }
        p.label([x + 3., y, 156., 15.], &title, 0.82, c);
        for (i, n) in names.iter().enumerate() {
            p.label([x + 3., y + 14. + 11. * i as f32, 156., 11.], n, 0.74, FG);
        }
    }
    fn cap_label<'a>(&self, k: &'a str) -> &'a str {
        match (k, self.us) {
            ("Up" | "WheelUp", _) => "↑",
            ("Down" | "WheelDown", _) => "↓",
            ("Left", _) => "←",
            ("Right", _) => "→",
            ("Print", false) => "Druck",
            ("Print", true) => "Prt",
            ("Scroll", false) => "Roll",
            ("Scroll", true) => "Scr",
            ("Ins", false) => "Einfg",
            ("Del", false) => "Entf",
            ("Home", false) => "Pos1",
            ("End", false) => "Ende",
            ("PgUp", false) => "Bild↑",
            ("PgDn", false) => "Bild↓",
            ("Ctrl" | "RCtrl", false) => "Strg",
            ("RCtrl", true) => "Ctrl",
            ("RWin", _) => "Win",
            ("RSh", _) => "Shift",
            ("AltGr", true) => "Alt",
            ("NEnt", _) => "Enter",
            ("N.", false) => ",",
            ("N.", true) => ".",
            ("N+", _) => "+",
            _ if k.len() == 2 && k.starts_with('N') => &k[1..],
            ("^", true) => "`",
            ("ß", true) => "-",
            ("´", true) => "=",
            ("Ü", true) => "[",
            ("+", true) => "]",
            ("Ö", true) => ";",
            ("Ä", true) => "'",
            ("#", true) => "\\",
            ("-_", true) => "/",
            ("-_", _) => "-",
            ("Space", false) => "Leer",
            ("minus", _) => "-",
            _ => k,
        }
    }
    fn key_label(&self, code: &str) -> String {
        if !code.starts_with("key.keyboard.") {
            return short(code);
        }
        let mut label = None;
        keyboard_layout(self.us, 0, |k, _| {
            if label.is_none() && key(k, !self.us) == code {
                label = Some(if k.starts_with('N') && k != "Num" {
                    format!("Num {}", self.cap_label(k))
                } else {
                    self.cap_label(k).to_owned()
                });
            }
        });
        label.unwrap_or_else(|| short(code))
    }
    pub(super) fn keyboard(&self, p: &mut Paint<'_>) {
        p.fill([17., 68., 446., 134.], PANEL);
        p.chip(
            [25., 75., 42., 14.],
            if self.us { "ANSI US" } else { "ISO DE" },
            "layout",
            FIELD,
            FG,
        );
        for (i, (l, bit)) in [("Strg", 2), ("Alt", 4), ("Shift", 1), ("Win", 8)]
            .iter()
            .enumerate()
        {
            p.chip(
                [70. + 26. * i as f32, 75., 24., 14.],
                l,
                format!("mod:{bit}"),
                if self.mods & bit > 0 { VIOLET } else { FIELD },
                FG,
            )
        }
        p.chip([177., 75., 38., 14.], "Test", "p4", FIELD, FG);
        for (i, l) in SIZES.iter().enumerate() {
            p.chip(
                [218. + i as f32 * 24., 75., 22., 14.],
                l,
                format!("keysize:{i}"),
                if self.keyview.size == i && !self.keyview.mouse {
                    VIOLET
                } else {
                    FIELD
                },
                FG,
            );
        }
        p.chip(
            [339., 75., 39., 14.],
            if self.keyview.mouse { "Tasten" } else { "Maus" },
            "keymouse",
            SEL,
            FG,
        );
        if self.keyview.mouse {
            self.mouse_panel(p);
        } else {
            for i in 0..5 {
                self.cap(
                    p,
                    &format!("M{}", i + 1),
                    [381. + 15.2 * i as f32, 75., 13.4, 14.],
                );
            }
            keyboard_layout(self.us, self.keyview.size, |k, r| self.cap(p, k, r));
        }
        let mut x = 25.;
        for (l, c) in [
            ("Frei", 0xff302954),
            ("Makro", VIOLET),
            ("Minecraft", 0xff51496e),
            ("Mod", 0xff267567),
            ("Konflikt", WARN),
            ("Gedrückt", GREEN),
            ("Reserviert", 0xff473e5d),
        ] {
            p.fill([x, 191., 4., 4.], c);
            p.text(x + 7., 190., l, MUTE, 0.64);
            x += p.d.text_width(l) * 0.64 + 15.
        }
        let e = &self.entries[self.index];
        p.fill([17., 206., 446., 30.], PANEL);
        p.chip(
            [25., 212., 26., 18.],
            &self.key_label(&e.key),
            "capture",
            VIOLET,
            FG,
        );
        p.text(
            58.,
            211.,
            &e.name.chars().take(32).collect::<String>(),
            FG,
            0.82,
        );
        p.text(58., 222., "Taste anklicken oder Makro ziehen", MUTE, 0.64);
        p.chip([218., 214., 51., 15.], "Speichern", "save", SEL, FG);
        p.chip([272., 214., 48., 15.], "Lösen", "unbind", FIELD, FG);
        p.chip([323., 214., 37., 15.], "Kopie", "copy", FIELD, FG);
        p.chip(
            [364., 214., 90., 15.],
            "Makro bearbeiten >",
            "p6",
            VIOLET,
            FG,
        );
        self.key_tooltip(p);
    }
}
fn self_width(i: usize) -> f32 {
    [39., 42., 44., 26., 34., 36.][i]
}
impl Ui {
    pub(super) fn editor(&mut self, p: &mut Paint<'_>) {
        let ent = &self.entries[self.index];
        p.fill([17., 68., 96., 172.], PANEL);
        p.fill([120., 68., 343., 172.], PANEL);
        if self.debug_panel {
            p.text(23., 76., "Debugger", FG, 0.96);
            p.label([20., 90., 90., 15.], "Simulation", 0.76, GREEN);
            p.chip([21., 107., 42., 14.], "Schritt", "simstep", FIELD, FG);
            p.chip([65., 107., 43., 14.], "Testlauf", "simrun", VIOLET, FG);
            p.label(
                [20., 124., 90., 14.],
                &format!("Zeile {}", self.sim_line.unwrap_or(1)),
                0.76,
                LILAC,
            );
            p.label([20., 140., 90., 15.], &self.trace, 0.75, FG);
            p.label([20., 160., 90., 15.], "HEALTH  8   SLOT  2", 0.75, GREEN);
            if let Some((_, vm)) = &self.simulation {
                p.label([20., 180., 90., 21.], &vm.inspect(), 0.74, LILAC);
            }
            p.label([20., 217., 90., 15.], "Keine Spielaktionen", 0.69, MUTE);
        } else {
            p.text(24., 76., "Meine Makros", FG, 0.87);
            let items: Vec<_> = self
                .entries
                .iter()
                .enumerate()
                .filter(|(i, e)| *i == self.index || !e.code.is_empty() || !e.key.is_empty())
                .collect();
            let stride = (127. / items.len().max(1) as f32).min(18.);
            for (j, (i, e)) in items.iter().enumerate() {
                let y = 89. + j as f32 * stride;
                let r = [22., y, 86., stride - 0.7];
                let hot = p.use_area(r, format!("entry:{i}"));
                if *i == self.index || hot {
                    p.fill(r, SEL);
                    p.fill([22., y, 1., stride - 0.7], LILAC)
                }
                p.label([23., y, 63., stride], &e.name, 0.74, FG);
                p.label([86., y, 21., stride], &short(&e.key), 0.63, MUTE);
            }
            p.chip([21., 220., 88., 15.], "+ Neues Makro", "new", 0, LILAC);
        }
        self.text_mouse.compact(
            p,
            [128., 75., 118., 15.],
            2,
            &ent.name,
            "",
            if self.focus == 2 { SEL } else { INK },
            FG,
            (self.focus == 2).then_some(&self.net_input),
        );
        p.chip(
            [249., 75., 57., 15.],
            EVENTS[ent.event],
            "event",
            FIELD,
            MUTE,
        );
        p.chip(
            [310., 75., 62., 15.],
            &format!("Taste   {}", short(&ent.key)),
            "capture",
            FIELD,
            FG,
        );
        p.chip(
            [376., 75., 79., 15.],
            "Bindung entfernen",
            "unbind",
            FIELD,
            FG,
        );
        let cmds = if self.more_tools {
            [
                "SET", "KEYDOWN", "KEYUP", "LOOP", "ELSE", "ENDIF", "ECHO", "STOP",
            ]
        } else {
            ["LOG", "WAIT", "IF", "DO", "KEY", "XYZ", "SLOT", "CHAT"]
        };
        for (i, c) in cmds.iter().enumerate() {
            p.chip(
                [128. + i as f32 * 27., 95., 25., 13.],
                c,
                format!("cmd:{c}"),
                SEL,
                FG,
            )
        }
        p.chip(
            [344., 95., 17., 13.],
            if self.more_tools { "<" } else { ">" },
            "tools",
            FIELD,
            LILAC,
        );
        p.chip(
            [364., 95., 91., 13.],
            if ent.block {
                "Originaltaste blockiert"
            } else {
                "Durchlassen"
            },
            "block",
            FIELD,
            FG,
        );
        let area = [128., 113., 327., 86.];
        p.fill(area, INK);
        p.use_area(area, "code");
        let before = &ent.code[..self.cursor.min(ent.code.len())];
        let row = before.matches('\n').count();
        self.text_mouse.first_line = self.text_mouse.first_line.clamp(row.saturating_sub(7), row);
        let first = self.text_mouse.first_line;
        let col = before.rsplit('\n').next().unwrap().chars().count();
        if ent.code.is_empty() && self.focus != 1 {
            p.text(
                152.,
                121.,
                "Code eingeben oder oben einen Baustein wählen",
                MUTE,
                0.74,
            )
        }
        for (i, (line_start, line)) in ent
            .code
            .split('\n')
            .scan(0usize, |pos, line| {
                let start = *pos;
                *pos += line.len() + 1;
                Some((start, line))
            })
            .enumerate()
            .skip(first)
            .take(8)
        {
            let active = row == i && self.focus == 1;
            let y = 119. + (i - first) as f32 * 9.7;
            if self.debug_panel && self.sim_line == Some(i + 1) {
                p.fill([149., y - 1.6, 304., 9.5], 0xff423276)
            } else if active {
                p.fill([149., y - 1.6, 304., 9.5], 0xff161232)
            }
            p.label([129., y - 1., 19., 8.], &(i + 1).to_string(), 0.68, MUTE);
            let mut off = if active {
                let last = self
                    .text_mouse
                    .code_window
                    .filter(|(r, _)| *r == i)
                    .map_or(0, |(_, n)| n);
                last.clamp(col.saturating_sub(56), col)
            } else {
                0
            };
            let original = line;
            let mut line: String = line.chars().skip(off).take(59).collect();
            while !line.is_empty() && p.d.text_width(&line) * 0.8 > 299. {
                if active && col >= off + line.chars().count() {
                    line.remove(0);
                    off += 1;
                } else {
                    line.pop();
                }
            }
            if active {
                self.text_mouse.code_window = Some((i, off));
            }
            let start = line_start
                + original
                    .char_indices()
                    .nth(off)
                    .map_or(original.len(), |(i, _)| i);
            self.text_mouse.row(p, 1, 152., y + 3.2, 0.8, start, &line);
            if self.focus == 1 && self.code_anchor.is_some() {
                let sel = super::span(&ent.code, self.cursor, self.code_anchor);
                let a = sel.start.saturating_sub(start).min(line.len());
                let b = sel.end.saturating_sub(start).min(line.len());
                if a < b {
                    let x = 152. + p.d.text_width(&line[..a]) * 0.8;
                    let width = p.d.text_width(&line[a..b]) * 0.8;
                    p.fill([x, y - 1., width, 9.], 0xff503880);
                }
            }

            let mut x = 152.;
            let mut token = String::new();
            let mut color = LILAC;
            let mut var = false;
            let mut call = true;
            for (j, k) in line.chars().enumerate() {
                if k == '(' {
                    call = false
                }
                let new = if k == '%' || var {
                    GREEN
                } else if call {
                    LILAC
                } else if k.is_ascii_digit() {
                    0xffffba7b
                } else {
                    FG
                };
                if k == '%' {
                    var = !var
                }
                if new != color || active && j + off == col {
                    if !token.is_empty() {
                        p.text(x, y, &token, color, 0.8);
                        x += p.d.text_width(&token) * 0.8;
                        token.clear()
                    }
                    color = new;
                }
                if active && j + off == col {
                    p.fill([x, y - 1., 0.8, 8.], FG)
                }
                token.push(k)
            }
            if !token.is_empty() {
                p.text(x, y, &token, color, 0.8);
                x += p.d.text_width(&token) * 0.8
            }
            if active && col == off + line.chars().count() {
                p.fill([x, y - 1., 0.8, 8.], FG)
            }
        }
        let hint = if self.vm.debug && self.vm.running() {
            self.vm.inspect()
        } else if self.focus == 1 {
            let word = before
                .split(|c: char| !c.is_ascii_alphabetic())
                .next_back()
                .unwrap_or("")
                .to_ascii_uppercase();
            if word.is_empty() {
                "Strg+C   Kopieren    Strg+V   Einfügen    Strg+Z   Zurück".to_string()
            } else {
                format!(
                    "Tab   {}",
                    vm::COMMANDS
                        .iter()
                        .filter(|v| v.starts_with(&word))
                        .copied()
                        .collect::<Vec<_>>()
                        .join("    ")
                )
            }
        } else {
            String::new()
        };
        p.label([125., 234., 331., 12.], &hint, 0.7, LILAC);
        let ok = Vm::compile(&ent.code).is_ok();
        p.chip(
            [128., 201., 89., 12.],
            if ok {
                "Syntax korrekt"
            } else if ent.code.is_empty() {
                "Leeres Skript"
            } else {
                "Syntax prüfen"
            },
            "check",
            0,
            if ok { GREEN } else { 0xffffa28c },
        );
        p.chip([222., 201., 53., 12.], "NOTIFY", "cmd:NOTIFY", FIELD, MUTE);
        p.chip([324., 201., 41., 12.], "Import", "import", 0, MUTE);
        p.chip([367., 201., 41., 12.], "Export", "export", 0, MUTE);
        p.chip([410., 201., 45., 12.], "Verwerfen", "discard", 0, MUTE);
        for (x, w, l, a) in [
            (128., 35., "Löschen", "delete"),
            (165., 33., "Kopie", "copy"),
            (271., 35., "Zurück", "p1"),
            (308., 45., "Schritt", "step"),
            (355., 42., "Start", "run"),
            (399., 56., "Speichern", "save"),
        ] {
            p.chip(
                [x, 217., w, 14.],
                l,
                a,
                if a == "save" {
                    VIOLET
                } else if a == "delete" || a == "p1" {
                    0
                } else {
                    FIELD
                },
                if a == "delete" { 0xffffa28c } else { FG },
            )
        }
    }
}

impl Ui {
    pub(super) fn pause(&self, p: &mut Paint<'_>) {
        let [w, h] = p.d.size();
        let scale = (h / 270.).min(w / 330.);
        let width = w / scale;
        let height = h / scale;
        p.x = scale;
        p.y = scale;
        // The game has already drawn the world. Cover only the menu edge.
        p.d.fill_gradient([0., 0., w, h], 0x10070618, 0x64070618);
        let fade_width = (252. * scale).min(w);
        for i in 0..96 {
            let t = i as f32 / 96.;
            let a = (227. * (1. - t * t * (3. - 2. * t))) as u32;
            let x = (fade_width * t).round();
            let end = (fade_width * (i + 1) as f32 / 96.).round();
            if end > x {
                p.d.fill([x, 0., end - x, h], (a << 24) | 0x0b081b);
            }
        }
        let size = 86_f32.min(width * 0.21);
        p.d.sprite(
            "unitedlizard:logo",
            [0., 0., 512., 512.],
            [
                w - (size + 14.) * scale,
                h - (size + 10.) * scale,
                size * scale,
                size * scale,
            ],
            None,
        );
        p.origin = [0., 0.];
        p.text(16., 12., "UnitedLizard   /   NIGHT", FG, 0.78);
        let sub = self.pause_tab != 0;
        for (x, k, label) in [
            (16., "Esc", if sub { "Zurück" } else { "Fortsetzen" }),
            (78., "F8", "Standardmenü"),
        ] {
            p.chip(
                [x, height - 21., 18., 11.],
                k,
                if k == "F8" {
                    "stockpause"
                } else {
                    self.pause_escape()
                },
                0x9930274c,
                FG,
            );
            p.text(x + 21., height - 18., label, 0xffd9d3ef, 0.66);
        }
        // Keep hit rectangles and text under one transform during entry.
        p.origin = [-14. * self.fade.powi(3) * scale, (h - 270. * scale) * 0.5];
        let (heading, links) = match self.pause_tab {
            1 => (
                "Weitere",
                [
                    ("Zurück", "pausehome", "layers"),
                    ("Makroeditor", "frompause:6", "terminal"),
                    ("Einstellungen", "frompause:14", "settings-2"),
                    ("Bauwerkzeuge", "frompause:7", "wrench"),
                    ("Freunde & Gruppen", "frompause:8", "user-round"),
                ],
            ),
            2 => (
                "Optionen",
                [
                    ("Zurück", "pausehome", "layers"),
                    ("Einstellungen", "frompause:14", "settings-2"),
                    ("HUD anordnen", "frompause:13", "square"),
                    ("Tastenbelegung", "frompause:1", "terminal"),
                    ("Standardmenü", "stockpause", "wrench"),
                ],
            ),
            _ => (
                "Spielmenü",
                [
                    ("Netzwerkmenü", "frompause:8", "user-round"),
                    ("LizardMods", "frompause:0", "puzzle"),
                    ("Screenshots", "frompause:9", "folder-open"),
                    ("Optionen", "frompause:14", "settings-2"),
                    ("Weitere …", "pausemore", "layers"),
                ],
            ),
        };
        p.text(16., 51., heading, FG, 1.78);
        let leave = if self.local_world {
            "Speichern und beenden"
        } else {
            "Verbindung trennen"
        };
        let row_width = (p.d.text_width(leave) * 0.93 + 29.).max(126.).min(169.);
        p.fill([14., 174., row_width, 0.7], 0x66c6baff);
        for (i, (label, cmd, icon)) in links
            .into_iter()
            .chain([
                ("Zurück zum Spiel", "resume", "play"),
                (leave, "pauseleave", "log-out"),
            ])
            .enumerate()
        {
            let y = if i < 5 {
                76. + i as f32 * 19.
            } else {
                178. + (i - 5) as f32 * 19.
            };
            let r = [14., y, row_width, 18.];
            let hot = p.use_area(r, cmd);
            let shift = if hot { 3. } else { 0. };
            if hot {
                p.fill(r, 0x997655ff);
                p.fill([14., y, 1.6, 18.], 0xffc7b9ff);
            }
            p.icon(17. + shift, y + 4.5, 9., icon);
            let z = 0.93_f32.min((row_width - 25.) / p.d.text_width(label).max(1.));
            p.text(31. + shift, y + (18. - 8. * z) * 0.5, label, FG, z);
        }
    }
}

impl Ui {
    pub(super) fn wheel_editor(&mut self, p: &mut Paint<'_>, map: [usize; 8]) {
        let [cx, cy, diameter, _] = p.rect([113., 140., 182., 182.]);
        let ring = Ring {
            center: [cx, cy],
            radius: diameter / 2.,
        };
        self.editor_ring = Some(ring);
        ring.draw(
            p.d,
            map,
            self.decks.icons(),
            &self.decks.style(),
            Some(self.wheel),
            ring.sector(p.mouse, true),
        );
        for (i, label) in radial::DECK_NAMES.iter().enumerate() {
            p.chip(
                [16. + i as f32 * 39., 34., 37., 13.],
                label,
                format!("deck:{i}"),
                if self.decks.active == i {
                    VIOLET
                } else {
                    FIELD
                },
                FG,
            );
        }
        p.fill([216., 38., 0.6, 200.], LINE);
        for (i, l) in ["Aktionen", "Makros", "Räder", "Extras"].iter().enumerate() {
            p.chip(
                [225. + 60. * i as f32, 35., 58., 15.],
                l,
                format!("sheet:{i}"),
                if i == self.sheet { VIOLET } else { FIELD },
                FG,
            );
        }
        let ids = match self.sheet {
            0 => (0..16).collect::<Vec<_>>(),
            1 => vec![3, 9, 10, 11, 12, 16, 17, 18, 19, 20, 21, 22, 37],
            2 => (24..=36).collect(),
            _ => vec![37, 38, 39, 40, 41],
        };
        for (i, &id) in ids.iter().enumerate() {
            let name = if self.sheet == 1 && i < 12 {
                self.entries
                    .get(i)
                    .filter(|v| !v.name.is_empty())
                    .map(|v| v.name.as_str())
                    .unwrap_or(MENU[id])
            } else {
                MENU[id]
            };
            p.chip(
                [
                    225. + 120. * (i % 2) as f32,
                    54. + (i / 2) as f32 * 16.,
                    117.,
                    14.,
                ],
                name,
                format!("assign:{id}"),
                if map[self.wheel] == id { VIOLET } else { FIELD },
                FG,
            );
        }
        if self.sheet == 3 {
            p.text(226., 106., "Eigener Befehl für dieses Feld", LILAC, 0.75);
            let cmd = if self.focus == 3 {
                &self.argument
            } else {
                self.decks.cmd(self.wheel)
            };
            p.chip(
                [225., 118., 164., 17.],
                if cmd.is_empty() { "/home …" } else { cmd },
                "cmdfield",
                if self.focus == 3 { SEL } else { FIELD },
                FG,
            );
            p.chip([393., 118., 69., 17.], "Belegen", "bindcmd", VIOLET, FG);
            p.text(226., 144., "Farbe", MUTE, 0.76);
            for (i, c) in radial::ACCENTS.iter().enumerate() {
                p.chip(
                    [260. + 23. * i as f32, 140., 20., 15.],
                    "",
                    format!("accent:{i}"),
                    *c,
                    FG,
                );
            }
            p.chip(
                [380., 140., 82., 15.],
                "Rad zurücksetzen",
                "resetdeck",
                FIELD,
                FG,
            );
        }
        p.text(226., 185., "Symbol", MUTE, 0.75);
        for i in 0..20 {
            let x = 225. + (i % 12) as f32 * 19.8;
            let y = 196. + (i / 12) as f32 * 19.;
            p.chip(
                [x, y, 18., 17.],
                "",
                format!("symbol:{i}"),
                if self.decks.icons()[self.wheel] == i {
                    VIOLET
                } else {
                    FIELD
                },
                FG,
            );
            let r = p.rect([x + 3., y + 2., 12., 12.]);
            if i < 12 {
                p.icon(x + 4., y + 3., 10., SYMBOLS[i])
            } else if let Some(item) = self.decks.items[i - 12] {
                p.d.item(item, [r[0], r[1]], r[2]);
            } else {
                p.icon(x + 4., y + 3., 10., "package")
            }
        }
    }
}
