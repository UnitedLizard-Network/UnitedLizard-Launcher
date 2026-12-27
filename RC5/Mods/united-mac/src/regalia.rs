// Rows of matching pixels are submitted as one strip, including in the shared preview.
fn pixel_runs(rows: &[&str], mut run: impl FnMut(usize, usize, usize, u8)) {
    for (y, line) in rows.iter().enumerate() {
        let bytes = line.as_bytes();
        let mut x = 0;
        while x < bytes.len() {
            let start = x;
            let code = bytes[x];
            x += 1;
            while x < bytes.len() && bytes[x] == code {
                x += 1;
            }
            if code != b'.' {
                run(y, start, x, code);
            }
        }
    }
}

fn united_cape(out: &mut Vec<Cube>, time: f32, motion: f32) {
    // Gold-edged shield, emerald gecko with splayed toes and a curled tail.
    let cloth = [
        "abbcccccccccccccccbba",
        "acYYbbbbbbbbbbbbbYYca",
        "abbbbbbccYYYccbbbbbba",
        "abbbcYYYgggggYYYcbbba",
        "acYYgggggdddgggggYYca",
        "aYggdddddddddddddggYa",
        "aYgdddddddHHHLddddgYa",
        "aYgdHdddHHLHHLHdddgYa",
        "aYgHHHddHL0HH0LdddgYa",
        "aYgdHLddgLLLLLgdddgYa",
        "aYgdgLLgddgLLgddHdgYa",
        "aYgdddLLLgLLLgddHHgYa",
        "aYgddddgLLLHLggLLHgYa",
        "aYgddddgLHLLgLLgddgYa",
        "aYgddddLLHLgddddddgYa",
        "aYgdddLgLLLgddddddgYa",
        "aYgdHLgggLLLgddHLdgYa",
        "aYgHHHdddgLLLgLLHHgYa",
        "aYgdHdddddgLLLgddHgYa",
        "aYgddddddddgLLLdddgYa",
        "acYgdddLLLddgLLddgYca",
        "abYgddLgddLdgLLddgYba",
        "abcYgdLgdddgLLddgYcba",
        "abbcYgdLLLLLgddgYcbba",
        "abbbcYgddggdddgYcbbba",
        "abbbbcYYgdddgYYcbbbba",
        "abbbbbbcYYgYYcbbbbbba",
        "abbbbbbbbcYcbbbbbbbba",
        "acYYbbbbbbYbbbbbbYYca",
        "abbcYYYYYYYYYYYYYcbba",
        "aabbbcccccccccccbbbaa",
    ];
    let pos = |col: usize, row: usize| {
        let v = row as f32 / cloth.len() as f32;
        let x = (10.5 - col as f32) * 0.5;
        let sway = v * (0.32 * (time * 0.83 - v * 1.7).sin());
        [
            x + sway,
            23.8 - v * 16.,
            -2.72 - v * (2.9 + motion.clamp(0., 1.) * 4.3) - v * v * (time - v * 2.).sin() * 0.82,
        ]
    };
    pixel_runs(&cloth, |y, l, r, k| {
        let color = match k {
            b'a' => 0x100f24,
            b'b' => 0x282046,
            b'c' => 0x614173,
            b'Y' => 0xffcc5c,
            b'd' => 0x102436,
            b'g' => 0x096252,
            b'H' => 0xe1ff91,
            b'L' => 0x62dc50,
            b'0' => 0x080c1a,
            _ => unreachable!(),
        };
        panel(
            out,
            [pos(l, y), pos(l, y + 1), pos(r, y + 1), pos(r, y)],
            color,
        );
    });
}

