//! Soepen: an autumn forest on a rainy day, seen from low down, the sun
//! half hidden behind large clouds. A path winds between tall trees all the
//! way to the horizon; a fox stands on the path, a squirrel climbs a tree, and
//! there are mushrooms everywhere.

use super::prelude::*;

const AUTUMN: [Rgb; 5] = [
    (232, 122, 42),
    (204, 74, 44),
    (236, 180, 52),
    (208, 142, 58),
    (176, 104, 50),
];

/// The highest point of this scene: its clouds rise higher than the other
/// scenes, but stay well below the chapter title.
const SKY: f64 = 106.0;

pub(super) fn forest(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(41);
    // A low horizon: we look up at the trees from close to the ground.
    const H: f64 = 205.0;
    let litter = (196, 150, 96);
    let bark = (104, 90, 80);

    // An autumn sky: large grey clouds with the sun half hidden behind them.
    pen.circles(mix((250, 220, 130), WHITE, 0.45), &[((138.0, 122.0), 14.0)]);
    pen.circles((250, 208, 110), &[((138.0, 122.0), 9.0)]);
    for (at, width, shade) in [
        ((112.0, 128.0_f64), 72.0, 0.0),
        ((176.0, 124.0), 56.0, 0.06),
        ((40.0, 126.0), 60.0, 0.03),
    ] {
        // Keep the top of each cloud below `SKY`.
        let lowest = SKY + width * 0.16 * 1.15 * 1.4;
        cloud(
            pen,
            &mut rng,
            (at.0, at.1.max(lowest)),
            width,
            mix((206, 210, 218), BLACK, shade),
        );
    }

    // Far away, the woods close in on the horizon.
    let mut far = Vec::new();
    let mut x = -6.0;
    while x < PAGE_WIDTH + 6.0 {
        far.push((x, H - rng.range(6.0, 12.0), rng.range(4.0, 7.0)));
        x += rng.range(3.0, 6.0);
    }
    let haze = mix(tint, (224, 192, 156), 0.5);
    pen.fill(haze, &below_fine(scallop(&far, H), 0.5));

    // The forest floor, covered in leaves, darker towards the front.
    pen.fill(
        mix(litter, WHITE, 0.15),
        &below(|x| H + 0.4 * (x / 13.0).sin()),
    );
    pen.fill(litter, &below(|x| 232.0 + 2.0 * (x / 23.0).sin()));
    pen.fill(
        mix(litter, BLACK, 0.08),
        &below(|x| 262.0 + 3.0 * (x / 29.0 + 1.0).sin()),
    );

    // A path from the front that swerves right, then winds back left and
    // runs all the way to the horizon between the trees.
    let along = |t: f64| {
        // `t` is 0 at the horizon and 1 at the bottom of the page.
        let u = 1.0 - t;
        let x =
            u * u * u * 116.0 + 3.0 * u * u * t * 70.0 + 3.0 * u * t * t * 196.0 + t * t * t * 92.0;
        (x, H + 0.5 + (PAGE_HEIGHT + 2.0 - H) * t * t)
    };
    let half = |t: f64| 0.4 + 32.0 * t.powf(1.8);
    let edge = |side: f64| -> Vec<Point> {
        (0..=90)
            .map(|i| f64::from(i) / 90.0)
            .map(|t| (along(t).0 + side * half(t), along(t).1))
            .collect()
    };
    let mut path = edge(-1.0);
    path.extend(edge(1.0).into_iter().rev());
    pen.fill((232, 206, 160), &path);
    let on_path = |x: f64, y: f64, margin: f64| {
        (0..=90).map(|i| f64::from(i) / 90.0).any(|t| {
            let p = along(t);
            (p.1 - y).abs() < 1.5 + 4.0 * t && (x - p.0).abs() < half(t) + margin
        })
    };

    // Leaves on the ground, larger closer by.
    for _ in 0..140 {
        let y = rng.range(H + 1.0, PAGE_HEIGHT + 2.0);
        let d = (y - H) / (PAGE_HEIGHT - H);
        let color = mix(rng.pick(&AUTUMN), litter, 0.2 + 0.45 * (1.0 - d));
        let place = (
            (rng.range(0.0, PAGE_WIDTH), y),
            1.0 + 3.4 * d,
            0.5 + 1.4 * d,
            rng.range(0.0, PI),
        );
        pen.stamps(color, Stamp::Leaf, &[place]);
    }

    // The trees, the furthest first. Seen from low down they tower up: the
    // closer a tree stands, the higher its crown reaches.
    let mut trees = Vec::new();
    let mut tries = 0;
    while trees.len() < 96 && tries < 8000 {
        tries += 1;
        let d: f64 = rng.range(0.0, 1.0).powf(1.8) * 0.92 + 0.04;
        let y = H + (PAGE_HEIGHT - H) * d;
        let x = rng.range(-8.0, PAGE_WIDTH + 8.0);
        let height = 170.0 * d + 14.0;
        // Close trees stand to the sides, so the view along the path stays open.
        if on_path(x, y, 3.0 + 6.0 * d) || (d > 0.45 && (25.0..185.0).contains(&x)) {
            continue;
        }
        trees.push((x, y, d, height));
    }
    trees.sort_by(|a, b| a.1.total_cmp(&b.1));
    // Where each trunk stands: foot, width and top, to keep things clear of it.
    let mut trunks: Vec<(f64, f64, f64, f64)> = Vec::new();
    // Seven of the closer trees get a low side branch, spread over the page.
    let mut closer: Vec<usize> = (0..trees.len()).filter(|&i| trees[i].2 > 0.3).collect();
    closer.sort_by(|&a, &b| trees[a].0.total_cmp(&trees[b].0));
    let branched: Vec<usize> = (0..7)
        .filter_map(|k| closer.get(k * closer.len() / 7).copied())
        .collect();
    let mut branches_at: Vec<(Point, Point, f64)> = Vec::new();
    for (i, (x, y, d, height)) in trees.into_iter().enumerate() {
        let r = (height * 0.24).max(3.0);
        let centre = (y - height * 0.84).max(TOP + 1.2 * r);
        let fade = 0.5 * (1.0 - d).powi(2);
        let wood = mix(bark, haze, fade);
        let width = 0.6 + height * 0.06;
        trunks.push((x, y, width, centre));
        trunk(pen, (x, y), y - centre, width, wood);
        pen.fill(
            mix(wood, BLACK, 0.2),
            &[
                (x + width * 0.1, y),
                (x + width * 0.05, centre),
                (x + width * 0.3, centre),
                (x + width * 0.5, y),
            ],
        );
        // Two forks into the crown.
        for side in [-1.0, 1.0] {
            pen.line(
                wood,
                width * 0.35,
                &[
                    (x, centre + r * 0.6),
                    (x + side * r * 0.45, centre - r * 0.1),
                ],
            );
        }
        // A low side branch with a few leaves.
        if branched.contains(&i) {
            let side = if x < PAGE_WIDTH / 2.0 { 1.0 } else { -1.0 };
            let at = (x, y - (y - centre) * rng.range(0.45, 0.6));
            let tip = (x + side * r * rng.range(0.6, 0.9), at.1 - r * 0.25);
            pen.line(
                wood,
                width * 0.3,
                &[at, ((at.0 + tip.0) / 2.0, at.1 - r * 0.05), tip],
            );
            branches_at.push((at, tip, d));
            let color = mix(rng.pick(&AUTUMN), haze, fade);
            crown(pen, &mut rng, tip, r * 0.22, color);
        }
        let color = mix(rng.pick(&AUTUMN), haze, fade);
        crown(pen, &mut rng, (x, centre), r, color);
        if d > 0.2 && rng.chance(0.5) {
            let r = 1.5 + 5.0 * d;
            let at = (x + rng.range(-1.0, 1.0) * r * 1.5, y - r * 0.4);
            crown(pen, &mut rng, at, r, mix((176, 112, 52), litter, 0.3));
        }
    }
    // The squirrel climbs the nearest big tree on the right, clinging to
    // its bark.
    if let Some(&(tx, ty, width, top)) = trunks
        .iter()
        .filter(|t| t.0 > 150.0 && t.0 < 205.0)
        .max_by(|a, b| a.1.total_cmp(&b.1))
    {
        squirrel(pen, (tx - width * 0.5 + 2.0, ty - (ty - top) * 0.3), 13.0);
    }

    // Something on the ground at `(x, y)`, `size` mm wide, moved sideways
    // until no tree trunk closer by stands in front of it or behind it.
    let clear = |x: f64, y: f64, size: f64| -> Option<f64> {
        [0.0, 4.0, -4.0, 8.0, -8.0, 12.0, -12.0, 16.0, -16.0]
            .iter()
            .map(|dx| x + dx)
            .find(|&x| {
                trunks.iter().all(|&(tx, ty, width, top)| {
                    ty < y - size * 0.3 || y < top || (x - tx).abs() > width / 2.0 + size * 0.6
                })
            })
    };

    // Rocks with twigs and fallen branches on the forest floor.
    for (x, y, rx) in [
        (30.0, 266.0, 6.0),
        (176.0, 280.0, 7.0),
        (58.0, 226.0, 3.5),
        (150.0, 230.0, 3.0),
        (96.0, 288.0, 4.0),
    ] {
        if let Some(x) = clear(x, y, rx * 2.0) {
            boulder(
                pen,
                &mut rng,
                (x, y - rx * 0.4),
                rx,
                rx * 0.6,
                (150, 140, 128),
                true,
            );
        }
    }
    for (x, y, length) in [
        (46.0, 274.0, 16.0),
        (166.0, 268.0, 14.0),
        (80.0, 246.0, 9.0),
        (186.0, 292.0, 18.0),
        (12.0, 288.0, 12.0),
    ] {
        if let Some(x) = clear(x, y, length) {
            let angle = rng.range(-0.3, 0.3);
            let end = (x + length * angle.cos(), y + length * angle.sin() * 0.3);
            let twig = (112, 84, 62);
            pen.line(twig, 0.5 + length * 0.03, &[(x, y), end]);
            for k in 1..3 {
                let at = (
                    x + (end.0 - x) * f64::from(k) / 3.0,
                    y + (end.1 - y) * f64::from(k) / 3.0,
                );
                pen.line(
                    twig,
                    0.3 + length * 0.015,
                    &[
                        at,
                        (
                            at.0 + length * 0.18,
                            at.1 - length * 0.12 * if k == 1 { 1.0 } else { -0.5 },
                        ),
                    ],
                );
            }
        }
    }

    // A fox on the path, and mushrooms all around, never in front of a tree.
    fox(pen, (122.0, 262.0), 20.0, -1.0);
    for (x, y, size) in [
        (40.0, 284.0, 15.0),
        (53.0, 290.0, 10.0),
        (30.0, 292.0, 7.0),
        (162.0, 236.0, 6.0),
        (60.0, 238.0, 6.0),
        (68.0, 242.0, 4.5),
        (150.0, 250.0, 5.0),
    ] {
        if let Some(x) = clear(x, y, size) {
            toadstool(pen, &mut rng, (x, y), size);
        }
    }
    for (x, y, size) in [
        (164.0, 290.0, 11.0),
        (176.0, 294.0, 8.0),
        (44.0, 252.0, 7.0),
        (186.0, 270.0, 8.0),
        (88.0, 232.0, 5.0),
    ] {
        if let Some(x) = clear(x, y, size) {
            bolete(pen, (x, y), size);
        }
    }
    for (x, y) in [
        (24.0, 294.0),
        (70.0, 296.0),
        (150.0, 297.0),
        (196.0, 296.0),
        (36.0, 262.0),
        (178.0, 250.0),
    ] {
        tuft(
            pen,
            &mut rng,
            (x, y),
            9.0,
            &[(136, 132, 66), (156, 120, 60), GRASS_DARK],
        );
    }

    // A robin on one of the branches in the middle or on the right.
    if let Some(&(at, tip, d)) = branches_at
        .iter()
        .filter(|b| (80.0..200.0).contains(&b.1.0))
        .max_by(|a, b| a.2.total_cmp(&b.2))
    {
        let perch = (
            at.0 + (tip.0 - at.0) * 0.38,
            at.1 + (tip.1 - at.1) * 0.38 - 0.4,
        );
        robin(
            pen,
            perch,
            9.0 + 5.0 * d,
            if tip.0 > at.0 { 1.0 } else { -1.0 },
        );
    }

    // An owl on a branch of the big tree in front on the left, drawn after
    // the forest floor because the branch is in front of it.
    if let Some(&(tx, ty, width, top)) = trunks
        .iter()
        .filter(|t| t.0 < 45.0)
        .max_by(|a, b| a.1.total_cmp(&b.1))
    {
        let at = (tx + width * 0.4, ty - (ty - top) * 0.42);
        let tip = (at.0 + 26.0, at.1 - 5.0);
        pen.line(bark, 2.2, &[at, (at.0 + 13.0, at.1 - 3.5), tip]);
        pen.line(
            bark,
            1.0,
            &[(at.0 + 18.0, at.1 - 4.2), (at.0 + 24.0, at.1 - 10.0)],
        );
        crown(pen, &mut rng, (tip.0 + 1.0, tip.1 - 1.0), 3.5, AUTUMN[2]);
        owl(pen, (at.0 + 14.0, at.1 - 3.9), 13.0);
    }

    // Rain falling from the clouds, and leaves drifting down.
    let rain: Vec<(Point, Point)> = (0..150)
        .map(|_| {
            let (x, y) = (rng.range(10.0, 200.0), rng.range(136.0, 250.0));
            let length = rng.range(3.0, 6.0);
            ((x, y), (x - length * 0.3, y + length))
        })
        .collect();
    pen.strokes((170, 190, 214), 0.25, &rain);
    for _ in 0..36 {
        let place = (
            (rng.range(8.0, 202.0), rng.range(184.0, 252.0)),
            rng.range(2.4, 4.0),
            rng.range(1.1, 1.8),
            rng.range(0.0, PI),
        );
        pen.stamps(rng.pick(&AUTUMN), Stamp::Leaf, &[place]);
    }
}

