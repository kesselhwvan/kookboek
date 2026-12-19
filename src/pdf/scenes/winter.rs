//! Desserts: a Dutch winter, cold and fresh. Skaters glide along a frozen canal that
//! winds from the front past a village with a church, between bare pollard
//! willows; children sledge, throw snowballs and build a snowman, smoke
//! rises from a farmhouse and snow is falling.

use super::prelude::*;

pub(super) fn winter(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(47);
    const H: f64 = 168.0;
    let snow = (246, 248, 252);
    let shadow = mix(tint, WHITE, 0.45);

    // A pale winter sky.
    gradient(
        pen,
        TOP + 3.0,
        H,
        &[mix(tint, WHITE, 0.94), mix(tint, WHITE, 0.6)],
    );

    // The village on the horizon: bare trees, snowy roofs and a church.
    let far = (152, 160, 180);
    let mut x = 2.0;
    while x < PAGE_WIDTH {
        let (angle, length) = (rng.range(-0.1, 0.1), rng.range(2.5, 4.0));
        branches(
            pen,
            &mut rng,
            Limb {
                start: (x, H + 0.5),
                angle,
                length,
                width: 0.5,
            },
            3,
            mix(far, WHITE, 0.2),
        );
        x += rng.range(4.0, 9.0);
    }
    for (x, w, h) in [
        (112.0, 6.0, 4.0),
        (120.0, 5.0, 3.2),
        (136.0, 7.0, 4.5),
        (171.0, 6.0, 3.8),
        (179.0, 5.0, 3.0),
    ] {
        house(pen, (x, H + 0.5), w, h, far, mix(far, BLACK, 0.15), true);
    }
    church(pen, (152.0, H + 0.5), 24.0, far, mix(far, BLACK, 0.15));
    pen.fill(
        WHITE,
        &[
            (152.0, H + 0.5 - 24.0 * 0.28),
            (152.0 + 24.0 * 0.1, H + 0.5 - 24.0 * 0.44),
            (152.0 + 24.0 * 0.55, H + 0.5 - 24.0 * 0.44),
            (152.0 + 24.0 * 0.5, H + 0.5 - 24.0 * 0.36),
        ],
    );

    // Snowy fields with soft blue shadows in the hollows.
    pen.fill(snow, &below(|_| H + 0.5));
    for (y, a) in [(182.0, 0.0), (206.0, 2.0), (238.0, 4.0)] {
        let fold = curve(|x| y + 3.0 * (x / 23.0 + a).sin());
        let mut band = fold.clone();
        band.extend(
            fold.iter()
                .rev()
                .map(|&(x, y)| (x, y + 1.5 + 1.2 * (x / 11.0).sin().abs())),
        );
        pen.fill(shadow, &band);
    }

    // The frozen canal: from the bottom left it winds through the fields
    // and passes the village on its right. `along(t)` runs from the far
    // end (0) to the front of the page (1); it narrows with distance.
    let along = |t: f64| {
        let u = 1.0 - t;
        let (p0, p1, p2, p3) = (
            (194.0, H + 0.5),
            (176.0, 212.0),
            (34.0, 236.0),
            (40.0, PAGE_HEIGHT + 4.0),
        );
        (
            u * u * u * p0.0 + 3.0 * u * u * t * p1.0 + 3.0 * u * t * t * p2.0 + t * t * t * p3.0,
            u * u * u * p0.1 + 3.0 * u * u * t * p1.1 + 3.0 * u * t * t * p2.1 + t * t * t * p3.1,
        )
    };
    let half = |t: f64| 0.8 + 34.0 * t.powf(1.25);
    // A point `offset` mm across the canal from its middle. Seen from above
    // at a slant, the canal looks narrower where it runs across the page.
    let side = |t: f64, offset: f64| {
        let (a, b) = (along((t - 0.01).max(0.0)), along((t + 0.01).min(1.0)));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = (dx * dx + dy * dy).sqrt();
        let p = along(t);
        (p.0 - offset * dy / n, p.1 + offset * dx / n * 0.45)
    };
    let edge = |sign: f64, extra: f64| -> Vec<Point> {
        (0..=80)
            .map(|i| f64::from(i) / 80.0)
            .map(|t| side(t, sign * (half(t) + extra * t)))
            .collect()
    };
    let band = |extra: f64| {
        let mut shape = edge(-1.0, extra);
        shape.extend(edge(1.0, extra).into_iter().rev());
        shape
    };
    let ice = mix(tint, (198, 216, 232), 0.55);
    pen.fill(mix(ice, BLACK, 0.12), &band(1.2));
    pen.fill(ice, &band(0.0));
    let marks: Vec<(Point, Point)> = (0..50)
        .map(|_| {
            let t: f64 = rng.range(0.05, 0.95);
            let across = rng.range(-0.8, 0.8);
            (
                side(t, across * half(t)),
                side(
                    (t + rng.range(0.03, 0.08)).min(1.0),
                    (across + rng.range(-0.1, 0.1)) * half(t),
                ),
            )
        })
        .collect();
    pen.strokes(mix(ice, WHITE, 0.6), 0.3, &marks);

    // A farmhouse with smoke from the chimney, and snowy pines.
    house(
        pen,
        (8.0, 204.0),
        20.0,
        11.0,
        (176, 96, 76),
        (92, 82, 82),
        true,
    );
    pen.fill(
        (130, 90, 80),
        &[(22.0, 190.0), (22.0, 185.0), (25.0, 185.0), (25.0, 191.5)],
    );
    let smoke: Vec<(Point, f64)> = (0..7)
        .map(|k| {
            let k = f64::from(k);
            (
                (24.0 + 3.2 * k + 1.0 * (k * 1.3).sin(), 183.0 - 4.2 * k),
                1.3 + 0.45 * k,
            )
        })
        .collect();
    pen.circles(mix(tint, WHITE, 0.55), &smoke);
    for (x, y, h) in [
        (70.0, 194.0, 20.0),
        (82.0, 198.0, 16.0),
        (60.0, 200.0, 14.0),
    ] {
        snowy_pine(pen, (x, y), h);
    }

    // Bare pollard willows with snow along both banks.
    let mut willows: Vec<(f64, f64)> = [0.14, 0.24, 0.36, 0.5, 0.66]
        .iter()
        .map(|&t| (t, -1.0))
        .collect();
    willows.extend([0.1, 0.19, 0.3, 0.43, 0.58, 0.76].iter().map(|&t| (t, 1.0)));
    willows.sort_by(|a, b| along(a.0).1.total_cmp(&along(b.0).1));
    for (t, sign) in willows {
        let (x, y) = side(t, sign * (half(t) * 1.15 + 8.0 + 14.0 * t));
        let d = (y - H) / (PAGE_HEIGHT - H);
        willow(
            pen,
            &mut rng,
            (x, y),
            (2.0 * d).min((y - TOP) / 16.0),
            false,
            true,
        );
    }

    // Skaters on the ice.
    let coats: [Rgb; 5] = [
        (58, 70, 104),
        (160, 52, 52),
        (86, 108, 80),
        (110, 80, 120),
        (70, 66, 64),
    ];
    let scarves: [Rgb; 4] = [
        (214, 60, 50),
        (238, 150, 40),
        (240, 200, 60),
        (70, 120, 190),
    ];
    for (i, &(t, across, facing)) in [
        (0.16, 0.2, 1.0),
        (0.24, -0.3, -1.0),
        (0.36, 0.25, 1.0),
        (0.5, -0.2, -1.0),
        (0.64, 0.3, -1.0),
        (0.82, -0.25, 1.0),
    ]
    .iter()
    .enumerate()
    {
        let (x, y) = side(t, across * half(t));
        let d = (y - H) / (PAGE_HEIGHT - H);
        pen.fill(
            mix(ice, BLACK, 0.12),
            &ellipse((x, y), 6.0 * d + 0.5, 0.8 * d + 0.2),
        );
        skater(
            pen,
            (x, y),
            34.0 * d,
            facing,
            coats[i % coats.len()],
            scarves[i % scarves.len()],
        );
    }

    // Children playing in the snow: a sledge pulled along, a snowball
    // fight and a snowman.
    snowman(pen, (184.0, 252.0), 22.0);
    sledge(pen, (126.0, 286.0), 26.0, (52, 110, 170), (200, 60, 60));
    let throwers = [
        ((150.0, 270.0), 1.0, (214, 140, 40)),
        ((196.0, 282.0), -1.0, (90, 140, 90)),
    ];
    for (at, facing, coat) in throwers {
        child(pen, at, 18.0, coat, facing, true);
    }
    for (x, y, r) in [
        (162.0, 255.0, 1.4),
        (172.0, 252.0, 1.3),
        (184.0, 262.0, 1.2),
    ] {
        pen.circles(mix(tint, WHITE, 0.3), &[((x, y), r + 0.25)]);
        pen.circles(WHITE, &[((x, y), r)]);
    }

    // Dry reeds sticking out of the snow in front, and falling snow.
    for (x, y) in [
        (6.0, 292.0),
        (22.0, 296.0),
        (188.0, 290.0),
        (204.0, 296.0),
        (176.0, 297.0),
    ] {
        tuft(
            pen,
            &mut rng,
            (x, y),
            14.0,
            &[(176, 150, 102), (150, 124, 86), (196, 176, 128)],
        );
    }
    let flakes: Vec<(Point, f64)> = (0..90)
        .map(|_| {
            (
                (
                    rng.range(0.0, PAGE_WIDTH),
                    rng.range(TOP + 2.0, PAGE_HEIGHT),
                ),
                rng.range(0.35, 0.9),
            )
        })
        .collect();
    pen.circles(mix(tint, WHITE, 0.25), &flakes[..45]);
    pen.circles(WHITE, &flakes[45..]);
}

