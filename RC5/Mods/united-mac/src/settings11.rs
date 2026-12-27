const GROUPS: [&str; 13] = [
    "Favoriten",
    "Allgemein",
    "Grafik",
    "Audio",
    "Steuerung",
    "Oberfläche",
    "LizardMods",
    "LizardWheel",
    "Makroeditor",
    "Cosmetics",
    "Netzwerk",
    "Leistung",
    "Natur",
];
const PREFS: [(&str, usize, &str); 51] = [
    ("FPS-Automatik", 11, "Passt die Sichtweite an"),
    ("Glühwürmchen", 12, "Partikel in der Nacht"),
    ("Vogelstimmen", 12, "Tagsüber bei Bäumen"),
    ("HUD", 5, "Lizard-Anzeigen"),
    ("Bauansicht", 6, "Markierungen einblenden"),
    ("Wetterfilter", 2, "Wetter lokal filtern"),
    ("Unterwassersicht", 2, "Sicht unter Wasser"),
    ("Fallende Blätter", 12, "Licht unter Bäumen"),
    ("Blattfärbung", 12, "Farbton der Blätter"),
    ("Animationen", 9, "Bewegung der Hände"),
    ("Messgerät", 6, "Entfernung zum Ziel"),
    ("Ziel-FPS", 11, "Ziel der FPS-Automatik"),
    ("Bauradius", 6, "Radius der Vorschau"),
    ("Bewegungsstil", 9, "Animation der Hand"),
    ("Nebel", 2, "Sicht in der Ferne"),
    ("Pflanzenfarbe", 12, "0 Original · 1 bis 3 Tönung"),
    ("Handgröße", 9, "Größe in Prozent"),
    ("Sichtweite", 2, "Mehr Chunks kosten FPS"),
    ("Simulation", 2, "Aktive Chunks"),
    ("Helligkeit", 2, "Helligkeit in Prozent"),
    ("Lautstärke", 3, "Gesamtlautstärke"),
    ("Empfindlichkeit", 4, "Maus in Prozent"),
    ("VSync", 11, "Bildrate synchronisieren"),
    ("Sicht bobbt", 2, "Bewegung beim Laufen"),
    ("Weiches Licht", 2, "Weiche Schatten"),
    ("Y invertieren", 4, "Mausrichtung umkehren"),
    ("Automatisch springen", 4, "Kleine Hindernisse"),
    ("Untertitel", 3, "Geräusche als Text"),
    ("Hoher Kontrast", 5, "Kontrast im Spiel"),
    ("Chatfarben", 10, "Farbcodes anzeigen"),
    ("Chatlinks", 10, "Links im Chat"),
    ("Vollbild", 1, "Fenstermodus wechseln"),
    ("HUD bearbeiten", 5, "Position und Größe"),
    ("Rad bearbeiten", 7, "Aktionen und Symbole"),
    ("Makros öffnen", 8, "Bausteine und Code"),
    ("Tastenbelegung", 4, "Eingaben verwalten"),
    ("Freunde und Gruppen", 10, "UnitedLizard Netzwerk"),
    ("Cosmetics-Studio", 9, "Lokale Darstellung"),
    ("Bauvorschau", 6, "Formen bearbeiten"),
    ("Alle Module", 6, "LizardMods öffnen"),
    ("Spieloptionen", 1, "Weitere Spieloptionen"),
    ("Horizon-Grafik", 2, "Alle Grafikeinstellungen"),
    ("Shaderpacks", 2, "Complementary Reimagined"),
    ("Ressourcenpakete", 2, "Fresh Animations"),
    ("Gras im Wind", 12, "Kurzes und hohes Gras"),
    ("Farne im Wind", 12, "Kleine und große Farne"),
    ("Blumen im Wind", 12, "Mohn und Löwenzahn"),
    ("Grasfärbung", 12, "Farbton des Grases"),
    ("Windgeräusche", 12, "Wind in den Bäumen"),
    ("Baumblätter im Wind", 12, "Sanfte Kronenbewegung"),
    ("Dynamischer Wind", 12, "Stärker bei Regen und Gewitter"),
];
const NATIVE: [ClientOption; 15] = {
    use ClientOption::*;
    [
        RenderDistance,
        SimulationDistance,
        Brightness,
        MasterVolume,
        Sensitivity,
        Vsync,
        ViewBobbing,
        SmoothLighting,
        InvertY,
        AutoJump,
        ShowSubtitles,
        HighContrast,
        ChatColors,
        ChatLinks,
        Fullscreen,
    ]
};
fn limits(i: usize) -> (usize, usize, usize) {
    match i {
        11..=16 => {
            let (_, _, l, r, _) = RANGES[i - 11];
            (l, r, if i == 11 || i == 16 { 5 } else { 1 })
        }
        17 => (2, 32, 1),
        18 => (5, 32, 1),
        19..=21 => (0, 100, 5),
        _ => (0, 1, 1),
    }
}
impl Ui {
    fn update_prefs(&mut self, h: &dyn ClientHost) {
        let g = h.graphics_options();
        let m = h.input_options();
        let u = h.gui_options();
        let c = h.chat_options();
        self.native_values = [
            g.render_distance as usize,
            g.simulation_distance as usize,
            (g.brightness * 100.).round() as usize,
            (h.audio_options().master_volume * 100.).round() as usize,
            (m.sensitivity * 100.).round() as usize,
            g.vsync as usize,
            g.view_bobbing as usize,
            g.smooth_lighting as usize,
            m.invert_y as usize,
            m.auto_jump as usize,
            u.show_subtitles as usize,
            u.high_contrast as usize,
            c.colors as usize,
            c.links as usize,
            g.fullscreen as usize,
        ];
    }
    fn pref_value(&self, i: usize) -> usize {
        match i {
            0..=10 => self.options[i] as usize,
            44..=50 => self.options[i - 44 + 11] as usize,
            11..=16 => self.numbers[i - 11],
            _ => self.native_values[i - 17],
        }
    }
    fn pref_list(&self) -> Vec<usize> {
        let q = self.argument.trim().to_lowercase();
        let mut ids: Vec<_> = (0..PREFS.len())
            .filter(|&i| {
                let (l, g, _) = PREFS[i];
                if !q.is_empty() {
                    format!("{} {}", GROUPS[g], l).to_lowercase().contains(&q)
                } else if self.group == 0 {
                    self.stars & (1 << i) != 0
                } else {
                    self.group == g
                }
            })
            .collect();
        ids.sort_by_key(|i| {
            if *i >= 32 {
                0
            } else if *i >= 17 {
                1
            } else {
                2
            }
        });
        ids
    }
    fn preferences(&self, p: &mut Paint<'_>) {
        let plate = 0xea17132e;
        p.d.sprite(
            "unitedlizard:castle",
            [0., 0., 960., 540.],
            p.rect([0., 0., 480., 270.]),
            None,
        );
        p.fill([0., 0., 480., 270.], 0xd008061a);
        p.chip([16., 13., 16., 16.], "<", "back", plate, WHITE);
        p.text(39., 8., "UNITEDLIZARD    /    NIGHT", ORANGE, 0.64);
        p.text(39., 18., "Einstellungen", WHITE, 1.55);
        p.chip(
            [275., 13., 169., 16.],
            if self.argument.is_empty() {
                if self.focus == 3 {
                    "Eingabe …"
                } else {
                    "Einstellung suchen"
                }
            } else {
                &self.argument
            },
            "arg",
            if self.focus == 3 { 0xff473979 } else { plate },
            WHITE,
        );
        p.chip([446., 13., 17., 16.], "x", "clearsearch", plate, WHITE);
        for (i, g) in GROUPS.iter().enumerate() {
            let y = 40. + i as f32 * 15.4;
            let on = i == self.group && self.argument.is_empty();
            p.chip(
                [14., y, 88., 15.],
                g,
                format!("group:{i}"),
                if on { 0xff6844df } else { 0x9a110d27 },
                WHITE,
            );
        }
        p.fill([108., 40., 231., 200.], plate);
        p.fill([345., 40., 119., 200.], plate);
        let ids = self.pref_list();
        let first = self.list.min(ids.len().saturating_sub(1) / 7 * 7);
        p.text(
            116.,
            49.,
            if self.argument.is_empty() {
                GROUPS[self.group]
            } else {
                "Suche"
            },
            WHITE,
            1.,
        );
        let mut focus = ids.get(first).copied();
        for (row, &i) in ids.iter().skip(first).take(7).enumerate() {
            let y = 66. + row as f32 * 21.;
            let hot = inside(p.rect([110., y, 225., 20.]), p.mouse);
            if hot {
                p.fill([110., y, 225., 20.], 0xff302851);
                focus = Some(i);
            }
            p.chip(
                [113., y + 2., 15., 15.],
                "★",
                format!("star:{i}"),
                0,
                if self.stars & (1 << i) != 0 {
                    0xffffca65
                } else {
                    0xff928aa9
                },
            );
            p.text(132., y + 6., PREFS[i].0, WHITE, 0.75);
            if (32..44).contains(&i) {
                let a = [
                    "p13", "p12", "p6", "p1", "p8", "p10", "p15", "p0", "options","graphics","shader_packs","packs",
                ][i - 32];
                p.chip([273., y + 2., 58., 15.], "Öffnen", a, 0xff463480, WHITE);
            } else {
                let v = self.pref_value(i);
                if (11..=21).contains(&i) {
                    p.chip(
                        [259., y + 2., 15., 15.],
                        "-",
                        format!("less:{i}"),
                        0xff30284c,
                        WHITE,
                    );
                    p.chip(
                        [316., y + 2., 15., 15.],
                        "+",
                        format!("raise:{i}"),
                        0xff30284c,
                        WHITE,
                    );
                    p.label([274., y, 42., 16.], &format!("{v}"), 0.84, WHITE);
                    let (lo, hi, _) = limits(i);
                    p.fill([277., y + 15., 36., 1.5], 0xff433b6e);
                    p.fill(
                        [
                            277.,
                            y + 15.,
                            36. * v.saturating_sub(lo) as f32 / (hi - lo) as f32,
                            1.5,
                        ],
                        ORANGE,
                    );
                } else {
                    p.chip(
                        [298., y + 2., 33., 15.],
                        if v == 1 { "An" } else { "Aus" },
                        format!("raise:{i}"),
                        if v == 1 { VIOLET } else { 0xff342d50 },
                        WHITE,
                    );
                }
            }
        }
        if ids.is_empty() {
            p.label([110., 91., 225., 20.], "Keine Einträge", 0.85, ORANGE);
        }
        if ids.len() > 7 {
            p.chip([117., 217., 23., 15.], "<", "sprev", 0xff30284c, WHITE);
            p.chip([307., 217., 23., 15.], ">", "snext", 0xff30284c, WHITE);
            p.label(
                [145., 217., 155., 15.],
                &format!("Seite {} / {}", first / 7 + 1, ids.len().div_ceil(7)),
                0.72,
                WHITE,
            );
        }
        if (self.group == 12 && self.argument.is_empty())
            || (!self.argument.is_empty() && ids.iter().any(|&i| PREFS[i].1 == 12))
        {
            self.wind_controls(p);
            return;
        }
        p.text(353., 49., "VORSCHAU", ORANGE, 0.72);
        let zoom = (self.native_values[0] as f32 / 32.).clamp(0.35, 1.);
        p.d.sprite(
            "unitedlizard:castle",
            [
                480. * (1. - zoom),
                270. * (1. - zoom),
                960. * zoom,
                540. * zoom,
            ],
            p.rect([352., 64., 105., 60.]),
            None,
        );
        p.fill(
            [352., 64., 105., 60.],
            ((100 - self.native_values[2].min(100)) as u32) << 24,
        );
        if let Some(i) = focus {
            p.label([349., 132., 110., 15.], PREFS[i].0, 1., WHITE);
            p.label([349., 149., 110., 15.], PREFS[i].2, 0.75, ORANGE);
        }
        p.label(
            [350., 174., 110., 14.],
            "Last durch Sichtweite",
            0.73,
            WHITE,
        );
        for i in 0..8 {
            p.fill(
                [354. + i as f32 * 13., 191., 11., 3.],
                if i * 4 < self.native_values[0] {
                    ORANGE
                } else {
                    0xff453c60
                },
            );
        }
        p.label(
            [350., 207., 110., 16.],
            "Schätzung • kein Benchmark",
            0.65,
            ORANGE,
        );
    }
    fn wind_percent(i: usize, [left, _, width, _]: Rect, x: f32) -> usize {
        (((x - left) / width).clamp(0., 1.) * (WIND_MAX[i] / 5) as f32).round() as usize * 5
    }

