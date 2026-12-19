//! Basisrecepten: an orchard in autumn. Rows of apple trees in yellow, orange
//! and red run towards the hills, sheep graze between them, and leaves
//! drift on the wind and cover the ground.

use super::prelude::*;

pub(super) fn orchard(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(31);
    const H: f64 = 166.0;
    const V: Point = (105.0, H);
    let blossom: [Rgb; 4] = [
        (222, 150, 62),
        (196, 104, 56),
        (230, 186, 76),
        (170, 158, 74),
    ];

    for (at, width) in [((44.0, 140.0), 30.0), ((168.0, 134.0), 36.0)] {
        cloud(pen, &mut rng, at, width, mix(tint, WHITE, 0.6));
    }

    // Hills in the distance: a pale far range, then nearer green hills
    // with hedgerows, trees and a farm.
    let far = |x: f64| H - 12.0 - 5.0 * (x / 31.0 + 2.0).sin() - 2.0 * (x / 13.0).sin();
    pen.fill((210, 226, 206), &below(far));
    let hill = |x: f64| H - 5.0 - 3.5 * (x / 27.0 + 1.0).sin() - 1.5 * (x / 11.0).sin();
    pen.fill((190, 214, 160), &below(hill));
    let mut x = rng.range(0.0, 10.0);
    while x < PAGE_WIDTH {
        let r = rng.range(1.0, 2.2);
        let color = rng.pick(&blossom);
        crown(pen, &mut rng, (x, hill(x) + 0.5 - r), r, color);
        x += rng.range(4.0, 12.0);
    }
    for k in 1..3 {
        let hedge: Vec<(Point, f64)> = (0..60)
            .map(|i| {
                let x = f64::from(i) * 3.6;
                ((x, hill(x) + 1.6 * f64::from(k)), 0.6)
            })
            .collect();
        pen.circles((150, 178, 120), &hedge);
    }
    house(
        pen,
        (150.0, hill(156.0) + 2.0),
        8.0,
        4.5,
        (182, 98, 76),
        (92, 84, 80),
        false,
    );

    // The orchard floor, mown in stripes along the rows.
    let grass = mix((182, 198, 124), tint, 0.08);
    pen.fill(grass, &below(|_| H));
    let mut bx = -1500.0;
    let mut light = true;
    while bx < 1700.0 {
        pen.fill(
            mix(
                grass,
                if light { WHITE } else { BLACK },
                if light { 0.1 } else { 0.04 },
            ),
            &wedge(V, bx, bx + 75.0),
        );
        bx += 75.0;
        light = !light;
    }
    // Blades of grass all over, longer closer by.
    for color in [mix(grass, BLACK, 0.15), mix(grass, WHITE, 0.2)] {
        let blades: Vec<(Point, Point)> = (0..260)
            .map(|_| {
                let y = H + (PAGE_HEIGHT - H) * rng.range(0.05, 1.0).powf(0.6);
                let d = (y - H) / (PAGE_HEIGHT - H);
                let x = rng.range(0.0, PAGE_WIDTH);
                let length = 0.6 + 3.2 * d;
                ((x, y), (x + rng.range(-0.4, 0.4) * length, y - length))
            })
            .collect();
        pen.strokes(color, 0.25, &blades);
    }
    // Daisies, dandelions and tufts in the grass, under the trees.
    for _ in 0..55 {
        let y = rng.range(226.0, PAGE_HEIGHT);
        let at = (rng.range(0.0, PAGE_WIDTH), y);
        let r = rng.range(0.5, 1.0) * (0.6 + (y - H) / 90.0);
        if rng.chance(0.75) {
            let petals: Vec<_> = (0..8)
                .map(|k| {
                    let a = f64::from(k) * PI / 4.0;
                    (
                        (at.0 + r * 0.55 * a.cos(), at.1 + r * 0.55 * a.sin()),
                        r * 0.7,
                        r * 0.35,
                        a,
                    )
                })
                .collect();
            pen.stamps(WHITE, Stamp::Leaf, &petals);
            pen.circles((246, 200, 60), &[(at, r * 0.28)]);
        } else {
            pen.circles((244, 206, 56), &[(at, r * 0.6)]);
        }
    }
    for _ in 0..14 {
        let at = (
            rng.range(0.0, PAGE_WIDTH),
            rng.range(250.0, PAGE_HEIGHT + 2.0),
        );
        let size = rng.range(5.0, 9.0);
        tuft(
            pen,
            &mut rng,
            at,
            size,
            &[GRASS, GRASS_DARK, (140, 178, 100)],
        );
    }

    // Rows of tall apple trees, and a flock of sheep between them; everything
    // drawn from the back to the front.
    let depths = [
        0.05, 0.07, 0.095, 0.13, 0.18, 0.25, 0.34, 0.47, 0.64, 0.87, 1.15,
    ];
    let mut trees: Vec<(f64, f64)> = Vec::new();
    for row in [
        -960.0, -690.0, -420.0, -150.0, 30.0, 180.0, 360.0, 630.0, 900.0, 1170.0,
    ] {
        for &d in &depths {
            let x = V.0 + (row - V.0) * d;
            if (-30.0..PAGE_WIDTH + 30.0).contains(&x) {
                trees.push((x, d));
            }
        }
    }
    let size = |d: f64| (1.8 + 24.0 * d, 2.0 + 22.0 * d);
    let mut flock: Vec<(f64, f64, f64)> = Vec::new();
    let mut tries = 0;
    while flock.len() < 18 && tries < 4000 {
        tries += 1;
        let d = rng.range(0.2, 0.95);
        let y = H + d * (PAGE_HEIGHT - H);
        let s = 4.0 + 20.0 * d;
        let x = rng.range(s * 0.5, PAGE_WIDTH - s * 0.5);
        let near_tree = trees.iter().any(|&(tx, td)| {
            let (r, _) = size(td);
            let ty = H + td * (PAGE_HEIGHT - H);
            (x - tx).abs() < r * 0.7 + s * 0.5 && (y - ty).abs() < r * 0.5 + s * 0.3
        });
        let near_sheep = flock.iter().any(|&(fx, fy, fs)| {
            (fx - x).abs() < (fs + s) * 0.55 && (fy - y).abs() < (fs + s) * 0.25
        });
        if !near_tree && !near_sheep {
            flock.push((x, y, s));
        }
    }
    let mut scene: Vec<(f64, f64, Option<f64>)> = trees
        .iter()
        .map(|&(x, d)| (x, H + d * (PAGE_HEIGHT - H), None))
        .collect();
    scene.extend(flock.iter().map(|&(x, y, s)| (x, y, Some(s))));
    scene.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, y, sheep_size) in scene {
        if let Some(s) = sheep_size {
            let facing = if rng.chance(0.5) { 1.0 } else { -1.0 };
            sheep(pen, &mut rng, (x, y), s, facing);
            continue;
        }
        let d = (y - H) / (PAGE_HEIGHT - H);
        let (r, height) = size(d);
        pen.fill(
            mix(grass, BLACK, 0.18),
            &ellipse((x, y + 0.2), r * 0.9, r * 0.14),
        );
        let color = rng.pick(&blossom);
        fruit_tree(pen, &mut rng, (x, y), height, r, color, d > 0.2);
        // Leaves and a few apples fallen in the grass.
        if d > 0.2 {
            for _ in 0..(6.0 + 14.0 * d) as usize {
                let at = (x + rng.range(-1.4, 1.4) * r, y + rng.range(-0.1, 0.3) * r);
                let color = rng.pick(&blossom);
                pen.stamps(
                    color,
                    Stamp::Leaf,
                    &[(at, 0.8 + 1.6 * d, 0.5 + 0.9 * d, rng.range(0.0, PI))],
                );
            }
        }
    }

    // Leaves drifting on the wind.
    for _ in 0..16 {
        let place = (
            (rng.range(30.0, 190.0), rng.range(TOP + 6.0, 205.0)),
            rng.range(1.6, 2.4),
            rng.range(1.0, 1.5),
            rng.range(0.0, PI),
        );
        pen.stamps(rng.pick(&blossom), Stamp::Leaf, &[place]);
    }
}