/// A red fox standing, `s` mm long, facing right if `facing` is positive.
fn fox(pen: &mut Pen, (x, y): Point, s: f64, facing: f64) {
    let (fur, dark, white) = ((212, 104, 40), (62, 44, 36), (248, 240, 228));
    let f = facing;
    pen.fill(
        mix((196, 150, 96), BLACK, 0.2),
        &ellipse((x, y + 0.02 * s), 0.5 * s, 0.05 * s),
    );
    // The bushy tail, with a white tip.
    pen.stamps(
        fur,
        Stamp::Leaf,
        &[((x - f * 0.55 * s, y - 0.3 * s), 0.6 * s, 0.22 * s, f * 0.35)],
    );
    pen.stamps(
        white,
        Stamp::Leaf,
        &[((x - f * 0.8 * s, y - 0.21 * s), 0.16 * s, 0.1 * s, f * 0.35)],
    );
    let legs: Vec<(Point, Point)> = [-0.25, -0.15, 0.17, 0.27]
        .iter()
        .map(|&dx| ((x + f * dx * s, y - 0.25 * s), (x + f * dx * s, y)))
        .collect();
    pen.strokes(dark, 0.06 * s, &legs);
    pen.fill(fur, &ellipse((x, y - 0.33 * s), 0.34 * s, 0.13 * s));
    pen.fill(
        white,
        &ellipse((x + f * 0.24 * s, y - 0.28 * s), 0.1 * s, 0.07 * s),
    );
    // Head with a pointed snout and ears.
    let head = (x + f * 0.4 * s, y - 0.46 * s);
    pen.fill(
        fur,
        &[
            (head.0 - f * 0.1 * s, head.1 - 0.08 * s),
            (head.0 + f * 0.24 * s, head.1 + 0.03 * s),
            (head.0 - f * 0.06 * s, head.1 + 0.1 * s),
        ],
    );
    pen.fill(
        white,
        &[
            (head.0 + f * 0.04 * s, head.1 + 0.04 * s),
            (head.0 + f * 0.24 * s, head.1 + 0.03 * s),
            (head.0 - f * 0.02 * s, head.1 + 0.1 * s),
        ],
    );
    pen.circles(
        dark,
        &[((head.0 + f * 0.24 * s, head.1 + 0.03 * s), 0.025 * s)],
    );
    for dx in [-0.08, 0.02] {
        pen.fill(
            fur,
            &[
                (head.0 + f * (dx - 0.04) * s, head.1 - 0.05 * s),
                (head.0 + f * dx * s, head.1 - 0.2 * s),
                (head.0 + f * (dx + 0.05) * s, head.1 - 0.05 * s),
            ],
        );
    }
    pen.circles(
        dark,
        &[((head.0 + f * 0.06 * s, head.1 - 0.01 * s), 0.02 * s)],
    );
}

