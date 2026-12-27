// Hand-drawn half wings, from shoulder (left) to tip (right).
// Pixels are aligned in bind space. Adjacent columns share their animated edge.
fn wing_art(kind: usize) -> Option<(&'static [&'static str], [u32; 6])> {
    Some(match kind {
        1 => (
            &[
                "...........55",
                "..........54....55",
                ".........544..554",
                "........544444433330",
                ".......54300000003330",
                "......5430123100000330",
                ".....54301223101210030",
                "....54301223310122100",
                "...543012223310122210",
                "..5430122233101122210",
                ".54301222233101222110",
                "543012222331012210010",
                "43012222331012100..10",
                "3012222331012100....0",
                "01211133101210......0",
                "0110013101110",
                "00..03101000",
                "....31000",
                "....30",
                "....0",
            ],
            [0x20132f, 0x542681, 0x9445db, 0x351b58, 0xdf9cff, 0xffe2fe],
        ),
        2 => (
            &[
                "...................5",
                "..............5...54",
                ".............54..543",
                ".........5..543.5431",
                "........54.54315431",
                ".......543543154315",
                "......5435431543154",
                ".....54354315431543",
                "....543543154315431",
                "...543543154315431",
                "..543543154315431.5",
                ".543543154315431.54",
                "5435431543154311543",
                "435431543154315431",
                "32331543154315431",
                "2111543154315431",
                "1..143154315431",
                "...13.14315431",
                "...1..13.1431",
                "......1..131",
                ".........11",
            ],
            [0x113360, 0x21418b, 0x4255ae, 0x339bed, 0x7decfa, 0xf2ffff],
        ),
        3 => (
            &[
                "...................55",
                "................55443",
                ".............55444331",
                "..........5544433311",
                ".........544333111.54",
                ".......55433111555443",
                "......54311155444331",
                ".....54315544433311",
                "....5431544333111.54",
                "...54315433111555443",
                "..54315431154444331",
                ".54315431554433311",
                "543154315433311.54",
                "432143154311155443",
                "32113154315544331",
                "21.1154315443311",
                "1...1431543311",
                "....13154311",
                "....1.1431",
                "......131",
            ],
            [0x4c1b19, 0x72331d, 0xc05814, 0xef9224, 0xffcf48, 0xfff4b2],
        ),
        18 => (
            &[
                "...................55",
                ".................5545",
                "..............5554431",
                "............55544331",
                ".........555544331155",
                ".......55544433115554",
                ".....5554443311555443",
                "....5544433155544431",
                "...55443315554433115",
                "..554435544443315554",
                ".5544355444331554431",
                "5544355443315544311",
                "5443544331554431155",
                "4335433155443115543",
                "335433154431154431",
                "1133154431154431",
                "..115443154431",
                "...144315431",
                "...1315431",
                ".....1431",
                ".....11",
            ],
            [0x352958, 0x566299, 0x8792c9, 0xaabceb, 0xd3e7ff, 0xfffaff],
        ),
        19 => (
            &[
                ".........5.......5",
                "........54......54",
                ".......543.....543",
                ".......43000000430",
                "......4304444433000",
                ".....43033100333300",
                "....4303321002333300",
                "...43033221002223330",
                "..4303332210022223300",
                ".43033322100222112330",
                "430333322100221001230",
                "303333221002210..0120",
                "03223322100210....010",
                "0212322100210......00",
                "01.022210210........0",
                "0...02210210",
                "....0121010",
                ".....01000",
                "......040",
                "......05",
                ".......5",
            ],
            [0x200f25, 0x651433, 0xb51e40, 0xec3841, 0xff873d, 0xffe5a1],
        ),
        20 => (
            &[
                "...........44",
                "..........43000",
                ".........43232300",
                "........43221222300",
                ".......4322101222230",
                "......432211011122230",
                ".....43221110100112230",
                "....43221101010.001120",
                "...43221110100....0010",
                "..43221101100.......00",
                ".43221101110.........0",
                "43221101110",
                "3221101110",
                "211001110",
                "100.0110",
                "0....00",
                ".....0",
            ],
            [0x110e21, 0x342643, 0x644371, 0x946094, 0xd79db8, 0xffd0c0],
        ),
        21 => (
            &[
                "...............0000",
                "............00005500",
                "..........0050033000",
                "........003003343050",
                ".......0330344443000",
                "......0330344433030",
                ".....03303443303300",
                "....03303433033300",
                "...03303330333000",
                "..0330330333000",
                ".022022022000",
                "00000000000000",
                ".02202203333300",
                "..02203304444300",
                "...02303304443050",
                "....0230330333000",
                "....002303303050",
                ".....0500300000",
                "......00000",
                "........00",
                "........0",
            ],
            [0x20152d, 0x86334e, 0xd9462b, 0xff7f28, 0xffc448, 0xfff0cc],
        ),
        22 => (
            &[
                "..................54",
                "................5431",
                "............5..5431",
                "...........54.5431..4",
                "..........5435431..43",
                ".........5431431..431",
                "........5431431..431",
                ".......5431431.5431",
                "......5431431.5431..4",
                ".....5431431.5431..43",
                "....5431431.5431..43",
                "...5431431.5431.543",
                "..5431431.5431.543",
                ".5431431.5431.543",
                "5431431.5431.543",
                "431431.5431.543",
                "31431.5431.543",
                "1431.5431.543",
                "131.5431.543",
                ".1.5431.543",
                "...431.543",
                "...31.543",
                ".....431",
                ".....31",
            ],
            [0x0d1021, 0x161628, 0x32224f, 0x482177, 0xab42ff, 0x6cf8da],
        ),
        _ => return None,
    })
}