/// A pine under snow: dark tiers with white on top of each.
fn snowy_pine(pen: &mut Pen, (x, y): Point, height: f64) {
    pine(pen, (x, y), height, (70, 104, 88));
    let caps: Vec<Vec<Point>> = (0..3)
        .map(|k| {
            let k = f64::from(k);
            let bottom = y - height * (0.12 + 0.26 * k);
            let tip = bottom - height * (0.5 - 0.06 * k);
            let w = height * 0.42 * (1.0 - 0.27 * k) / 2.0;
            vec![
                (x, tip),
                (x + w * 0.55, bottom - (bottom - tip) * 0.42),
                (x + w * 0.1, bottom - (bottom - tip) * 0.5),
                (x - w * 0.35, bottom - (bottom - tip) * 0.38),
                (x - w * 0.55, bottom - (bottom - tip) * 0.45),
            ]
        })
        .collect();
    pen.fill_all(WHITE, &caps);
}

/// A child, `s` mm tall, standing; with one arm up throwing a snowball if
/// `throwing`.
fn child(pen: &mut Pen, (x, y): Point, s: f64, coat: Rgb, facing: f64, throwing: bool) {
    let f = facing;
    let dark = (58, 54, 60);
    let legs: Vec<(Point, Point)> = [-0.08, 0.08]
        .iter()
        .map(|&dx| ((x + dx * s, y - 0.36 * s), (x + dx * s * 1.4, y)))
        .collect();
    pen.strokes(dark, 0.09 * s, &legs);
    pen.fill(
        coat,
        &[
            (x - 0.18 * s, y - 0.32 * s),
            (x - 0.12 * s, y - 0.72 * s),
            (x + 0.12 * s, y - 0.72 * s),
            (x + 0.18 * s, y - 0.32 * s),
        ],
    );
    let shoulder = (x + f * 0.08 * s, y - 0.68 * s);
    if throwing {
        let hand = (x - f * 0.22 * s, y - 0.98 * s);
        pen.line(
            coat,
            0.08 * s,
            &[shoulder, (x - f * 0.1 * s, y - 0.9 * s), hand],
        );
        pen.circles((214, 224, 238), &[(hand, 0.07 * s)]);
        pen.circles(WHITE, &[(hand, 0.055 * s)]);
    }
    pen.line(
        coat,
        0.08 * s,
        &[
            (x - f * 0.08 * s, y - 0.66 * s),
            (x + f * 0.16 * s, y - 0.48 * s),
        ],
    );
    let head = (x, y - 0.83 * s);
    pen.circles((238, 208, 186), &[(head, 0.11 * s)]);
    pen.fill(
        mix(coat, BLACK, 0.25),
        &arc(
            (head.0, head.1 - 0.01 * s),
            0.12 * s,
            0.11 * s,
            PI,
            2.0 * PI,
            10,
        ),
    );
    pen.circles(WHITE, &[((head.0, head.1 - 0.13 * s), 0.04 * s)]);
}