/// A robin (roodborstje) perched on a branch, `s` mm long.
fn robin(pen: &mut Pen, (x, y): Point, s: f64, facing: f64) {
    let f = facing;
    let brown = (122, 96, 72);
    pen.strokes(
        (70, 56, 46),
        0.04 * s,
        &[
            ((x - 0.05 * s, y - 0.12 * s), (x - 0.06 * s, y)),
            ((x + 0.05 * s, y - 0.12 * s), (x + 0.06 * s, y)),
        ],
    );
    pen.stamps(
        brown,
        Stamp::Leaf,
        &[(
            (x - f * 0.42 * s, y - 0.32 * s),
            0.42 * s,
            0.14 * s,
            f * -0.5,
        )],
    );
    pen.fill(brown, &ellipse((x, y - 0.32 * s), 0.3 * s, 0.22 * s));
    pen.fill(
        (232, 110, 52),
        &ellipse((x + f * 0.12 * s, y - 0.3 * s), 0.16 * s, 0.16 * s),
    );
    pen.fill(
        (236, 226, 210),
        &ellipse((x + f * 0.02 * s, y - 0.17 * s), 0.14 * s, 0.07 * s),
    );
    let head = (x + f * 0.24 * s, y - 0.52 * s);
    pen.circles(brown, &[(head, 0.15 * s)]);
    pen.circles(
        (232, 110, 52),
        &[((head.0 + f * 0.04 * s, head.1 + 0.06 * s), 0.1 * s)],
    );
    pen.circles(
        (30, 26, 24),
        &[((head.0 + f * 0.05 * s, head.1 - 0.02 * s), 0.03 * s)],
    );
    pen.fill(
        (60, 50, 44),
        &[
            (head.0 + f * 0.13 * s, head.1 - 0.02 * s),
            (head.0 + f * 0.26 * s, head.1 + 0.01 * s),
            (head.0 + f * 0.13 * s, head.1 + 0.04 * s),
        ],
    );
}

