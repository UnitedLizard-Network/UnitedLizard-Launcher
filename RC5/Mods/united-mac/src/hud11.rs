const ELEMENTS: [&str; 12] = [
    "FPS",
    "Ping",
    "Koordinaten",
    "Server",
    "Leben",
    "Hunger",
    "Makro",
    "Effekte",
    "Slot",
    "Tasten",
    "Kompass",
    "Bauinfo",
];
const SAMPLES: [&str; 12] = [
    "144 FPS",
    "24 ms",
    "128  72  -346",
    "UnitedLizard.net",
    "16 / 20 HP",
    "Hunger 18",
    "Makro aktiv",
    "2 Effekte",
    "Slot 2",
    "W A S D",
    "Nord",
    "24 Blöcke",
];
#[derive(Copy, Clone, Debug, PartialEq)]
struct Tile {
    x: i32,
    y: i32,
    size: i32,
    alpha: i32,
    color: usize,
    on: bool,
}
#[derive(Clone)]
struct Layout {
    tiles: [Tile; 12],
    sel: usize,
    grid: bool,
    snap: bool,
    wide: bool,
    preview: bool,
    drag: Option<[f32; 2]>,
    area: Rect,
    boxes: Vec<(Rect, usize)>,
    offset: usize,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            tiles: std::array::from_fn(|i| {
                let (x, y) = [
                    (28, 56),
                    (235, 56),
                    (28, 202),
                    (960, 55),
                    (36, 780),
                    (960, 780),
                    (960, 925),
                    (960, 250),
                    (36, 930),
                    (960, 590),
                    (500, 56),
                    (24, 410),
                ][i];
                Tile {
                    x,
                    y,
                    size: 100,
                    alpha: 85,
                    color: 0,
                    on: matches!(i, 6 | 11),
                }
            }),
            sel: 2,
            grid: true,
            snap: true,
            wide: false,
            preview: false,
            drag: None,
            area: [0.; 4],
            boxes: vec![],
            offset: 0,
        }
    }
}
impl Layout {
    fn encode(&self) -> String {
        self.tiles
            .iter()
            .map(|t| {
                format!(
                    "{} {} {} {} {} {}\n",
                    t.x, t.y, t.size, t.alpha, t.color, t.on as u8
                )
            })
            .collect()
    }
    fn read(src: &str) -> Self {
        let mut layout = Self::default();
        for (i, line) in src.lines().take(12).enumerate() {
            let v: Vec<_> = line
                .split_whitespace()
                .filter_map(|s| s.parse::<i32>().ok())
                .collect();
            if v.len() == 6 {
                layout.tiles[i] = Tile {
                    x: v[0].clamp(0, 1000),
                    y: v[1].clamp(0, 1000),
                    size: v[2].clamp(60, 160),
                    alpha: v[3].clamp(10, 100),
                    color: v[4].rem_euclid(5) as usize,
                    on: v[5] == 1,
                };
            }
        }
        layout
    }
    fn drag_to(&mut self, m: [f32; 2]) {
        if let Some([dx, dy]) = self.drag {
            let [x, y, w, b] = self.area;
            let snap = if self.snap { 25. } else { 1. };
            let t = &mut self.tiles[self.sel];
            let r = self
                .boxes
                .iter()
                .find(|(_, i)| *i == self.sel)
                .map(|r| r.0)
                .unwrap_or([0.; 4]);
            let quant = |v: f32| ((v * 1000. / snap).round() * snap).clamp(0., 1000.) as i32;
            t.x = quant((m[0] - dx - x) / (w - r[2]).max(1.));
            t.y = quant((m[1] - dy - y) / (b - r[3]).max(1.));
        }
    }
    fn render(
        d: &mut dyn DrawContext,
        [x, y, w, b]: Rect,
        t: Tile,
        text: &str,
        selected: bool,
    ) -> Rect {
        let scale = (w / 480.).min(b / 270.) * t.size as f32 / 100.;
        let z = (0.86 * scale).min((w - 9. * scale) / d.text_width(text).max(1.));
        let rw = d.text_width(text) * z + 10. * scale;
        let rh = 15. * scale;
        let px = x + (w - rw) * t.x as f32 / 1000.;
        let py = y + (b - rh) * t.y as f32 / 1000.;
        let r = [px, py, rw, rh];
        if selected {
            d.fill([px - 1., py - 1., rw + 2., rh + 2.], 0xffb49aff)
        }
        let bg = if t.color == 0 {
            0x0d0a21
        } else {
            0xffffff & radial::ACCENTS[t.color]
        };
        d.fill(r, bg | ((t.alpha as u32 * 255 / 100) << 24));
        d.fill([px, py, 1.3 * scale, rh], ORANGE);
        d.text_scaled(
            text,
            [px + 5. * scale, py + (rh - 8. * z) / 2.],
            WHITE,
            true,
            z,
        );
        r
    }
    fn editor(&mut self, p: &mut Paint<'_>) {
        let show = !self.preview;
        let width = if self.wide { 447. } else { 325. };
        for (i, (l, on)) in [
            ("Raster", self.grid),
            ("Einrasten", self.snap),
            ("Vollbild", self.wide),
            ("Vorschau", self.preview),
        ]
        .into_iter()
        .enumerate()
        {
            p.chip(
                [164. + i as f32 * 49., 13., 47., 17.],
                l,
                format!("hudedit:{i}"),
                if on { VIOLET } else { 0xff241e40 },
                WHITE,
            );
        }
        self.area = p.rect([16., 44., width, 188.]);
        self.drag_to(p.mouse);
        let [x, y, w, b] = self.area;
        p.d.sprite("unitedlizard:castle", [0., 0., 960., 540.], self.area, None);
        p.d.fill(self.area, 0x3906091b);
        if show && self.grid {
            for n in 1..20 {
                let k = n as f32 / 20.;
                let c = if n == 10 { 0x85e2d6ff } else { 0x30ffffff };
                p.d.fill([x + w * k, y, 0.5, b], c);
                p.d.fill([x, y + b * k, w, 0.5], c);
            }
        }
        self.boxes.clear();
        for (i, t) in self.tiles.iter().enumerate() {
            if t.on || (show && i == self.sel) {
                let rect = Self::render(p.d, self.area, *t, SAMPLES[i], show && i == self.sel);
                self.boxes.push((rect, i));
            }
        }
        if !self.wide && show {
            p.fill([348., 44., 116., 188.], 0xff1a152e);
            let t = self.tiles[self.sel];
            p.label([350., 46., 76., 16.], ELEMENTS[self.sel], 0.88, WHITE);
            p.chip(
                [427., 47., 32., 14.],
                if t.on { "An" } else { "Aus" },
                "hudedit:4",
                if t.on { VIOLET } else { 0xff443d60 },
                WHITE,
            );
            for (i, (l, v)) in [("Größe", t.size), ("Deckkraft", t.alpha)]
                .into_iter()
                .enumerate()
            {
                let y = 65. + i as f32 * 17.;
                p.text(353., y + 4., l, WHITE, 0.71);
                p.chip(
                    [398., y, 14., 14.],
                    "-",
                    format!("hudedit:{}", 5 + i * 2),
                    0xff342953,
                    WHITE,
                );
                p.label([412., y, 33., 14.], &format!("{v}%"), 0.7, WHITE);
                p.chip(
                    [445., y, 14., 14.],
                    "+",
                    format!("hudedit:{}", 6 + i * 2),
                    0xff342953,
                    WHITE,
                );
            }
            for (i, c) in radial::ACCENTS.iter().enumerate() {
                p.chip(
                    [353. + i as f32 * 22., 101., 18., 11.],
                    if i == t.color { "+" } else { "" },
                    format!("paint:{i}"),
                    if i == 0 { DARK } else { *c },
                    WHITE,
                );
            }
            for i in 0..6 {
                let j = self.offset + i;
                p.chip(
                    [353., 117. + 15. * i as f32, 106., 14.],
                    &format!(
                        "{}  {}",
                        if self.tiles[j].on { "+" } else { "-" },
                        ELEMENTS[j]
                    ),
                    format!("element:{j}"),
                    if j == self.sel { VIOLET } else { 0xff292342 },
                    WHITE,
                );
            }
            p.chip(
                [353., 210., 51., 16.],
                if self.offset == 0 {
                    "Mehr >"
                } else {
                    "< Zurück"
                },
                "hudedit:9",
                0xff443763,
                WHITE,
            );
            p.chip(
                [406., 210., 53., 16.],
                "Reset",
                "hudedit:10",
                0xff443763,
                WHITE,
            );
        }
        if self.wide && show {
            p.label(
                [100., 233., 280., 13.],
                "Pfeile: verschieben    •    + / -: Größe    •    Leertaste: An/Aus",
                0.73,
                ORANGE,
            );
        }
    }
    fn change(&mut self, cmd: &str, n: usize) {
        let t = &mut self.tiles[self.sel];
        match cmd {
            "paint" => t.color = n,
            "element" => self.sel = n,
            _ => match n {
                0 => self.grid ^= true,
                1 => self.snap ^= true,
                2 => self.wide ^= true,
                3 => self.preview ^= true,
                4 => t.on ^= true,
                5 | 6 => t.size = (t.size + if n == 5 { -5 } else { 5 }).clamp(60, 160),
                7 | 8 => t.alpha = (t.alpha + if n == 7 { -5 } else { 5 }).clamp(10, 100),
                9 => self.offset = 6 - self.offset,
                10 => *t = Self::default().tiles[self.sel],
                _ => (),
            },
        }
    }
}
impl Ui {
    fn save_layout(&mut self, h: &dyn ClientHost) {
        self.note = if h
            .data_files()
            .write(
                &path(&format!("hud-{}.txt", self.profile)),
                self.layout.encode().as_bytes(),
            )
            .is_ok()
        {
            "Layout gespeichert"
        } else {
            "Speichern fehlgeschlagen"
        }
        .into();
    }
    pub fn overlays(&self, h: &dyn ClientHost, d: &mut dyn DrawContext, lines: &[String]) {
        let [w, b] = d.size();
        let Some(p) = h.local_player() else { return };
        for (i, t) in self.layout.tiles.iter().enumerate() {
            if !t.on {
                continue;
            }
            let val = match i {
                0 => h
                    .client_session()
                    .client_frame_stats()
                    .map(|s| format!("{:.0} FPS", s.fps)),
                1 => h
                    .client_session()
                    .client_latency()
                    .map(|ms| format!("{ms} ms")),
                2 => player(h).map(|v| fmt(v.map(|n| n.floor() as i32))),
                3 => h
                    .client_session()
                    .client_server()
                    .and_then(|s| s.name.or(s.address))
                    .map(|v| v.chars().take(36).collect()),
                4 => h
                    .living(p.entity())
                    .and_then(|v| v.health(h))
                    .map(|v| format!("{v:.1} HP")),
                5 => p.food(h).map(|v| format!("Hunger {}", v.level)),
                6 => self
                    .vm
                    .running()
                    .then(|| format!("Makro • {}", self.vm.status())),
                7 => h
                    .living(p.entity())
                    .and_then(|v| v.effects(h))
                    .map(|v| format!("{} Effekte", v.len())),
                8 => p.selected_slot(h).map(|s| format!("Slot {}", s + 1)),
                9 => Some(
                    ["w", "a", "s", "d"]
                        .map(|k| {
                            if h.is_key_down(&format!("key.keyboard.{k}")) {
                                k.to_uppercase()
                            } else {
                                "–".into()
                            }
                        })
                        .join(" "),
                ),
                10 => h.local_body_yaw().map(|r| {
                    ["Süd", "West", "Nord", "Ost"]
                        [((r[0] / 90.).round() as i32).rem_euclid(4) as usize]
                        .into()
                }),
                _ => (!lines.is_empty()).then(|| lines.join("  •  ")),
            };
            if let Some(text) = val {
                Layout::render(d, [0., 0., w, b], *t, &text, false);
            }
        }
    }
}
#[test]
fn layout_test() {
    let mut l = Layout::default();
    l.change("paint", 3);
    l.area = [0., 0., 100., 100.];
    l.drag = Some([0., 0.]);
    l.drag_to([123., -90.]);
    let b = Layout::read(&l.encode());
    assert_eq!(b.tiles, l.tiles);
    assert_eq!(b.tiles[2].x, 1000);
    assert_eq!(b.tiles[2].y, 0);
}

#[cfg(test)]
#[test]
fn minimal_default() {
    assert!(Layout::default().tiles[..6].iter().all(|t| !t.on));
}