    pub(super) fn finish_wind(&mut self, x: f32) -> Option<(&'static str, usize)> {
        let (i, r) = self.wind_drag.take()?;
        let value = Self::wind_percent(i, r, x);
        self.wind_values[i] = value;
        Some((WIND_KEYS[i], value))
    }

    fn wind_controls(&self, p: &mut Paint<'_>) {
        p.text(353., 47., "WINDSTÄRKE", ORANGE, 0.83);
        p.label([414., 45., 45., 10.], "0–200 %", 0.66, WHITE);
        p.fill([353., 148., 103., 0.7], 0xff484065);
        p.text(353., 152., "WETTER", ORANGE, 0.8);
        p.label([407., 150., 52., 10.], "+0–100 %", 0.66, WHITE);
        for (i, (name, toggle)) in [
            ("Gras", 11), ("Farne", 12), ("Blumen", 13), ("Baumblätter", 16),
            ("Regen", 17), ("Gewitter", 17),
        ].into_iter().enumerate() {
            let weather = i >= 4;
            let y = if weather { 164. + 23. * (i - 4) as f32 } else { 59. + 22. * i as f32 };
            let drag = self.wind_drag.filter(|(index, _)| *index == i);
            let value = drag.map_or(self.wind_values[i], |(_, r)| Self::wind_percent(i, r, p.mouse[0]));
            let hot = p.use_area([355., y + 9., 99., 12.], format!("wind:{i}"));
            let on = self.options[toggle];
            let accent = if hot || drag.is_some() { WHITE } else if on { ORANGE } else { 0xff9189aa };
            p.text(353., y, name, WHITE, 0.76);
            let sign = if weather { "+" } else { "" };
            let state = if on { "" } else { "Aus · " };
            let label = format!("{state}{sign}{value} %");
            p.label([410., y - 2., 49., 11.], &label, 0.72, accent);
            let fill = value as f32 * 99. / WIND_MAX[i] as f32;
            p.fill([355., y + 14., 99., 2.], 0xff484065);
            p.fill([404., y + 12., 1., 6.], 0xff9086ac);
            if fill > 0. {
                p.fill([355., y + 14., fill, 2.], if on { VIOLET } else { 0xff827b98 });
            }
            p.fill([353. + fill, y + 11., 4., 8.], accent);
        }
        p.chip([353., 214., 103., 18.], "Zurücksetzen", "resetwind", 0xff463480, WHITE);
    }