/// A wooden sledge with a child on it, pulled by another child on a rope.
fn sledge(pen: &mut Pen, (x, y): Point, s: f64, coat: Rgb, other: Rgb) {
    let wood = (150, 100, 64);
    pen.fill(
        mix((214, 224, 238), WHITE, 0.3),
        &ellipse((x, y + 0.02 * s), 0.5 * s, 0.05 * s),
    );
    // Runners curling up at the front, and the seat.
    let runner: Vec<Point> = (0..=10)
        .map(|i| f64::from(i) / 10.0)
        .map(|t| {
            (
                x - 0.4 * s + 0.8 * s * t,
                y - 0.02 * s - if t > 0.8 { (t - 0.8) * 0.6 * s } else { 0.0 },
            )
        })
        .collect();
    pen.line(wood, 0.04 * s, &runner);
    pen.strokes(
        wood,
        0.03 * s,
        &[
            ((x - 0.3 * s, y - 0.02 * s), (x - 0.3 * s, y - 0.12 * s)),
            ((x + 0.15 * s, y - 0.02 * s), (x + 0.15 * s, y - 0.12 * s)),
        ],
    );
    pen.fill(
        mix(wood, WHITE, 0.15),
        &[
            (x - 0.38 * s, y - 0.12 * s),
            (x + 0.28 * s, y - 0.12 * s),
            (x + 0.28 * s, y - 0.17 * s),
            (x - 0.38 * s, y - 0.17 * s),
        ],
    );
    // The child sitting on it.
    let seat = (x - 0.08 * s, y - 0.17 * s);
    pen.line((58, 54, 60), 0.08 * s, &[seat, (x + 0.16 * s, y - 0.2 * s)]);
    pen.fill(
        coat,
        &[
            (seat.0 - 0.1 * s, seat.1),
            (seat.0 - 0.06 * s, seat.1 - 0.3 * s),
            (seat.0 + 0.1 * s, seat.1 - 0.3 * s),
            (seat.0 + 0.12 * s, seat.1),
        ],
    );
    let head = (seat.0 + 0.02 * s, seat.1 - 0.4 * s);
    pen.circles((238, 208, 186), &[(head, 0.09 * s)]);
    pen.fill(
        mix(coat, BLACK, 0.25),
        &arc(
            (head.0, head.1 - 0.01 * s),
            0.1 * s,
            0.09 * s,
            PI,
            2.0 * PI,
            10,
        ),
    );
    // The rope, and the child pulling it.
    let puller = (x + 0.78 * s, y);
    pen.line(
        (120, 90, 60),
        0.015 * s,
        &[
            (x + 0.38 * s, y - 0.12 * s),
            (puller.0 - 0.1 * s, y - 0.42 * s),
        ],
    );
    child(pen, puller, 0.75 * s, other, -1.0, false);
}

