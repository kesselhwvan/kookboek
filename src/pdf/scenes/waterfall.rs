//! Dranken: a waterfall between layered rocks, falling into a clear pool.

use super::prelude::*;

/// Where the rock wall meets the pool.
fn bottom_of_rock() -> f64 {
    246.0
}

pub(super) fn waterfall(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(29);
    const H: f64 = 168.0;
    let rock = (156, 146, 134);
    let deep = mix(tint, (40, 112, 128), 0.5);
    let fall = mix(tint, WHITE, 0.35);
    let foam = (250, 253, 253);

    // An evening sky with the moon rising, so the snow stands out.
    gradient(
        pen,
        TOP + 3.0,
        H,
        &[mix(tint, WHITE, 0.92), (176, 198, 226), (150, 176, 214)],
    );
    pen.circles((214, 226, 240), &[((150.0, 136.0), 8.5)]);
    pen.circles((252, 248, 228), &[((150.0, 136.0), 6.0)]);

    // High mountains in the distance, their tops covered in snow.
    let peaks = [
        (-10.0, 150.0),
        (28.0, 132.0),
        (62.0, 150.0),
        (100.0, 127.0),
        (140.0, 148.0),
        (178.0, 130.0),
        (220.0, 150.0),
    ];
    let mut ridge: Vec<Point> = peaks.to_vec();
    ridge.extend([(220.0, H), (-10.0, H)]);
    pen.fill((132, 150, 176), &ridge);
    for i in 1..peaks.len() - 1 {
        let (p, l, r) = (peaks[i], peaks[i - 1], peaks[i + 1]);
        if p.1 > 136.0 {
            continue;
        }
        // Snow down to 10 mm below the top, with a ragged lower edge.
        let depth = 10.0;
        let along = |q: Point| (p.0 + (q.0 - p.0) * depth / (q.1 - p.1), p.1 + depth);
        let (a, b) = (along(l), along(r));
        let mut cap = vec![a, p, b];
        for k in 1..6 {
            let t = f64::from(k) / 6.0;
            cap.push((
                b.0 + (a.0 - b.0) * t,
                b.1 - if k % 2 == 0 { 0.5 } else { 3.0 },
            ));
        }
        pen.fill(WHITE, &cap);
    }
    // Wooded hills in front of them.
    let hill = |x: f64| 157.0 + 4.0 * (x / 19.0).sin() + 2.5 * (x / 7.0).cos();
    pen.fill((146, 176, 150), &below(hill));
    let mut x = 2.0;
    while x < PAGE_WIDTH {
        pine(
            pen,
            (x, hill(x) + 3.0),
            rng.range(6.0, 10.0),
            (92, 132, 104),
        );
        x += rng.range(3.0, 6.0);
    }

    // The rock wall, with a gap in the middle where the water falls.
    let lip = 157.0;
    let top = |x: f64| {
        let side = (((x - 105.0).abs() - 16.0) / 30.0).clamp(0.0, 1.0);
        lip - 12.0 * side * side * (3.0 - 2.0 * side) + 1.6 * (x / 5.0).sin() * side
    };
    pen.fill(rock, &below_fine(top, 1.0));
    // Layers of rock with jagged edges, alternating in tone; each with a
    // light upper rim and a dark line of shade above it.
    let mut base = 163.0;
    let mut rims = Vec::new();
    for row in 0..9 {
        let phase = rng.range(0.0, 6.0);
        let tilt = rng.range(-0.025, 0.025);
        let jag: Vec<f64> = (0..=72).map(|_| rng.range(-1.3, 1.3)).collect();
        // Right of the water the layers have slipped down a little.
        let edge = |x: f64| {
            let fault = if x > 105.0 { 3.5 } else { 0.0 };
            (base
                + fault
                + tilt * (x - 105.0)
                + 2.2 * (x / 14.0 + phase).sin()
                + jag[((x / 3.0) as usize).min(72)])
            .max(top(x) + 2.0)
        };
        let tone = if row % 2 == 0 {
            mix(rock, WHITE, 0.12)
        } else {
            mix(rock, BLACK, 0.05)
        };
        pen.fill(tone, &below_fine(edge, 3.0));
        let rim: Vec<Point> = (0..=70)
            .map(|i| f64::from(i) * 3.0)
            .map(|x| (x, edge(x) + 0.5))
            .collect();
        pen.line(mix(rock, WHITE, 0.4), 0.5, &rim);
        let shade: Vec<Point> = rim.iter().map(|&(x, y)| (x, y - 1.0)).collect();
        pen.line(mix(rock, BLACK, 0.3), 0.45, &shade);
        rims.extend(
            rim.into_iter()
                .filter(|p| p.1 > top(p.0) + 6.0 && p.1 < 238.0),
        );
        base += rng.range(8.0, 12.5);
    }
    // The gorge around the water lies in shade.
    for side in [-1.0, 1.0] {
        let mut gorge: Vec<Point> = (0..=12)
            .map(|i| {
                let y = lip + (bottom_of_rock() - lip) * f64::from(i) / 12.0;
                (
                    105.0
                        + side
                            * (16.0 + 7.0 * (f64::from(i) * 1.7).sin().abs() + f64::from(i) * 0.8),
                    y,
                )
            })
            .collect();
        gorge.extend([
            (105.0 + side * 12.0, bottom_of_rock()),
            (105.0 + side * 12.0, lip),
        ]);
        pen.fill(mix(rock, BLACK, 0.2), &gorge);
    }
    // Cracks running down the rock.
    for _ in 0..16 {
        let mut x = rng.range(0.0, PAGE_WIDTH);
        if (x - 105.0).abs() < 26.0 {
            continue;
        }
        let mut y = rng.range(top(x) + 4.0, 230.0);
        let mut crack = vec![(x, y)];
        for _ in 0..(rng.range(3.0, 6.0) as usize) {
            x += rng.range(-1.6, 1.6);
            y += rng.range(2.5, 5.0);
            crack.push((x, y));
        }
        pen.line(mix(rock, BLACK, 0.35), 0.4, &crack);
    }
    // Moss and small plants on some of the ledges.
    for _ in 0..14 {
        let (x, y) = rims[(rng.range(0.0, rims.len() as f64) as usize).min(rims.len() - 1)];
        if (x - 105.0).abs() > 26.0 {
            let r = rng.range(1.3, 2.4);
            crown(pen, &mut rng, (x, y - 0.8), r, mix(GRASS, rock, 0.2));
        }
    }
    // Grass along the top edge of the rocks.
    pen.line(
        mix(GRASS, tint, 0.15),
        1.4,
        &curve(|x| top(x) + 0.5)
            .into_iter()
            .filter(|p| (p.0 - 105.0).abs() > 16.0)
            .collect::<Vec<_>>(),
    );
    // Plants and pines along the top of the rocks.
    for _ in 0..22 {
        let x = rng.range(0.0, PAGE_WIDTH);
        if (x - 105.0).abs() > 20.0 {
            let r = rng.range(2.5, 5.0);
            crown(
                pen,
                &mut rng,
                (x, top(x) + r * 0.4),
                r,
                mix(GRASS, tint, 0.15),
            );
        }
    }
    for (x, height) in [
        (6.0, 14.0_f64),
        (14.0, 18.0),
        (22.0, 20.0),
        (31.0, 15.0),
        (42.0, 12.0),
        (52.0, 16.0),
        (64.0, 12.0),
        (74.0, 10.0),
        (140.0, 11.0),
        (150.0, 14.0),
        (162.0, 16.0),
        (172.0, 22.0),
        (184.0, 16.0),
        (194.0, 19.0),
        (204.0, 14.0),
    ] {
        pine(
            pen,
            (x, top(x) + 2.0),
            height.min(top(x) + 2.0 - TOP),
            (64, 106, 82),
        );
    }

    // The waterfall: a sheet of water that widens as it falls, with streaks.
    let left = |y: f64| 90.0 - (y - lip) * 0.07;
    let right = |y: f64| 120.0 + (y - lip) * 0.07;
    let bottom = 244.0;
    let mut sheet: Vec<Point> = (0..=10)
        .map(|i| f64::from(i) / 10.0)
        .map(|t| (left(lip) + 30.0 * t, lip - 1.2 * (PI * t).sin()))
        .collect();
    sheet.extend([(right(bottom), bottom), (left(bottom), bottom)]);
    pen.fill(fall, &sheet);
    for _ in 0..56 {
        let y0 = rng.range(lip, bottom - 12.0);
        let y1 = (y0 + rng.range(10.0, 45.0)).min(bottom);
        let t = rng.range(0.04, 0.96);
        let color = if rng.chance(0.65) {
            foam
        } else {
            mix(tint, deep, 0.25)
        };
        let width = rng.range(0.25, 0.85);
        let streak: Vec<Point> = (0..=8)
            .map(|i| {
                let y = y0 + (y1 - y0) * f64::from(i) / 8.0;
                (
                    left(y) + (right(y) - left(y)) * t + 0.35 * (y / 3.0 + t * 9.0).sin(),
                    y,
                )
            })
            .collect();
        pen.line(color, width, &streak);
    }
    pen.line(
        foam,
        1.0,
        &(0..=10)
            .map(|i| f64::from(i) / 10.0)
            .map(|t| (left(lip) + 30.0 * t, lip - 1.2 * (PI * t).sin() + 0.6))
            .collect::<Vec<_>>(),
    );
    // A thin second stream on the right.
    let thin = |y: f64| 153.0 + (y - 170.0) * 0.03;
    pen.fill(
        fall,
        &[
            (thin(top(153.0)) - 1.4, top(153.0) + 1.0),
            (thin(top(153.0)) + 1.4, top(153.0) + 1.0),
            (thin(bottom) + 2.4, bottom),
            (thin(bottom) - 2.4, bottom),
        ],
    );
    for k in 0..3 {
        let dx = (f64::from(k) - 1.0) * 0.8;
        pen.line(
            foam,
            0.35,
            &[
                (thin(top(153.0)) + dx, top(153.0) + 3.0),
                (thin(bottom) + dx * 1.6, bottom),
            ],
        );
    }

    // The pool: deep in the middle, lighter towards the front.
    pen.fill(deep, &below(|x| bottom - 2.0 + 1.5 * (x / 9.0).sin()));
    pen.fill(
        mix(tint, deep, 0.3),
        &below(|x| 262.0 + 2.0 * (x / 15.0).sin()),
    );
    // Ripples spreading from where the water lands.
    for k in 1..7 {
        let k = f64::from(k);
        for (a0, a1) in [(0.15, 0.9), (1.15, 1.95), (2.2, 2.95)] {
            pen.line(
                foam,
                0.35,
                &arc((105.0, bottom + 2.0), 13.0 * k, 2.6 * k, a0, a1, 12),
            );
        }
    }
    // Spray and mist at the foot of the fall.
    for color in [mix(fall, WHITE, 0.5), foam] {
        let mist: Vec<(Point, f64)> = (0..22)
            .map(|_| {
                let t = rng.range(-1.0, 1.0);
                (
                    (
                        105.0 + 28.0 * t,
                        bottom - rng.range(-2.0, 7.0) * (1.0 - 0.5 * t.abs()),
                    ),
                    rng.range(1.8, 5.0) * (1.0 - 0.4 * t.abs()),
                )
            })
            .collect();
        pen.circles(color, &mist);
    }

    // Boulders in and around the water, with grass and ferns.
    let front = (146, 136, 124);
    boulder(pen, &mut rng, (80.0, 253.0), 7.0, 4.0, front, false);
    boulder(pen, &mut rng, (133.0, 251.0), 8.0, 4.5, front, false);
    boulder(pen, &mut rng, (20.0, 272.0), 30.0, 20.0, front, true);
    boulder(pen, &mut rng, (54.0, 288.0), 17.0, 11.0, front, true);
    boulder(pen, &mut rng, (190.0, 268.0), 30.0, 21.0, front, true);
    boulder(pen, &mut rng, (158.0, 290.0), 15.0, 10.0, front, false);
    for (x, y, size) in [
        (8.0, 255.0, 9.0),
        (34.0, 256.0, 8.0),
        (60.0, 279.0, 7.0),
        (176.0, 250.0, 9.0),
        (203.0, 250.0, 8.0),
        (150.0, 283.0, 6.0),
    ] {
        tuft(
            pen,
            &mut rng,
            (x, y),
            size,
            &[GRASS, GRASS_DARK, (138, 168, 96)],
        );
    }

    // Fish leaping out of the pool.
    for (x, y, size, angle) in [
        (68.0, 262.0, 14.0, -0.6),
        (140.0, 263.0, 12.0, 0.5),
        (106.0, 282.0, 16.0, -0.3),
    ] {
        fish(pen, (x, y), size, angle, tint);
    }
}