/// A small owl sitting on a branch at `perch`, `s` mm tall.
fn owl(pen: &mut Pen, (x, y): Point, s: f64) {
    let brown = (146, 104, 72);
    let pale = (226, 200, 162);
    pen.strokes(
        (214, 160, 60),
        0.05 * s,
        &[
            ((x - 0.08 * s, y - 0.06 * s), (x - 0.1 * s, y)),
            ((x + 0.08 * s, y - 0.06 * s), (x + 0.1 * s, y)),
        ],
    );
    pen.fill(brown, &ellipse((x, y - 0.32 * s), 0.24 * s, 0.32 * s));
    pen.fill(pale, &ellipse((x, y - 0.26 * s), 0.14 * s, 0.22 * s));
    let marks: Vec<(Point, Point)> = (0..3)
        .flat_map(|k| {
            let yy = y - (0.14 + 0.09 * f64::from(k)) * s;
            [
                ((x - 0.06 * s, yy), (x, yy + 0.03 * s)),
                ((x, yy + 0.03 * s), (x + 0.06 * s, yy)),
            ]
        })
        .collect();
    pen.strokes(mix(brown, WHITE, 0.2), 0.02 * s, &marks);
    // Head with ear tufts, a pale face, big eyes and a beak.
    let head = (x, y - 0.66 * s);
    pen.circles(brown, &[(head, 0.2 * s)]);
    for side in [-1.0, 1.0] {
        pen.fill(
            brown,
            &[
                (x + side * 0.08 * s, head.1 - 0.14 * s),
                (x + side * 0.2 * s, head.1 - 0.3 * s),
                (x + side * 0.18 * s, head.1 - 0.08 * s),
            ],
        );
        pen.circles(
            pale,
            &[((x + side * 0.085 * s, head.1 + 0.01 * s), 0.09 * s)],
        );
        pen.circles(
            (246, 190, 60),
            &[((x + side * 0.085 * s, head.1 + 0.01 * s), 0.055 * s)],
        );
        pen.circles(
            (36, 30, 28),
            &[((x + side * 0.085 * s, head.1 + 0.01 * s), 0.03 * s)],
        );
    }
    pen.fill(
        (214, 150, 60),
        &[
            (x - 0.03 * s, head.1 + 0.06 * s),
            (x + 0.03 * s, head.1 + 0.06 * s),
            (x, head.1 + 0.13 * s),
        ],
    );
}

