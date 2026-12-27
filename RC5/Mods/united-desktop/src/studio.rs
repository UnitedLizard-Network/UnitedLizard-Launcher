use atelier::{COLORS, ITEMS, Look};
#[derive(Clone)]
struct Studio {
    skin: Option<(String, bool)>,
    saved: Look,
    show: Look,
    angle: f32,
    time: f32,
    drag: Option<f32>,
    moving: bool,
    focus: usize,
    group: usize,
    index: bool,
    slot: usize,
    slots: [Option<Look>; 3],
    confirm_slot: bool,
}
impl Default for Studio {
    fn default() -> Self {
        Self {
            skin: None,
            saved: Look::default(),
            show: Look::default(),
            angle: -0.37,
            time: 1.2,
            drag: None,
            moving: true,
            focus: 0,
            group: 0,
            index: false,
            slot: 0,
            slots: [None; 3],
            confirm_slot: false,
        }
    }
}
impl Studio {
    fn arm_slot(&mut self) -> bool {
        if self.slots[self.slot].is_some() && !self.confirm_slot {
            self.confirm_slot = true;
            return false;
        }
        self.confirm_slot = false;
        true
    }
    fn slot_file(i: usize) -> String {
        format!("outfit-{}.txt", i + 1)
    }
    fn slot_read(v: &str) -> Option<Look> {
        let n = v.trim().parse::<u64>().ok()?;
        let a = Look::decode(n);
        (a.encode() == n).then_some(a)
    }