fn regalia(out: &mut Vec<Cube>, kind: usize, gem: u32) {
    let mut block = |x, y, z, w, h, d, color| {
        out.push(Cube {
            pos: [x, y, z],
            dim: [w, h, d],
            color,
            face: None,
            skin: None,
        })
    };
    let (bronze, gold, shine) = (0x994518, 0xffb52b, 0xffed96);
    if kind == 5 {
        // Open circlet with four stepped points and inset, faceted stones.
        for side in [-1., 1.] {
            for axis in [false, true] {
                let mut strip = |x: f32, y, z: f32, w, h, d, col| {
                    if axis {
                        block(z * side, y, x, d, h, w, col)
                    } else {
                        block(x, y, z * side, w, h, d, col)
                    }
                };
                strip(0., 31.65, 4.55, 9.8, 0.55, 0.72, bronze);
                strip(0., 32.28, 4.54, 9.75, 0.76, 0.71, gold);
                strip(0., 32.83, 4.54, 9.75, 0.36, 0.71, shine);
                for sign in [-1., 1.] {
                    strip(sign * 3.89, 33.34, 4.54, 1.34, 0.82, 0.71, gold);
                    strip(sign * 4.22, 34.03, 4.54, 0.68, 0.58, 0.71, shine);
                    strip(sign * 2.7, 32.27, 4.94, 0.51, 0.52, 0.14, 0xb32150);
                }
                strip(0., 33.37, 4.54, 3., 0.74, 0.72, gold);
                strip(0., 34.02, 4.54, 1.74, 0.6, 0.72, gold);
                strip(0., 34.71, 4.54, 0.64, 0.79, 0.72, shine);
                strip(0., 32.76, 5., 1.89, 1.9, 0.28, bronze);
                strip(0., 32.76, 5.19, 1.4, 1.44, 0.23, tint(gem, 0.55));
                strip(-0.15, 32.94, 5.34, 1.08, 1.05, 0.13, gem);
                strip(-0.44, 33.22, 5.45, 0.42, 0.42, 0.13, 0xfffee4);
            }
        }
    } else if kind == 27 {
        let (ink, navy, red, ivory) = (0x130f23, 0x302640, 0xb32740, 0xfff1cc);
        block(0., 32.04, 0., 10.4, 0.82, 9.8, ink);
        block(0., 33.18, 0., 8.7, 1.62, 8.5, navy);
        block(0., 34.52, 0., 7.4, 1.16, 7.3, ink);
        block(0., 32.83, 0., 9.2, 0.72, 9., red);
        for side in [-1., 1.] {
            block(side * 5.31, 32.51, 0., 1.35, 1.2, 9.5, ink);
            block(side * 5.54, 33.38, 0., 0.93, 0.58, 9.5, gold);
            block(side * 4.9, 33.29, -4.24, 2.1, 1.64, 0.88, navy);
            block(side * 4.9, 34.28, -4.24, 2.1, 0.44, 0.88, gold);
        }
        // Embroidered skull on the upturned front brim.
        let brim = [
            ".........YYYYY.........",
            ".......YYnnnnnYY.......",
            ".....YYnnWWWWWnnYY.....",
            "....YnnnWWWWWWWnnnY....",
            "YY.YnnnnWnnWnnWnnnnY.YY",
            "nnYnnnnnWWWWWWWnnnnnYnn",
            "nnnnnnWnnWnWnWnnWnnnnnn",
            ".nnnnnnWWWnnnWWWnnnnnn.",
            "..nnnnnnnnWWWnnnnnnnn..",
            "...nnnnWWWnnnWWWnnnn...",
            "....nnWnnnnnnnnnWnn....",
            "....rrrrrrrrrrrrrrr....",
        ];
        pixel_runs(&brim, |y, l, r, k| {
            let c = match k {
                b'Y' => gold,
                b'W' => ivory,
                b'r' => red,
                _ => ink,
            };
            block(
                (l + r) as f32 * 0.285 - 6.555,
                36.98 - y as f32 * 0.48,
                5.02,
                (r - l) as f32 * 0.57,
                0.48,
                0.62,
                c,
            );
        });
        // Scarlet plume and a brass pin on the wearer's left.
        for j in 0..6 {
            let i = j as f32;
            block(
                4.35 + i * 0.51,
                33.94 + i * 0.82,
                4.41,
                if j == 5 { 0.72 } else { 1.35 },
                0.87,
                0.54,
                red,
            );
            block(
                4.74 + i * 0.51,
                34.1 + i * 0.82,
                4.77,
                0.5,
                0.84,
                0.2,
                0xff6950,
            );
        }
        block(4.53, 33.98, 5.48, 1.26, 1.24, 0.42, gold);
        block(4.53, 33.98, 5.78, 0.74, 0.72, 0.23, gem);
    }
}

#[test]
fn cape_complete_rows_and_motion() {
    let mut out = vec![];
    united_cape(&mut out, 0., 0.);
    let mut widths = [0.; 31];
    for item in &out {
        let face = item.face.unwrap();
        let row = ((23.8 - face[0][1]) * 31. / 16.).round() as usize;
        widths[row] += face[0][0] - face[3][0];
    }
    assert!(widths.iter().all(|w| (w - 10.5).abs() < 0.001));
    for color in [0x62dc50, 0xffcc5c] {
        assert!(out.iter().any(|c| c.color == color));
    }
    let mut moving = vec![];
    united_cape(&mut moving, 1., 1.);
    assert_ne!(out.last().unwrap().face, moving.last().unwrap().face);
}