/// A red squirrel clinging to a tree trunk, `s` mm long, head up.
fn squirrel(pen: &mut Pen, (x, y): Point, s: f64) {
    let fur = (214, 104, 44);
    let dark = mix(fur, BLACK, 0.35);
    // The tail curls up behind the back.
    pen.stamps(
        fur,
        Stamp::Leaf,
        &[((x - 0.35 * s, y - 0.05 * s), 0.8 * s, 0.32 * s, -1.2)],
    );
    // Legs gripping the bark of the tree on the right.
    pen.strokes(
        dark,
        0.07 * s,
        &[
            ((x + 0.04 * s, y + 0.2 * s), (x + 0.26 * s, y + 0.3 * s)),
            ((x + 0.04 * s, y + 0.14 * s), (x + 0.26 * s, y + 0.14 * s)),
            ((x + 0.06 * s, y - 0.16 * s), (x + 0.28 * s, y - 0.24 * s)),
            ((x + 0.06 * s, y - 0.08 * s), (x + 0.28 * s, y - 0.08 * s)),
        ],
    );
    pen.circles(fur, &[((x + 0.02 * s, y + 0.18 * s), 0.11 * s)]);
    pen.fill(fur, &ellipse((x, y), 0.18 * s, 0.32 * s));
    pen.fill(
        (236, 200, 160),
        &ellipse((x + 0.07 * s, y + 0.02 * s), 0.07 * s, 0.2 * s),
    );
    pen.circles(fur, &[((x + 0.04 * s, y - 0.38 * s), 0.14 * s)]);
    pen.fill(
        fur,
        &[
            (x - 0.02 * s, y - 0.46 * s),
            (x + 0.02 * s, y - 0.62 * s),
            (x + 0.08 * s, y - 0.48 * s),
        ],
    );
    pen.circles((40, 30, 26), &[((x + 0.1 * s, y - 0.4 * s), 0.025 * s)]);
}