    fn panel(&mut self, p: &mut Paint<'_>) {
        let a = self.show;
        let bg = 0xff1a1730;
        let card = 0xff28233f;
        let soft = 0xffb5accf;
        let green = 0xff88efc1;
        p.fill([15., 42., 109., 201.], bg);
        let (category, entries) = atelier::GROUPS14[self.group];
        p.chip([19., 47., 16., 15.], "<", "prev14", card, WHITE);
        p.chip(
            [37., 47., 65., 15.],
            if self.index { "Garderobe" } else { category },
            "index14",
            0xff453779,
            WHITE,
        );
        p.chip([104., 47., 16., 15.], ">", "next14", card, WHITE);
        if self.index {
            for (i, (name, ids)) in atelier::GROUPS14.iter().enumerate() {
                let y = 68. + i as f32 * 21.;
                p.chip(
                    [19., y, 101., 19.],
                    name,
                    format!("group14:{i}"),
                    if self.group == i { VIOLET } else { card },
                    WHITE,
                );
                if ids.iter().any(|id| a.active(*id)) {
                    p.fill([19., y, 2., 19.], green)
                }
            }
        } else {
            for (j, &i) in entries.iter().enumerate() {
                let y = 67. + j as f32 * 17.;
                p.chip(
                    [19., y, 101., 15.],
                    ITEMS[i],
                    format!("wear:{i}"),
                    if self.focus == i { VIOLET } else { card },
                    WHITE,
                );
                if a.active(i) {
                    p.fill([19., y, 2., 15.], green)
                }
            }
        }
        p.chip(
            [19., 223., 101., 16.],
            if self.index {
                "Zur Auswahl"
            } else {
                "Alle Kategorien"
            },
            "index14",
            0xff362e57,
            soft,
        );
        let r = p.rect([130., 42., 210., 158.]);
        p.d.fill_gradient(r, 0xff3d3064, 0xff1a162f);
        p.hits.push((r, "spin".into()));
        if let Some(x) = self.drag {
            self.angle += (p.mouse[0] - x) * 6.28 / r[2];
            self.drag = Some(p.mouse[0]);
        }
        for k in 0..52 {
            let x = 136. + (k * 71 % 198) as f32;
            let y = 53. + (k * 37 % 138) as f32;
            p.fill([x, y, 0.7, 0.7], 0x609a89f6);
        }
        p.fill([186., 189., 98., 5.], 0xff16132b);
        p.fill([195., 194., 80., 2.], 0xff7453c8);
        p.label(
            [134., 46., 74., 12.],
            if self.skin.is_some() {
                "3D  /  DEIN SKIN"
            } else {
                "3D  /  MODELL"
            },
            0.73,
            soft,
        );
        p.label(
            [268., 46., 69., 12.],
            &format!(
                "{} aktiv",
                atelier::GROUPS14
                    .iter()
                    .filter(|(_, ids)| ids.iter().any(|i| a.active(*i)))
                    .count()
            ),
            0.73,
            green,
        );
        let scale = if matches!(a.head, 8 | 24 | 25 | 27) {
            3.39
        } else {
            3.66
        };
        atelier::preview(
            a,
            self.time,
            self.angle,
            self.skin.as_ref().map(|s| s.1),
            |ps, c, uv| {
                let q = ps.map(|[x, y]| {
                    [
                        r[0] + r[2] * (0.5 + x * scale / 210.),
                        r[1] + r[3] * (149. + y * scale) / 158.,
                    ]
                });
                if let (Some((name, _)), Some(uv)) = (&self.skin, uv) {
                    p.d.sprite_quad(name, q, uv, Some(0xff000000 | c));
                } else {
                    p.d.quad(q, 0xff000000 | c);
                }
            },
        );
        for (i, name) in ["Alltag", "PvP", "Event"].iter().enumerate() {
            let x = 130. + i as f32 * 71.;
            p.chip(
                [x, 203., 68., 17.],
                name,
                format!("pick14:{i}"),
                if i == self.slot { VIOLET } else { card },
                WHITE,
            );
            if self.slots[i].is_some() {
                p.fill([x, 203., 2., 17.], green)
            }
        }
        p.chip(
            [130., 223., 67., 17.],
            if self.slots[self.slot].is_some() {
                "Laden"
            } else {
                "Leer"
            },
            "load14",
            card,
            soft,
        );
        p.chip(
            [200., 223., 84., 17.],
            if self.confirm_slot {
                "Überschreiben?"
            } else {
                "Outfit speichern"
            },
            "store14",
            if self.confirm_slot {
                0xff9f4661
            } else {
                0xff453779
            },
            WHITE,
        );
        p.chip([287., 223., 53., 17.], "Alles aus", "clear14", card, soft);
        p.fill([346., 42., 119., 201.], bg);
        p.text(353., 50., "ANPASSEN", soft, 0.77);
        p.label([350., 65., 111., 15.], ITEMS[self.focus], 1.09, WHITE);
        p.chip(
            [353., 85., 105., 16.],
            if a.active(self.focus) {
                "Ablegen"
            } else {
                "Anlegen"
            },
            format!("wear:{}", self.focus),
            card,
            green,
        );
        p.text(353., 111., "Akzentfarbe", soft, 0.83);
        for (i, c) in COLORS.into_iter().enumerate() {
            let x = 354. + i as f32 * 18.;
            p.chip(
                [x, 124., 13., 13.],
                "",
                format!("hue:{i}"),
                0xff000000 | c,
                WHITE,
            );
            if i == a.hue {
                p.fill([x, 139., 13., 1.4], WHITE)
            }
        }
        p.chip(
            [353., 147., 51., 15.],
            if a.side { "Rechts" } else { "Links" },
            "side",
            card,
            WHITE,
        );
        p.chip(
            [407., 147., 51., 15.],
            ["Klein", "Normal", "Groß"][a.size],
            "petzoom",
            card,
            WHITE,
        );
        p.chip(
            [353., 166., 105., 15.],
            if self.moving {
                "Animation an"
            } else {
                "Animation aus"
            },
            "motion13",
            card,
            WHITE,
        );
        p.chip(
            [353., 185., 105., 15.],
            "Zurücksetzen",
            "reset13",
            card,
            soft,
        );
        p.chip(
            [353., 204., 105., 15.],
            "Skin-Einstellungen",
            "skin",
            card,
            WHITE,
        );
        p.chip(
            [353., 222., 105., 17.],
            "Übernehmen",
            "save13",
            VIOLET,
            WHITE,
        );
    }
    fn change(&mut self, cmd: &str, n: usize) -> bool {
        if cmd != "store14" {
            self.confirm_slot = false;
        }
        match cmd {
            "next14" | "prev14" | "group14" => {
                self.group = match cmd {
                    "next14" => (self.group + 1) % 7,
                    "prev14" => (self.group + 6) % 7,
                    _ => n % 7,
                };
                self.focus = atelier::GROUPS14[self.group].1[0];
                self.index = false;
            }
            "index14" => self.index ^= true,
            "pick14" if n < 3 => self.slot = n,
            "load14" => {
                if let Some(a) = self.slots[self.slot] {
                    self.show = a;
                }
            }
            "clear14" => self.show = Look::default(),
            "wear" if n < ITEMS.len() => {
                self.focus = n;
                self.show.toggle(n);
                if n == 4 && self.show.back == 4 {
                    self.angle = std::f32::consts::PI;
                } else if n == 4 || atelier::GROUPS14[1].1.contains(&n) || atelier::GROUPS14[2].1.contains(&n) {
                    self.angle = -0.18;
                }
            }
            "hue" if n < 6 => {
                self.show.hue = n;
                if self.group == 0 && !self.show.pet {
                    self.show.pet = true;
                    self.show.breed = self.focus;
                }
            }
            "side" => {
                self.show.side ^= true;
                if self.group == 0 && !self.show.pet {
                    self.show.pet = true;
                    self.show.breed = self.focus;
                }
            }
            "petzoom" => {
                self.show.size = (self.show.size + 1) % 3;
                if self.group == 0 && !self.show.pet {
                    self.show.pet = true;
                    self.show.breed = self.focus;
                }
            }
            "motion13" => self.moving ^= true,
            "reset13" => {
                self.show = self.saved;
                self.angle = -0.37;
                self.focus = 0;
                self.group = 0;
                self.index = false;
            }
            _ => return false,
        }
        true
    }
}
#[cfg(test)]
mod studio_tests {
    use super::*;
    #[test]
    fn cape_shows_crest_then_hat_faces_forward() {
        let mut s = Studio::default();
        s.change("wear", 4);
        assert!(s.angle.cos() < -0.99);
        s.change("wear", 27);
        assert!(s.angle.cos() > 0.95);
        assert_eq!(s.show.back, 4);
    }
    #[test]
    fn reset_and_save() {
        let mut s = Studio::default();
        for (cmd, n) in [("wear", 1), ("hue", 2), ("side", 0), ("petzoom", 0)] {
            assert!(s.change(cmd, n))
        }
        assert!(
            s.show.pet && s.show.side && s.show.size == 2 && s.show.hue == 2 && s.show.back == 1
        );
        s.saved = s.show;
        s.change("wear", 2);
        s.change("reset13", 0);
        assert_eq!(s.saved, s.show);
        assert!(!s.change("wear", 111));
        assert!(!s.change("hue", 6));
    }
    #[test]
    fn chart() {
        let u = Ui {
            group: 2,
            ..Ui::default()
        };
        assert_eq!(&u.pref_list()[..3], &[41, 42, 43]);
    }
}
#[cfg(test)]
mod outfit_tests {
    use super::*;
    #[test]
    fn complete_catalogue() {
        let mut visited = [false; 43];
        let mut models = std::collections::BTreeSet::new();
        for (g, (_, ids)) in atelier::GROUPS14.iter().enumerate() {
            let mut s = Studio::default();
            assert!(s.change("group14", g));
            for &i in *ids {
                assert!(!visited[i]);
                visited[i] = true;
                assert!(s.change("wear", i));
                assert!(s.show.active(i));
                let n = s.show.encode();
                assert_eq!(Look::decode(n), s.show);
                let mut signature = Vec::new();
                for cube in atelier::build(s.show, 2.1, true) {
                    assert!(cube.dim.iter().all(|v| *v > 0.));
                    signature.push((
                        cube.pos.map(f32::to_bits),
                        cube.dim.map(f32::to_bits),
                        cube.color,
                    ))
                }
                assert!(models.insert(signature), "Doppeltes Modell {}", ITEMS[i]);
                assert!(s.change("wear", i));
                assert!(!s.show.active(i));
            }
        }
        assert!(visited.iter().all(|b| *b));
    }
    #[test]
    fn three_outfits_and_overwrite() {
        let mut s = Studio::default();
        let mut files = Vec::new();
        for i in 0..3 {
            s.change("pick14", i);
            s.show = Look::default();
            for j in [10 + i, 18 + i, 23 + i, 32 + i, 36 + i, 39 + i] {
                s.show.toggle(j)
            }
            s.show.hue = i + 2;
            s.show.side = i == 1;
            s.show.size = i;
            assert!(s.arm_slot());
            s.slots[i] = Some(s.show);
            files.push((Studio::slot_file(i), s.show.encode().to_string()));
            assert!(!s.arm_slot());
            assert!(s.arm_slot());
        }
        let mut other = Studio::default();
        for (i, (f, v)) in files.iter().enumerate() {
            assert_eq!(f, &format!("outfit-{}.txt", i + 1));
            other.slots[i] = Studio::slot_read(v);
            other.change("pick14", i);
            other.change("load14", 0);
            assert_eq!(Some(other.show), s.slots[i]);
            assert_eq!(other.saved, Look::default());
            assert!(!other.arm_slot());
            other.change("side", 0);
            assert!(!other.arm_slot());
        }
        assert_eq!(Studio::slot_read(""), None);
        assert_eq!(Studio::slot_read("broken"), None);
        assert!(Look::decode(1 | 2 | 256).pet);
        assert_eq!(Look::decode(1 | 2 | 256).effect, 7);
    }
}