/// An apple tree in autumn: a crooked trunk that forks into the crown,
/// with apples between the leaves.
fn fruit_tree(
    pen: &mut Pen,
    rng: &mut Random,
    (x, y): Point,
    height: f64,
    r: f64,
    color: Rgb,
    detail: bool,
) {
    let bark = (104, 82, 72);
    let width = 0.5 + r * 0.16;
    let fork = (x + rng.range(-0.15, 0.15) * r, y - height);
    pen.fill(
        bark,
        &[
            (x - width, y),
            (fork.0 - width * 0.6, fork.1),
            (fork.0 + width * 0.6, fork.1),
            (x + width, y),
        ],
    );
    if detail {
        for side in [-1.0, 1.0] {
            let tip = (fork.0 + side * r * 0.55, fork.1 - r * 0.6);
            pen.line(
                bark,
                width * 0.7,
                &[fork, (fork.0 + side * r * 0.2, fork.1 - r * 0.35), tip],
            );
        }
    }
    crown(pen, rng, (fork.0, fork.1 - r * 0.45), r, color);
    if detail {
        // Apples between the leaves.
        // Only inside the crown: within an oval well inside its outline.
        let flowers: Vec<(Point, f64)> = (0..(r * 0.9) as usize)
            .map(|_| {
                let (a, t) = (rng.range(0.0, 2.0 * PI), rng.range(0.0, 1.0f64).sqrt());
                (
                    (
                        fork.0 + a.cos() * t * r * 0.7,
                        fork.1 - r * 0.45 + a.sin() * t * r * 0.55,
                    ),
                    r * rng.range(0.03, 0.06),
                )
            })
            .collect();
        pen.circles((204, 48, 40), &flowers);
    }
}