/// A fish in mid-leap, `size` mm long, turned by `angle`, with a splash
/// and drops of water below it.
fn fish(pen: &mut Pen, (x, y): Point, size: f64, angle: f64, tint: Rgb) {
    let foam = (250, 253, 253);
    pen.line(
        foam,
        0.35,
        &arc(
            (x - size * 0.2, y + size * 0.9),
            size * 0.5,
            size * 0.12,
            0.0,
            2.0 * PI,
            16,
        ),
    );
    let drops: Vec<(Point, f64)> = (0..4)
        .map(|k| {
            let t = f64::from(k);
            (
                (x - size * (0.5 + 0.12 * t), y + size * (0.2 + 0.18 * t)),
                size * 0.05,
            )
        })
        .collect();
    pen.circles(foam, &drops);
    let body = (170, 186, 190);
    let (c, s) = (angle.cos(), angle.sin());
    let tail = (x - size * 0.5 * c, y - size * 0.5 * s);
    let fin = |dx: f64, dy: f64| (tail.0 + dx * c - dy * s, tail.1 + dx * s + dy * c);
    pen.fill(
        mix(body, tint, 0.3),
        &[
            tail,
            fin(-size * 0.22, -size * 0.16),
            fin(-size * 0.22, size * 0.16),
        ],
    );
    pen.stamps(body, Stamp::Leaf, &[((x, y), size, size * 0.34, angle)]);
    pen.stamps(
        mix(body, WHITE, 0.45),
        Stamp::Leaf,
        &[(
            (x + size * 0.05 * s, y - size * 0.05 * c),
            size * 0.6,
            size * 0.1,
            angle,
        )],
    );
    pen.circles(
        (40, 40, 44),
        &[(
            (x + size * 0.32 * c, y + size * 0.32 * s - size * 0.02),
            size * 0.035,
        )],
    );
}
