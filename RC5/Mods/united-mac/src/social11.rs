#[derive(Default, Clone)]
struct Network {
    friends: Vec<String>,
    online: Vec<String>,
    party: Vec<String>,
    servers: Vec<String>,
    rank: String,
    stats: String,
    summary: String,
    staff: bool,
    offset: usize,
    notice: String,
    time: u64,
}
fn names(s: &str) -> Vec<String> {
    s.split(',')
        .filter(|v| {
            !v.is_empty()
                && v.len() <= 32
                && v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
        .take(120)
        .map(String::from)
        .collect()
}
impl Network {
    fn accept(&mut self, s: &str) {
        let Some((kind, value)) = s.split_once(' ') else {
            return;
        };
        let short = || {
            value
                .chars()
                .filter(|c| !c.is_control())
                .take(72)
                .collect::<String>()
        };
        match kind {
            "friends" => self.friends = names(value),
            "online11" => self.online = names(value),
            "servers11" => self.servers = names(value),
            "party" => self.party = names(value),
            "rank" => self.rank = short(),
            "stats" => self.stats = short(),
            "info" => {
                self.summary = short();
                self.staff = value.starts_with("Team ");
            }
            "msg" | "alert31" | "invite" | "request" | "dm" | "duel" | "event" | "friend"
            | "match31" => {
                if !value.is_empty() && value != "Kein Event" {
                    self.notice = format!(
                        "{} • {}",
                        match kind {
                            "invite" => "Einladung",
                            "request" => "Anfrage",
                            "event" => "Event",
                            "duel" => "Duell",
                            _ => "Netzwerk",
                        },
                        short()
                    );
                    self.time = 0;
                }
            }
            _ => (),
        }
    }
}
impl Ui {
    fn social_panel(&self, p: &mut Paint<'_>, actions: &[(&str, &str)]) {
        let f = 0xff25203e;
        let n = &self.network;
        p.fill([15., 76., 105., 165.], 0xff18152b);
        for (i, l) in [
            "Freunde",
            "Community",
            "Projekte",
            "Mein Profil",
            "Server",
            "Team",
        ]
        .iter()
        .enumerate()
        {
            if i == 5 && !n.staff {
                continue;
            }
            p.chip(
                [19., 80. + i as f32 * 17., 97., 15.],
                l,
                format!("social:{i}"),
                if self.social == i { VIOLET } else { f },
                WHITE,
            );
        }
        p.chip([19., 190., 97., 15.], "Aktualisieren", "net:info", f, WHITE);
        p.label(
            [19., 208., 97., 14.],
            if self.online {
                "Bridge verbunden"
            } else {
                "Nicht verbunden"
            },
            0.72,
            ORANGE,
        );
        p.label(
            [19., 223., 97., 14.],
            &format!("Gruppe • {}", n.party.len()),
            0.75,
            WHITE,
        );
        p.label(
            [16., 35., 335., 15.],
            if n.summary.is_empty() {
                "Netzwerk • Name oder Nachricht eingeben"
            } else {
                &n.summary
            },
            0.82,
            ORANGE,
        );
        p.chip([380., 34., 39., 15.], "<", "logolder", f, WHITE);
        p.chip([423., 34., 39., 15.], ">", "lognewer", f, WHITE);
        let grid = |p: &mut Paint, i: usize, l: &str, a: String| {
            p.chip(
                [
                    126. + (i % 4) as f32 * 85.,
                    78. + (i / 4) as f32 * 19.,
                    82.,
                    16.,
                ],
                l,
                a,
                f,
                WHITE,
            )
        };
        match self.social {
            0..=2 => {
                for (i, (l, a)) in actions.iter().enumerate() {
                    grid(
                        p,
                        i,
                        l,
                        if *a == "game" {
                            "p11".to_string()
                        } else {
                            format!("net:{a}")
                        },
                    );
                }
            }
            3 => {
                p.label(
                    [127., 77., 334., 14.],
                    &format!("Rang  {}     •     {}", n.rank, n.stats),
                    0.8,
                    WHITE,
                );
                for (i, (l, a)) in [
                    ("Freundesprofil", "buddy"),
                    ("Privatsphäre", "privacy"),
                    ("Rangliste", "ranking32"),
                    ("Post", "mail"),
                    ("Status", "status32"),
                    ("Gruppe", "info"),
                    ("Karriere", "career"),
                    ("Freunde", "circle"),
                ]
                .iter()
                .enumerate()
                {
                    grid(p, i + 4, l, format!("net:{a}"))
                }
            }
            4 => {
                if n.servers.is_empty() {
                    p.label(
                        [126., 80., 337., 28.],
                        "Keine Proxy-Ziele freigegeben",
                        0.9,
                        ORANGE,
                    );
                }
                for (i, l) in n.servers.iter().enumerate() {
                    grid(p, i, l, format!("target:{i}"))
                }
                p.label(
                    [126., 118., 336., 14.],
                    "Ein Klick fordert den Serverwechsel an",
                    0.73,
                    ORANGE,
                );
            }
            _ => {
                for (i, (l, a)) in [
                    ("Übersicht", "info"),
                    ("Aufgabe vergeben", "assign"),
                    ("Event senden", "event"),
                    ("Meldung erledigen", "resolve"),
                ]
                .iter()
                .enumerate()
                {
                    grid(p, i, l, format!("net:{a}"))
                }
            }
        }
        if self.social == 0 {
            p.label([126., 137., 114., 12.], "Freunde • anklicken", 0.78, ORANGE);
            for (i, l) in n.friends.iter().skip(n.offset).take(5).enumerate() {
                p.chip(
                    [126., 151. + 14. * i as f32, 114., 13.],
                    &format!("{}  {}", if n.online.contains(l) { "●" } else { "–" }, l),
                    format!("buddyselect:{}", n.offset + i),
                    f,
                    if n.online.contains(l) {
                        0xff72dfbf
                    } else {
                        WHITE
                    },
                );
            }
            p.chip([126., 224., 55., 14.], "<", "fprev", f, WHITE);
            p.chip([184., 224., 56., 14.], ">", "fnext", f, WHITE);
        }
        let x = if self.social == 0 { 246. } else { 126. };
        p.fill([x, 137., 464. - x, 103.], 0xff151128);
        for (i, l) in self
            .log
            .iter()
            .rev()
            .skip(self.history_offset)
            .take(8)
            .enumerate()
        {
            p.label(
                [x + 3., 139. + i as f32 * 12., 457. - x, 12.],
                l,
                0.72,
                WHITE,
            );
        }
    }
}
#[test]
fn network_lists() {
    let mut n = Network::default();
    n.accept("servers11 pvp-1,abc,spam /cmd");
    assert_eq!(n.servers, ["pvp-1", "abc"]);
    n.accept("online11 San,Max");
    assert_eq!(n.online.len(), 2);
    n.accept("info Team · 4");
    assert!(n.staff);
}

impl Ui {
    pub fn toast(&mut self, h: &dyn ClientHost, d: &mut dyn DrawContext) {
        let n = &mut self.network;
        if n.notice.is_empty() {
            return;
        }
        let now = h.millis() as u64;
        if n.time == 0 {
            n.time = now
        }
        let age = now.saturating_sub(n.time);
        if age >= 4000 {
            n.notice.clear();
            return;
        }
        let [w, _] = d.size();
        let width = (w - 12.).min(208.);
        let x = (w - width) / 2.;
        let y = 6. - 24. * (1. - (age.min(4000 - age) as f32 / 160.).min(1.));
        d.fill([x, y, width, 18.], 0xf21a1530);
        d.fill([x, y + 17., width * (1. - age as f32 / 4000.), 1.], VIOLET);
        d.text_scaled(
            &n.notice,
            [x + 5., y + 5.],
            WHITE,
            false,
            0.86f32.min((width - 10.) / d.text_width(&n.notice).max(1.)),
        );
    }
    pub fn retry_hit(&self, m: [f32; 2]) -> bool {
        self.retry_button.is_some_and(|r| inside(r, m))
    }
}
#[derive(Default, Clone)]
struct NetworkInput {
    cursor: usize,
    anchor: Option<usize>,
    retry: Option<String>,
}

impl Ui {
    fn network_focus(&mut self) {
        self.focus = 3;
        self.net_input.cursor = self.argument.len();
        self.net_input.anchor = None;
    }

    fn network_insert(&mut self, text: &str) {
        if text.is_empty() || text.chars().any(char::is_control) {
            return;
        }
        let field = &mut self.net_input;
        field.cursor = self.argument.floor_char_boundary(field.cursor);
        let range = span(&self.argument, field.cursor, field.anchor);
        if self.argument.chars().count() - self.argument[range.clone()].chars().count()
            + text.chars().count()
            > 200
        {
            self.note = "Maximal 200 Zeichen".into();
            return;
        }
        field.cursor = range.start + text.len();
        field.anchor = None;
        self.argument.replace_range(range, text);
        self.note.clear();
    }

    fn network_key(&mut self, key: &str, mods: u32) {
        let f = &mut self.net_input;
        let text = if self.page == 6 && self.focus == 2 {
            &mut self.entries[self.index].name
        } else {
            &mut self.argument
        };
        if mods & 2 != 0 {
            if key == "a" {
                f.anchor = Some(0);
                f.cursor = text.len();
            }
            return;
        }
        f.cursor = text.floor_char_boundary(f.cursor);
        let range = span(text, f.cursor, f.anchor);
        if matches!(key, "left" | "right" | "home" | "end") {
            if mods & 1 != 0 {
                f.anchor.get_or_insert(f.cursor);
            } else {
                f.anchor = None;
            }
        }
        let prev = text[..f.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i);
        let next = f.cursor + text[f.cursor..].chars().next().map_or(0, char::len_utf8);
        match key {
            "backspace" | "delete" if !range.is_empty() => {
                f.cursor = range.start;
                text.replace_range(range, "");
                f.anchor = None;
            }
            "backspace" => {
                text.replace_range(prev..f.cursor, "");
                f.cursor = prev;
            }
            "delete" => text.replace_range(f.cursor..next, ""),
            "home" => f.cursor = 0,
            "end" => f.cursor = text.len(),
            "left" => f.cursor = prev,
            "right" => f.cursor = next,
            "enter" | "keypad.enter" => {
                if let Some(cmd) = f.retry.take() {
                    self.pending = format!("net:{cmd}");
                } else {
                    self.note = "Wähle die gewünschte Netzwerkaktion".into();
                }
                return;
            }
            _ => return,
        }
        if matches!(key, "delete" | "backspace") {
            self.dirty |= self.page == 6 && self.focus == 2;
            f.anchor = None;
        }
        self.note.clear();
    }

    fn network_field(&mut self, p: &mut Paint<'_>) {
        let focused = self.focus == 3;
        let rect = [15., 54., 450., 17.];
        p.hits.push((p.rect(rect), "arg".into()));
        p.fill(rect, if focused { 0xff352954 } else { 0xff211c38 });
        let f = &self.net_input;
        let caret = if focused {
            self.argument.floor_char_boundary(f.cursor)
        } else {
            self.argument.len()
        };
        // Find a visible UTF-8 window around the caret without shrinking the font.
        let mut start = 0;
        let mut end = self.argument.len();
        if p.d.text_width(&self.argument) > 437. {
            let boundaries: Vec<_> = self
                .argument
                .char_indices()
                .map(|(i, _)| i)
                .chain([end])
                .collect();
            let at = boundaries.binary_search(&caret).unwrap();
            let left = boundaries[..=at]
                .partition_point(|&i| p.d.text_width(&self.argument[i..caret]) > 437.);
            start = self
                .argument
                .floor_char_boundary(self.text_mouse.network_start)
                .clamp(boundaries[left], caret);
            let right = boundaries[at..]
                .partition_point(|&i| p.d.text_width(&self.argument[start..i]) <= 437.);
            end = boundaries[at + right - 1];
        }
        self.text_mouse.network_start = start;
        self.text_mouse
            .row(p, 3, 21., 62.5, 1., start, &self.argument[start..end]);
        let left = p.d.text_width(&self.argument[start..caret]);
        let selection = span(&self.argument, caret, f.anchor);
        if self.argument.is_empty() {
            p.text(
                23.,
                58.,
                "Spielername oder Nachricht eingeben",
                0xffb7a5ff,
                1.,
            );
        } else {
            if focused && !selection.is_empty() {
                let a = selection.start.clamp(start, end);
                let b = selection.end.clamp(start, end);
                let x = p.d.text_width(&self.argument[start..a]);
                let width = p.d.text_width(&self.argument[a..b]);
                p.fill([20. + x, 56., width + 1., 12.], VIOLET);
            }
            p.text(21., 58., &self.argument[start..end], WHITE, 1.);
        }
        if focused {
            p.fill([15., 70., 450., 1.], 0xffb7a5ff);
            if selection.is_empty() {
                p.fill([20. + left, 57., 1., 11.], WHITE);
            }
        }
    }
}
