// Dimensions in skin pixels. Positive Z faces the viewer.
pub const COLORS: [u32; 6] = [0x76dc4e, 0xff842f, 0x39ddea, 0x9966ff, 0xff5996, 0xffce58];
pub const ITEMS: [&str; 43] = [
    "Classic Gecko",
    "Drachenflügel",
    "Eisflügel",
    "Goldflügel",
    "United-Cape",
    "Sternenkrone",
    "Pixelbrille",
    "Sternenstaub",
    "Zylinder",
    "Bandana",
    "Baby Gecko",
    "Ender Gecko",
    "Frost Gecko",
    "Lava Gecko",
    "Golden Gecko",
    "Halloween Gecko",
    "Winter Gecko",
    "Baby Dragon",
    "Engelsflügel",
    "Dämonenflügel",
    "Fledermausflügel",
    "Schmetterling",
    "Enderflügel",
    "Katzenohren",
    "Drachenhörner",
    "Heiligenschein",
    "Kopfhörer",
    "Piratenhut",
    "Pixelrucksack",
    "Köcher",
    "Werkzeugrucksack",
    "Zauberbuch",
    "Glühwürmchen",
    "Kirschblüten",
    "Schneeflocken",
    "Herzen",
    "Fußspuren",
    "Staubwolken",
    "Sprungpartikel",
    "Mini-Schleim",
    "Fledermaus",
    "Pixelbiene",
    "Kristall",
];
pub const GROUPS14: [(&str, &[usize]); 7] = [
    ("Geckos", &[0, 10, 11, 12, 13, 14, 15, 16, 17]),
    ("Flügel", &[1, 2, 3, 18, 19, 20, 21, 22]),
    ("Kopf", &[5, 6, 8, 9, 23, 24, 25, 26, 27]),
    ("Rücken", &[4, 28, 29, 30, 31]),
    ("Partikel", &[7, 32, 33, 34, 35]),
    ("Bewegung", &[36, 37, 38]),
    ("Begleiter", &[39, 40, 41, 42]),
];
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Look {
    pub pet: bool,
    pub breed: usize,
    pub back: usize,
    pub head: usize,
    pub effect: usize,
    pub steps: usize,
    pub buddy: usize,
    pub hue: usize,
    pub side: bool,
    pub size: usize,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            pet: false,
            breed: 0,
            back: 0,
            head: 0,
            effect: 0,
            steps: 0,
            buddy: 0,
            hue: 0,
            side: false,
            size: 1,
        }
    }
}
impl Look {
    pub fn active(self, i: usize) -> bool {
        match i {
            0 | 10..=17 => self.pet && self.breed == i,
            1..=4 | 18..=22 | 28..=31 => self.back == i,
            7 | 32..=35 => self.effect == i,
            36..=38 => self.steps == i,
            39..=42 => self.buddy == i,
            _ => self.head == i,
        }
    }
    pub fn toggle(&mut self, i: usize) {
        let new = if self.active(i) { 0 } else { i };
        match i {
            0 | 10..=17 => {
                self.pet = !self.active(i);
                self.breed = i;
                self.hue = 0
            }
            1..=4 | 18..=22 | 28..=31 => self.back = new,
            5 | 6 | 8 | 9 | 23..=27 => self.head = new,
            7 | 32..=35 => self.effect = new,
            36..=38 => self.steps = new,
            39..=42 => self.buddy = new,
            _ => (),
        }
    }
    pub fn encode(self) -> u64 {
        let mut v = 1u64 << 56;
        for (i, n) in [
            self.pet as usize,
            self.breed,
            self.back,
            self.head,
            self.effect,
            self.steps,
            self.buddy,
            self.hue,
            self.side as usize,
            self.size,
        ]
        .into_iter()
        .enumerate()
        {
            v |= (n as u64) << [0, 1, 6, 11, 16, 22, 28, 34, 37, 38][i];
        }
        v
    }
    pub fn decode(n: u64) -> Self {
        if n < 32768 {
            let n = n as usize;
            let h = n >> 4 & 15;
            return Self {
                pet: n & 1 != 0,
                back: (n >> 1 & 7).min(4),
                head: if matches!(h, 5 | 6 | 8 | 9) { h } else { 0 },
                effect: if n & 256 != 0 { 7 } else { 0 },
                hue: (n >> 9 & 7) % 6,
                side: n & 4096 != 0,
                size: (n >> 13 & 3).min(2),
                ..Self::default()
            };
        }
        let mut a = Self::default();
        let get = |i: u32, mask: u64| ((n >> i) & mask) as usize;
        let valid = |id: usize, k: usize| if GROUPS14[k].1.contains(&id) { id } else { 0 };
        a.pet = n & 1 != 0;
        a.breed = valid(get(1, 31), 0);
        let b = get(6, 31);
        a.back = valid(b, 1).max(valid(b, 3));
        a.head = valid(get(11, 31), 2);
        a.effect = valid(get(16, 63), 4);
        a.steps = valid(get(22, 63), 5);
        a.buddy = valid(get(28, 63), 6);
        a.hue = get(34, 7) % 6;
        a.side = get(37, 1) != 0;
        a.size = get(38, 3).min(2);
        a
    }
}
#[derive(Clone, Copy, Debug)]
struct Mood {
    blink: bool,
    sleep: f32,
    yawn: f32,
    tongue: f32,
    turn: f32,
}
fn mood(t: f32) -> Mood {
    let q = t.rem_euclid(66.);
    let pulse = |center: f32, width: f32| {
        let a = ((q - center) / width).abs();
        if a < 1. {
            0.5 + 0.5 * (a * std::f32::consts::PI).cos()
        } else {
            0.
        }
    };
    let sleep = (pulse(48., 12.) * 2.).min(1.);
    Mood {
        blink: q % 10. < 0.42 || sleep > 0.42,
        sleep,
        yawn: pulse(34., 3.7),
        tongue: pulse(7., 0.94) + pulse(60., 1.1),
        turn: pulse(15., 4.) - pulse(24., 4.5),
    }
}
pub type Point = [f32; 3];
#[derive(Clone, Copy)]
pub struct Cube {
    pub pos: Point,
    pub dim: Point,
    pub color: u32,
    pub face: Option<[Point; 4]>,
    skin: Option<([f32; 2], Point)>,
}
pub fn tint(c: u32, k: f32) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|n| ((((c >> n) & 255) as f32 * k).min(255.) as u32) << n)
        .sum()
}
include!("skin.rs");
include!("wings.rs");
include!("regalia.rs");
#[cfg(test)]
pub fn build(a: Look, t: f32, avatar: bool) -> Vec<Cube> {
    model(a, t, avatar, None, 0.)
}
pub fn model(a: Look, t: f32, avatar: bool, skin: Option<bool>, motion: f32) -> Vec<Cube> {
    fitted(a, t, avatar, skin, motion, skin == Some(true))
}
pub fn fitted(
    a: Look,
    t: f32,
    avatar: bool,
    skin: Option<bool>,
    motion: f32,
    slim: bool,
) -> Vec<Cube> {
    if !avatar && !a.pet && a.back == 0 && a.head == 0 && a.buddy == 0 && a.effect == 0 {
        return vec![];
    }
    let mut out = Vec::with_capacity(150);
    let mut b = |x, y, z, w, h, d, c| {
        out.push(Cube {
            pos: [x, y, z],
            dim: [w, h, d],
            color: c,
            face: None,
            skin: None,
        })
    };
    let ink = 0x19192e;
    let c = COLORS[a.hue];
    let light = 0xf5f2ff;
    let gold = 0xffce58;
    if avatar && skin.is_none() {
        // Original Night hoodie and dark sneakers on the display mannequin.
        b(0., 17.85, 0., 8., 7.7, 4., 0x45377d);
        b(0., 13., 0., 8.15, 2., 4.13, 0x242041);
        b(0., 22.9, 0., 8.35, 2.4, 4.55, 0x7555ce);
        b(0., 28., 0., 8., 8., 8., 0xc3886b);
        b(0., 31.46, 0., 8.6, 2.1, 8.6, 0x281e35);
        b(0., 28., -3., 8.3, 6.6, 2.45, 0x372541);
        for s in [-1., 1.] {
            b(2. * s, 7.5, 0., 3.98, 9., 4., 0x22213b);
            b(2. * s, 2., 0.22, 4., 2., 4.55, 0x564495);
            b(2. * s, 0.65, 0.23, 4., 1.3, 4.6, 0xdedff2);
            b(2. * s, 5.55, 2.03, 3., 0.95, 0.12, 0x3e3959);
            b(6. * s, 19.3, 0., 4., 5.4, 4., 0x514092);
            b(6. * s, 13., 0., 3.98, 2., 3.98, 0xce926e);
            b(6. * s, 15., 0., 4.18, 2., 4.18, 0x2a2446);
            b(6. * s, 16.3, 0., 4.15, 0.75, 4.15, 0x80e8bf);
            b(6. * s, 22.94, 0., 4.14, 2., 4.14, 0x7256ce);
            b(1.6 * s, 21.1, 2.33, 0.65, 3., 0.23, light);
            b(2.6 * s, 27.7, 4.04, 1., 1.1, 0.17, light);
            b(1.6 * s, 27.7, 4.10, 1., 1.1, 0.18, 0x12464c);
            b(3.84 * s, 29., 0.81, 0.85, 4., 6.85, 0x35223d);
            b(2.75 * s, 29.8, 4.13, 1.8, 1.5, 0.44, 0x432d4b);
            b(1.7 * s, 16., 2.08, 2.2, 0.65, 0.3, 0x7763c9);
        }
        b(-1., 30.12, 4.14, 2., 2., 0.55, 0x342239);
        b(0., 25.7, 4.04, 2., 0.65, 0.18, 0x864e4b);
        for (x, y) in [(-1, 18), (0, 18), (1, 18), (-1, 19), (1, 19)] {
            b(x as f32, y as f32, 2.12, 0.94, 0.94, 0.2, 0x77edb7)
        }
    }
    if a.pet {
        let m = mood(t);
        let baby = a.breed == 10;
        let k = [0.78, 1., 1.17][a.size] * if baby { 0.76 } else { 1. };
        let side = if a.side { -1. } else { 1. };
        let (skin, accent) = match a.breed {
            11 => (0x231932, 0xc262ff),
            12 => (0x75dafa, 0xdafbff),
            13 => (0x452a34, 0xff6826),
            14 => (0xf6a827, 0xffed86),
            15 => (0x94b93c, 0xff8a25),
            16 => (0x6fc8ca, 0xe83956),
            17 => (0x7d56c9, 0xfddd89),
            _ => (c, 0xf8d461),
        };
        let accent = if a.hue > 0 { c } else { accent };
        let breath = t.sin() * 0.10;
        let shoulder = if slim { 5.85 } else { 6.18 };
        let mut p = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, col| {
            b(
                side * (shoulder + x * k),
                24.12 + y * k,
                z * k,
                w * k,
                h * k,
                d * k,
                col,
            )
        };
        p(0., 1.2, 0., 2.65, 1.84, 4.4, skin);
        p(0., 0.64, 0., 2.38, 0.63, 4.5, 0xffefbf);
        for s in [-1., 1.] {
            for z in [-1.25, 1.42] {
                p(1.41 * s, 0.42, z, 1.3, 0.75, 1.04, tint(skin, 0.76));
            }
            if a.breed == 17 {
                for j in 0..3 {
                    let i = j as f32;
                    p(
                        s * (1.4 + i * 0.49),
                        2.1 + i * (0.6 + 0.29 * (t * 2.).sin()),
                        -1.,
                        0.57,
                        1.34 - i * 0.23,
                        1.92,
                        if j == 2 { accent } else { skin },
                    )
                }
            }
        }
        for i in 0..5 {
            p(
                0.,
                2.13 + breath,
                i as f32 * 0.61 - 1.6,
                0.78,
                if a.breed == 12 { 0.94 } else { 0.51 },
                0.55,
                if i % 2 == 0 { accent } else { tint(skin, 0.7) },
            );
        }
        for i in 0..10 {
            let q = i as f32 / 9.;
            let r = 1.1 - q * 0.62;
            p(
                1.7 * q + q * (t + q * 2.).sin() * (1. - m.sleep),
                1.15 - q * q * 3.8,
                -2.2 - 3. * q,
                r,
                r,
                0.8,
                if i % 3 == 1 { accent } else { skin },
            );
        }
        let mut head = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, col| {
            let (sn, cs) = (m.turn * 0.42).sin_cos();
            p(
                x * cs + (z - 1.) * sn,
                y + breath - 0.64 * m.sleep + 0.34 * m.yawn,
                1. + (z - 1.) * cs - x * sn,
                w,
                h,
                d,
                col,
            )
        };
        head(0., 2.41, 2.3, 3.8, 1.95, 3.2, skin);
        head(0., 1.45 - m.yawn * 0.89, 3.3, 3.4, 0.54, 1.52, 0xffebad);
        if m.yawn > 0.1 {
            head(0., 1.58 - m.yawn * 0.5, 3.62, 2.97, m.yawn, 0.6, 0x602538)
        }
        if m.tongue > 0.06 {
            let l = m.tongue * 2.35;
            head(0., 1.78, 4. + l / 2., 0.46, 0.22, l, 0xff7196);
        }
        for s in [-1., 1.] {
            let r = if baby { 1.33 } else { 1. };
            head(
                s * 1.35,
                3.05,
                3.2,
                1.1 * r,
                1.35 * r,
                1.25,
                tint(skin, 1.16),
            );
            head(
                s * 1.35,
                3.02,
                3.89,
                0.83 * r,
                if m.blink { 0.16 } else { r },
                0.25,
                if a.breed == 11 { accent } else { 0x122522 },
            );
            if !m.blink {
                head(s * 1.45, 3.32, 4.04, 0.31, 0.34, 0.09, light);
            }
            if a.breed == 17 {
                head(s * 1.22, 3.84, 2., 0.51, 1.58, 0.62, accent)
            }
            if a.breed == 13 {
                head(s * 1.6, 2.35, 3.96, 0.5, 0.27, 0.2, accent)
            }
        }
        match a.breed {
            15 => {
                head(0., 4.32, 2., 3.26, 1.86, 2.74, 0xff7c1d);
                head(0., 5.42, 2., 0.64, 0.65, 0.62, 0x6a8a33);
                for s in [-1., 1.] {
                    head(s * 0.81, 4.53, 3.43, 0.49, 0.49, 0.18, ink)
                }
                head(0., 3.98, 3.43, 1.37, 0.23, 0.18, ink)
            }
            16 => {
                head(0., 3.96, 2., 3.6, 0.56, 2.75, light);
                head(0., 4.74, 2., 2.91, 1.1, 2.53, accent);
                head(0.7, 5.51, 2., 1.7, 0.7, 1.66, accent);
                head(1.63, 5.66, 2., 0.86, 0.93, 0.88, light);
                head(0., 1.4, 0.82, 3.2, 0.71, 0.88, accent)
            }
            14 => head(0., 3.56, 2., 1., 0.55, 1., light),
            _ => (),
        }
    }
    match a.head {
        6 => {
            for s in [-1., 1.] {
                b(2.23 * s, 27.78, 4.58, 4., 2.24, 0.55, ink);
                b(2.62 * s, 28.24, 4.9, 1.65, 0.45, 0.16, 0x89e2fa)
            }
            b(0., 28., 4.65, 2., 0.55, 0.55, ink)
        }
        8 => {
            b(0., 32.8, 0., 10., 0.75, 10., ink);
            b(0., 35.6, 0., 7., 5.6, 7., ink);
            b(0., 34., 0., 7.1, 1.33, 7.1, c)
        }
        9 => {
            b(0., 29.55, 0., 8.94, 1.37, 9.25, c);
            b(4.7, 28.2, -4., 1.2, 3.8, 1.2, c);
        }
        _ => (),
    }

    match a.back {
        28 | 30 => {
            let fabric = if a.back == 30 {
                0x865130
            } else {
                tint(c, 0.67)
            };
            b(0., 18., -4.1, 8., 9.2, 3.8, fabric);
            b(0., 16.8, -6.2, 6.6, 3.7, 1., tint(fabric, 1.3));
            b(0., 21.55, -6.2, 8.35, 2.1, 1.15, tint(fabric, 0.75));
            b(0., 20., -6.95, 1.65, 2.16, 0.66, gold);
            for s in [-1., 1.] {
                b(2.85 * s, 18.5, 2.24, 1., 10., 0.54, fabric);
                if a.back == 30 {
                    b(s * 4.4, 19., -4., 1., 8.55, 1., 0xc08246);
                    b(
                        s * 4.4,
                        23.1,
                        -4.,
                        3.1,
                        1.55,
                        1.4,
                        if s < 0. { 0xa9bbc7 } else { 0x66e8e8 },
                    );
                    b(s * 4.4, 16., -4., 2., 3.5, 2., fabric);
                }
            }
        }
        29 => {
            b(1., 18., -4., 4., 10., 3.6, 0x84472d);
            for y in [13.5, 22.5] {
                b(1., y, -4., 4.4, 1.4, 4., 0xcd965b)
            }
            for j in 0..3 {
                let x = j as f32 * 1.18;
                let y = 25. + (j % 2) as f32;
                b(x, y - 2., -4., 0.43, 5., 0.43, 0xe3ab68);
                b(x, y, -4., 0.89, 1.8, 0.76, light)
            }
        }
        31 => {
            let y = 20. + t.sin();
            for s in [-1., 1.] {
                b(s * 2.7, y, -8., 5.4, 6.7, 1., 0x763ee4);
                b(s * 2.56, y, -8.6, 4.81, 5.95, 0.52, 0xffebbe);
                for j in 0..3 {
                    b(
                        s * 2.5,
                        y - 1.6 + j as f32 * 1.5,
                        -8.98,
                        3.35,
                        0.33,
                        0.25,
                        0xa27b70,
                    )
                }
            }
            b(0., y, -8.81, 0.61, 6.8, 0.76, gold)
        }
        _ => (),
    }
    for s in [-1., 1.] {
        match a.head {
            23 => {
                b(s * 3., 33.34, 1., 2.46, 2.21, 2.25, ink);
                b(s * 3.39, 34.9, 1., 1.42, 1.14, 2., ink);
                b(s * 3., 33.28, 2.2, 1.3, 1.49, 0.27, 0xff97af)
            }
            24 => {
                for j in 0..5 {
                    let q = j as f32;
                    let r = 2.1 - q * 0.36;
                    b(
                        s * (3. + q * 0.56),
                        31.84 + q * 0.91,
                        q * 0.48 - 1.,
                        r,
                        1.42,
                        r,
                        if j == 4 {
                            gold
                        } else {
                            tint(0x714887, 1. + q * 0.19)
                        },
                    )
                }
            }
            25 => {
                for j in 0..9 {
                    let u = j as f32 * 0.349;
                    b(
                        s * u.cos() * 4.55,
                        35.35 + t.sin() * 0.37,
                        s * u.sin() * 4.55,
                        1.67,
                        0.68,
                        1.67,
                        if j % 2 == 0 { gold } else { 0xffed9b },
                    )
                }
            }
            26 => {
                b(4.5 * s, 29., 0., 1.17, 6.8, 1.49, ink);
                b(s * 4.88, 27.7, 0., 1.66, 3.59, 3.3, ink);
                b(5.77 * s, 27.7, 0., 0.44, 2.54, 2.38, c);
                b(s * 2.43, 32.85, 0., 5., 1., 1.49, ink)
            }
            _ => (),
        }
    }
    if a.effect >= 32 {
        for i in 0..10 {
            let u = i as f32 * 2.4 + t * 0.42;
            let x = 12. * u.sin();
            let z = 10. * u.cos();
            let y = 2. + (i as f32 * 7. + t * 1.74) % 29.;
            match a.effect {
                32 => {
                    let r = 0.52 + 0.34 * (u * 5.).sin();
                    b(x, y, z, r, r, r, 0xfff77b)
                }
                33 => {
                    b(x, 34. - y, z, 1.12, 0.58, 0.45, 0xff9ec7);
                    b(x + 0.48, 34.42 - y, z, 0.58, 0.63, 0.68, 0xffdeef)
                }
                34 => {
                    b(x, 34. - y, z, 1.32, 0.36, 0.4, light);
                    b(x, 34. - y, z, 0.36, 1.32, 0.42, 0xa2e9ff)
                }
                _ => {
                    for s in [-1., 1.] {
                        b(x + s * 0.53, y, z, 0.82, 0.82, 0.44, 0xff638e)
                    }
                    b(x, y - 0.58, z, 1.58, 0.58, 0.43, 0xed366d);
                    b(x, y - 1.1, z, 0.72, 0.57, 0.43, 0xcf2954)
                }
            }
        }
    }
    if a.buddy != 0 {
        let x = if a.side { 13. } else { -13. };
        let y = if a.buddy == 39 {
            2.8 + 3. * (t * 1.8).sin().abs()
        } else {
            10.7 + 1.23 * t.sin()
        };
        let z = 3. + 1.2 * (t * 0.7).cos();
        match a.buddy {
            39 => {
                b(x, y, z, 5.3, 4.42, 5., 0x55c95b);
                b(x, y + 1.98, z, 5.12, 0.59, 5.1, 0xaffd93);
                b(x, y - 1., z + 2.55, 1.22, 0.5, 0.35, 0x1c643e)
            }
            40 => {
                b(x, y, z, 3.7, 4.48, 3.62, 0x543b58);
                for s in [-1., 1.] {
                    b(x + s * 1.61, y + 2.58, z, 1.4, 1.9, 1., ink);
                    for j in 0..4 {
                        let q = j as f32;
                        b(
                            x + s * (2.2 + q),
                            y + q * (t * 3.).sin(),
                            z,
                            1.14,
                            3.45 - q * 0.53,
                            0.68,
                            0x382843,
                        )
                    }
                }
            }
            41 => {
                b(x, y, z, 4.8, 3.8, 5.64, gold);
                for d in [-1.7, 0.21] {
                    b(x, y, z + d, 4.92, 3.94, 1.05, 0x53322a)
                }
                for s in [-1., 1.] {
                    b(
                        x + 2. * s,
                        y + 2.6 + (t * 6.).sin() * 0.66,
                        z,
                        3.,
                        0.46,
                        2.25,
                        0xb6f8ff,
                    );
                    b(x + 1.47 * s, y + 2.16, z + 2., 0.54, 1.35, 0.48, ink)
                }
            }
            _ => {
                for j in -3i32..=3 {
                    let r = 4.5 - j.abs() as f32 * 1.23;
                    b(x, y + j as f32, z, r, 1., r, tint(c, 1. + j as f32 * 0.14))
                }
                b(x - 1., y + 0.62, z + 1.87, 0.57, 1.56, 0.65, light)
            }
        }
        if a.buddy != 42 {
            for s in [-1., 1.] {
                b(
                    x + s * 1.08,
                    y + 0.37,
                    z + match a.buddy {
                        39 => 2.55,
                        40 => 1.89,
                        _ => 2.88,
                    },
                    0.81,
                    1.,
                    0.33,
                    if a.buddy == 40 { 0xffb182 } else { ink },
                )
            }
        }
    }
    if avatar && a.steps != 0 {
        for i in 0..9 {
            let u = i as f32 * 2.4;
            let q = (i as f32 / 9. + t * 0.2) % 1.;
            match a.steps {
                36 => b(
                    (i % 2) as f32 * 4. - 2.,
                    0.28,
                    -q * 16.,
                    1.92,
                    0.32,
                    2.52,
                    c,
                ),
                37 => b(
                    5. * u.sin(),
                    q * 4.,
                    u.cos() * 4.,
                    1. - q,
                    1. - q,
                    1. - q,
                    0xc0ad99,
                ),
                _ => b(
                    8. * u.sin(),
                    0.55 + (t * 1.66).sin().abs() * 4.,
                    8. * u.cos(),
                    0.76,
                    0.84,
                    0.78,
                    c,
                ),
            }
        }
    }
    if a.effect == 7 {
        for i in 0..13 {
            let a = i as f32 * 2.39 + t * 0.5;
            let r = 0.36 + 0.24 * (a * 3.).sin();
            b(
                11. * a.sin(),
                (i as f32 * 7. + t * 2.) % 33.,
                8. * a.cos(),
                r,
                r,
                r,
                if i % 2 == 0 { gold } else { light },
            )
        }
    }
    if let Some(slim) = skin {
        mannequin(&mut out, slim)
    }
    regalia(&mut out, a.head, c);
    if a.back == 4 {
        united_cape(&mut out, t, motion);
    }
    wings(&mut out, a.back, t, motion);
    out
}
pub const FACES: [[usize; 4]; 6] = [
    [0, 2, 6, 4],
    [1, 5, 7, 3],
    [0, 4, 5, 1],
    [2, 3, 7, 6],
    [0, 1, 3, 2],
    [4, 6, 7, 5],
];
pub fn points(v: Cube) -> [Point; 8] {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| v.pos[j] + v.dim[j] * if i & (1 << j) == 0 { -0.5 } else { 0.5 })
    })
}
#[cfg(test)]
pub fn project(look: Look, t: f32, angle: f32, mut emit: impl FnMut([[f32; 2]; 4], u32)) {
    preview(look, t, angle, None, |q, c, _| emit(q, c))
}
pub fn preview(
    look: Look,
    t: f32,
    angle: f32,
    skin: Option<bool>,
    mut emit: impl FnMut([[f32; 2]; 4], u32, Option<UV>),
) {
    let (sn, cs) = angle.sin_cos();
    let tilt = 0.135;
    let mut shapes = model(look, t, true, skin, 0.28);
    let depth = |p: Point| p[2] * cs - p[0] * sn + p[1] * tilt;
    shapes.sort_by(|a, b| depth(a.pos).total_cmp(&depth(b.pos)));
    for v in shapes {
        if let Some(face) = v.face {
            let q = face.map(|[x, y, z]| [x * cs + z * sn, -y + tilt * (z * cs - x * sn)]);
            let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1])
                - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
            if look.back == 4 || area < 0. {
                emit(q, v.color, None);
            }
            continue;
        }
        let corners = points(v).map(|[x, y, z]| [x * cs + z * sn, -y + tilt * (z * cs - x * sn)]);
        for (i, s) in [
            (if sn > 0. { 0 } else { 1 }, 0.74),
            (if cs > 0. { 5 } else { 4 }, 1.),
            (3, 1.22),
        ] {
            if let Some((uv, dim)) = v.skin {
                let (ids, coords) = texture(uv, dim, i);
                emit(ids.map(|j| corners[j]), tint(0xffffff, s), Some(coords))
            } else {
                emit(FACES[i].map(|j| corners[j]), tint(v.color, s), None)
            }
        }
    }
}
#[cfg(test)]
#[test]
fn studio_choices() {
    let mut look = Look::default();
    for i in [0, 1, 6, 7, 3, 9] {
        look.toggle(i);
    }
    assert!(
        look.pet
            && look.active(3)
            && !look.active(1)
            && look.active(9)
            && !look.active(6)
            && look.effect == 7
    );
    assert_eq!(Look::decode(look.encode()), look);
    for n in 0..36 {
        project(look, 1., n as f32 * 0.175, |ps, _| {
            assert!(ps.iter().flatten().all(|v| v.is_finite() && v.abs() < 40.))
        })
    }
}
#[test]
fn gecko_animation_and_bounds() {
    assert!(mood(10.2).blink && !mood(11.).blink);
    assert_eq!(mood(34.).yawn, 1.);
    assert_eq!(mood(48.).sleep, 1.);
    assert!(mood(48.).blink);
    assert_eq!(mood(7.).tongue, 1.);
    assert!(mood(15.).turn > 0.9 && mood(24.).turn < -0.9);
    for kind in 0..ITEMS.len() {
        let mut a = Look::default();
        a.toggle(kind);
        a.size = 2;
        for (i, t) in [0., 7., 15., 24., 34., 48., 55., 60.]
            .into_iter()
            .enumerate()
        {
            project(a, t, i as f32 * 0.8, |q, _| {
                for [x, y] in q {
                    assert!(
                        x.abs() < 28.5 && (-40.5..3.).contains(&y),
                        "{} {x} {y}",
                        ITEMS[kind]
                    );
                }
            });
        }
    }
}

#[test]
fn shoulder_fit_mirrors_and_accounts_for_slim_skins() {
    for slim in [false, true] {
        let look = Look {
            pet: true,
            ..Default::default()
        };
        let left = fitted(look, 0., false, None, 0., slim);
        let right = fitted(Look { side: true, ..look }, 0., false, None, 0., slim);
        assert_eq!(left[0].pos[0], if slim { 5.85 } else { 6.18 });
        for (a, b) in left.iter().zip(right.iter()) {
            assert_eq!(a.pos[0], -b.pos[0]);
        }
    }
}
