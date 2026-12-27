type UV = [[f32; 2]; 4];
fn mannequin(out: &mut Vec<Cube>, slim: bool) {
    let w = if slim { 3. } else { 4. };
    for (pos, dim, base, overlay) in [
        ([0., 28., 0.], [8., 8., 8.], [0., 0.], [32., 0.]),
        ([0., 18., 0.], [8., 12., 4.], [16., 16.], [16., 32.]),
        (
            [-4. - w / 2., 18., 0.],
            [w, 12., 4.],
            [40., 16.],
            [40., 32.],
        ),
        ([4. + w / 2., 18., 0.], [w, 12., 4.], [32., 48.], [48., 48.]),
        ([-2., 6., 0.], [4., 12., 4.], [0., 16.], [0., 32.]),
        ([2., 6., 0.], [4., 12., 4.], [16., 48.], [0., 48.]),
    ] {
        for (uv, pad) in [(base, 0.), (overlay, if pos[1] == 28. { 1. } else { 0.5 })] {
            out.push(Cube {
                pos,
                dim: dim.map(|v| v + pad),
                color: 0xffffff,
                face: None,
                skin: Some((uv, dim)),
            })
        }
    }
}
fn texture([u, v]: [f32; 2], [w, h, d]: Point, face: usize) -> ([usize; 4], UV) {
    let (ids, x, y, a, b) = match face {
        0 => ([2, 0, 4, 6], u, v + d, d, h),
        1 => ([7, 5, 1, 3], u + d + w, v + d, d, h),
        3 => ([2, 6, 7, 3], u + d, v, w, d),
        4 => ([3, 1, 0, 2], u + d + w + d, v + d, w, h),
        _ => ([6, 4, 5, 7], u + d, v + d, w, h),
    };
    (
        ids,
        [[x, y], [x, y + b], [x + a, y + b], [x + a, y]].map(|q| q.map(|n| n / 64.)),
    )
}
#[test]
fn skin_layout() {
    for slim in [false, true] {
        let mut v = vec![];
        mannequin(&mut v, slim);
        assert_eq!(v.len(), 12);
        assert_eq!(v[4].dim[0], if slim { 3. } else { 4. });
        for c in v {
            let (uv, dim) = c.skin.unwrap();
            for face in [0, 1, 3, 4, 5] {
                assert!(
                    texture(uv, dim, face)
                        .1
                        .iter()
                        .flatten()
                        .all(|n| (0.0..=1.).contains(n))
                )
            }
        }
    }
    assert_eq!(texture([0., 0.], [8.; 3], 5).1[0], [0.125; 2]);
}