fn panel(out: &mut Vec<Cube>, face: [Point; 4], color: u32) {
    out.push(Cube {
        pos: std::array::from_fn(|i| face.iter().map(|p| p[i]).sum::<f32>() * 0.25),
        dim: [0.1; 3],
        color,
        face: Some(face),
        skin: None,
    });
}

// Half-thickness in texels. Raised ribs, feather shafts and leading edges
// share the surface of the thinner material between them.
fn relief(kind: usize, code: u8) -> f32 {
    if code == b'.' {
        return 0.;
    }
    let strong = match kind {
        1 | 19 | 20 => code >= b'3' || code == b'0',
        21 => code == b'0',
        _ => code >= b'4',
    };
    match (kind, strong) {
        (21, true) => 0.95,
        (21, false) => 0.62,
        (1 | 19 | 20, true) => 1.48,
        (1 | 19 | 20, false) => 0.81,
        (_, true) => 1.35,
        (_, false) => 0.94,
    }
}
fn wings(out: &mut Vec<Cube>, kind: usize, t: f32, motion: f32) {
    let Some((art, colors)) = wing_art(kind) else {
        return;
    };
    let width = art.iter().map(|s| s.len()).max().unwrap();
    let pixel = if kind == 21 { 0.87 } else { 1. };
    let root = art.iter().position(|row| !row.starts_with('.')).unwrap();
    let top = 21.5 + root as f32 * pixel;
    let spread = motion.clamp(0., 1.);
    let beat = t * match kind {
        20 => 1.55,
        21 => 1.85,
        _ => 0.78,
    };
    let mut joints = [[0.; 3]; 24];
    for (x, joint) in joints.iter_mut().take(width + 1).enumerate() {
        let u = x as f32 / width as f32;
        let wave = (beat - u * 1.3).sin();
        let angle = 0.46 - 0.31 * spread
            + wave * (1. - 0.75 * spread) * if kind == 21 { 0.37 } else { 0.15 };
        let reach = x as f32 * pixel;
        *joint = [
            1.8 + reach * angle.cos(),
            u * (wave * (1.35 - spread * 0.95) + spread * 0.7 - if kind == 22 { 1.25 } else { 0. }),
            -3.85 - reach * angle.sin() - 2. * u * u,
        ];
    }
    let at = |x: usize, y: usize| {
        art.get(y)
            .and_then(|row| row.as_bytes().get(x))
            .copied()
            .unwrap_or(b'.')
    };
    let point = |x: usize, y: usize, d: f32| {
        let [a, b, c] = joints[x];
        [a, top - y as f32 * pixel + b, c + d]
    };
    let mut pair = |mut q: [Point; 4], color| {
        panel(out, q, color);
        q.reverse();
        panel(out, q.map(|[x, y, z]| [-x, y, z]), color);
    };
    for x in 0..width {
        let mut y = 0;
        while y < art.len() {
            let code = at(x, y);
            let start = y;
            y += 1;
            while y < art.len() && at(x, y) == code {
                y += 1;
            }
            if code == b'.' {
                continue;
            }
            let d = relief(kind, code);
            let color = colors[(code - b'0') as usize];
            let surface = |z| {
                [
                    point(x, start, z),
                    point(x, y, z),
                    point(x + 1, y, z),
                    point(x + 1, start, z),
                ]
            };
            pair(surface(d), color);
            let mut rear = surface(-d);
            rear.reverse();
            pair(rear, color);
            // Emit only exposed walls. Depth changes have a ledge on both sides.
            for row in start..y {
                let corners = [(x, row), (x, row + 1), (x + 1, row + 1), (x + 1, row)];
                for (i, (nx, ny)) in [
                    (x.wrapping_sub(1), row),
                    (x, row + 1),
                    (x + 1, row),
                    (x, row.wrapping_sub(1)),
                ]
                .into_iter()
                .enumerate()
                {
                    let adjacent = relief(kind, at(nx, ny));
                    if adjacent >= d {
                        continue;
                    }
                    let (l, m) = corners[i];
                    let (r, n) = corners[(i + 1) % 4];
                    let wall = |a, b| {
                        [
                            point(l, m, a),
                            point(l, m, b),
                            point(r, n, b),
                            point(r, n, a),
                        ]
                    };
                    let edge = tint(color, [0.78, 0.6, 0.78, 1.12][i]);
                    if adjacent == 0. {
                        pair(wall(d, -d), edge)
                    } else {
                        pair(wall(d, adjacent), edge);
                        pair(wall(-adjacent, -d), edge)
                    }
                }
            }
        }
    }
    // Shoulder sockets connect even the thin butterfly membrane to the jacket.
    for sign in [-1., 1.] {
        out.push(Cube {
            pos: [sign * 2.35, 20.55, -2.95],
            dim: [1.6, 2.4, 1.9],
            color: colors[1],
            face: None,
            skin: None,
        });
    }
}
#[test]
fn pixel_wings_mirror_and_move() {
    for &kind in GROUPS14[1].1 {
        let mut out = vec![];
        wings(&mut out, kind, 0., 0.);
        let faces = &out[..out.len() - 2];
        assert!(!faces.is_empty() && faces.len() % 2 == 0);
        let mut thick = false;
        for pair in faces.chunks_exact(2) {
            let mut q = pair[0].face.unwrap();
            thick |= (q[0][2] - q[1][2]).abs() > 1.1 && q[0][0] == q[1][0] && q[0][1] == q[1][1];
            q.reverse();
            assert_eq!(pair[0].color, pair[1].color);
            assert_eq!(q.map(|[a, b, c]| [-a, b, c]), pair[1].face.unwrap());
        }
        assert!(thick);
        let mut moved = vec![];
        wings(&mut moved, kind, 1., 1.);
        assert_ne!(out[0].face, moved[0].face);
        assert_eq!(out[0].face.unwrap()[0], moved[0].face.unwrap()[0]);
        assert_eq!(out.last().unwrap().pos, moved.last().unwrap().pos);
    }
}