    fn prefs_action(&mut self, h: &mut dyn ClientHost, cmd: &str, n: usize) -> bool {
        match cmd {
            "group" => {
                self.group = n;
                self.list = 0;
                self.focus = 0;
                self.argument.clear();
            }
            "clearsearch" => {
                self.argument.clear();
                self.list = 0;
                self.focus = 0;
            }
            "star" => {
                self.stars ^= 1 << n;
                self.list = 0;
                if h.data_files()
                    .write(&path("favorites.txt"), self.stars.to_string().as_bytes())
                    .is_err()
                {
                    self.note = "Favoriten nicht gespeichert".into()
                }
            }
            "sprev" => self.list = self.list.saturating_sub(7),
            "snext" => {
                if self.list + 7 < self.pref_list().len() {
                    self.list += 7;
                }
            }
            "less" | "raise" => {
                let v = self.pref_value(n);
                let (lo, hi, d) = limits(n);
                let new = if hi == 1 {
                    1 - v
                } else if cmd == "less" {
                    v.saturating_sub(d).max(lo)
                } else {
                    (v + d).min(hi)
                };
                if (44..PREFS.len()).contains(&n) {
                    h.set_setting(ID, FLAGS[n - 44 + 11].0, if new == 1 { "true" } else { "false" });
                } else if n < 17 {
                    let key = if n < 11 { FLAGS[n].0 } else { RANGES[n - 11].0 };
                    h.set_setting(
                        ID,
                        key,
                        &if n < 11 {
                            (new == 1).to_string()
                        } else {
                            new.to_string()
                        },
                    );
                } else {
                    let val = match n {
                        17 | 18 => ClientOptionValue::Int(new as i32),
                        19..=21 => ClientOptionValue::Float(new as f64 / 100.),
                        _ => ClientOptionValue::Bool(new != 0),
                    };
                    self.note = if h.set_client_option(NATIVE[n - 17], val).is_err() {
                        "Option nicht verfügbar"
                    } else {
                        "Übernommen"
                    }
                    .into();
                }
            }
            _ => return false,
        }
        true
    }
}
#[test]
fn preferences_filter() {
    let mut u = Ui::default();
    u.stars = 1 << 17;
    assert_eq!(u.pref_list(), [17]);
    u.argument = "HELLIG".into();
    assert_eq!(u.pref_list(), [19]);
}