/// A snowman with a hat, a carrot nose and a scarf, `s` mm tall.
fn snowman(pen: &mut Pen, (x, y): Point, s: f64) {
    let shade = (214, 224, 238);
    for (cy, r) in [
        (y - 0.2 * s, 0.22 * s),
        (y - 0.52 * s, 0.16 * s),
        (y - 0.76 * s, 0.11 * s),
    ] {
        pen.circles(shade, &[((x, cy), r)]);
        pen.circles(WHITE, &[((x - r * 0.12, cy - r * 0.1), r * 0.9)]);
    }
    pen.fill(
        (50, 46, 48),
        &[
            (x - 0.12 * s, y - 0.85 * s),
            (x + 0.12 * s, y - 0.85 * s),
            (x + 0.12 * s, y - 0.88 * s),
            (x + 0.08 * s, y - 0.88 * s),
            (x + 0.08 * s, y - s),
            (x - 0.08 * s, y - s),
            (x - 0.08 * s, y - 0.88 * s),
            (x - 0.12 * s, y - 0.88 * s),
        ],
    );
    pen.fill(
        (236, 132, 52),
        &[
            (x, y - 0.77 * s),
            (x - 0.12 * s, y - 0.75 * s),
            (x, y - 0.74 * s),
        ],
    );
    pen.line(
        (200, 60, 50),
        0.04 * s,
        &[
            (x - 0.12 * s, y - 0.66 * s),
            (x + 0.12 * s, y - 0.66 * s),
            (x + 0.15 * s, y - 0.55 * s),
        ],
    );
    pen.strokes(
        (110, 84, 64),
        0.02 * s,
        &[
            ((x - 0.15 * s, y - 0.55 * s), (x - 0.32 * s, y - 0.7 * s)),
            ((x + 0.15 * s, y - 0.55 * s), (x + 0.3 * s, y - 0.68 * s)),
        ],
    );
}