/// A fly agaric: red cap with white spots on a white stem.
fn toadstool(pen: &mut Pen, rng: &mut Random, (x, y): Point, size: f64) {
    let stem = (247, 240, 226);
    let cap_y = y - size * 0.62;
    pen.fill(
        stem,
        &[
            (x - size * 0.16, y),
            (x - size * 0.11, cap_y),
            (x + size * 0.11, cap_y),
            (x + size * 0.16, y),
        ],
    );
    pen.fill(
        stem,
        &ellipse((x, y - size * 0.4), size * 0.15, size * 0.05),
    );
    pen.fill(
        mix(stem, BLACK, 0.12),
        &ellipse((x, cap_y), size * 0.44, size * 0.07),
    );
    let mut cap = arc((x, cap_y), size * 0.5, size * 0.4, PI, 2.0 * PI, 24);
    cap.push((x - size * 0.5, cap_y));
    pen.fill((214, 44, 38), &cap);
    let spots: Vec<(Point, f64)> = (0..7)
        .map(|_| {
            let a = rng.range(PI * 1.12, PI * 1.88);
            let r = rng.range(0.35, 0.85);
            (
                (
                    x + size * 0.5 * r * a.cos(),
                    cap_y + size * 0.4 * r * a.sin(),
                ),
                size * rng.range(0.035, 0.06),
            )
        })
        .collect();
    pen.circles(WHITE, &spots);
}

/// A bolete (eekhoorntjesbrood): brown cap on a thick pale stem.
fn bolete(pen: &mut Pen, (x, y): Point, size: f64) {
    let cap_y = y - size * 0.6;
    pen.fill(
        (226, 208, 172),
        &[
            (x - size * 0.22, y),
            (x - size * 0.16, cap_y),
            (x + size * 0.16, cap_y),
            (x + size * 0.22, y),
        ],
    );
    let mut cap = arc((x, cap_y), size * 0.46, size * 0.34, PI, 2.0 * PI, 24);
    cap.push((x - size * 0.46, cap_y));
    pen.fill((140, 86, 50), &cap);
    pen.fill(
        (172, 112, 66),
        &arc(
            (x - size * 0.1, cap_y - size * 0.16),
            size * 0.18,
            size * 0.08,
            0.0,
            2.0 * PI,
            16,
        ),
    );
}
