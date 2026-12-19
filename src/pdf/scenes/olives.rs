//! Sauzen, dressings en dips: an olive grove on terraced hills above a blue
//! sea, with a white village on the headland and a sailing boat. In front,
//! pots of basil, rosemary and lavender and a bowl of olives stand on a
//! dry stone wall.

use super::prelude::*;

pub(super) fn olives(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(43);
    const H: f64 = 158.0;
    let sea = mix(tint, (20, 104, 196), 0.7);

    // A bright Mediterranean sky with the sun high up.
    gradient(
        pen,
        TOP + 3.0,
        H,
        &[mix(tint, WHITE, 0.9), mix(tint, WHITE, 0.35)],
    );
    let sun = (180.0, 141.0);
    pen.circles(mix((255, 236, 150), WHITE, 0.4), &[(sun, 14.0)]);
    pen.circles((255, 214, 90), &[(sun, 9.0)]);
    cloud(pen, &mut rng, (120.0, 138.0), 28.0, WHITE);
    for (x, y, span) in [(118.0, 146.0, 3.2), (126.0, 142.0, 2.6), (60.0, 140.0, 2.8)] {
        bird(pen, (x, y), span, (120, 130, 140));
    }

    // The sea, lighter towards the horizon, with glints and a sailing boat.
    gradient(
        pen,
        H,
        200.0,
        &[mix(tint, (60, 150, 210), 0.4), sea, mix(sea, BLACK, 0.1)],
    );
    let glints: Vec<(Point, Point)> = (0..50)
        .map(|_| {
            let y = rng.range(H + 2.0, 196.0);
            let x = rng.range(80.0, PAGE_WIDTH);
            let half = rng.range(1.0, 3.0) * (0.5 + (y - H) / 40.0);
            ((x - half, y), (x + half, y))
        })
        .collect();
    pen.strokes(mix(tint, WHITE, 0.55), 0.3, &glints);
    let boat = (164.0, 170.0);
    pen.fill(
        (92, 84, 80),
        &[
            (boat.0 - 4.0, boat.1),
            (boat.0 + 4.5, boat.1),
            (boat.0 + 3.0, boat.1 + 1.2),
            (boat.0 - 3.0, boat.1 + 1.2),
        ],
    );
    pen.fill(
        WHITE,
        &[
            (boat.0 - 0.2, boat.1 - 0.4),
            (boat.0 - 0.2, boat.1 - 9.0),
            (boat.0 + 4.0, boat.1 - 0.6),
        ],
    );
    pen.fill(
        (240, 240, 236),
        &[
            (boat.0 - 0.6, boat.1 - 0.6),
            (boat.0 - 0.6, boat.1 - 7.0),
            (boat.0 - 3.4, boat.1 - 0.8),
        ],
    );

    // A headland on the left with a white village.
    let cape = |x: f64| 150.0 + 0.0042 * (x - 8.0).powi(2) + 1.5 * (x / 6.0).sin();
    // It slopes down into the sea until the terraces in front hide it.
    let mut headland: Vec<Point> = (0..=60)
        .map(|i| f64::from(i) * 2.0)
        .map(|x| (x, cape(x)))
        .collect();
    headland.extend([(120.0, 200.0), (0.0, 200.0)]);
    pen.fill((150, 176, 112), &headland);
    for _ in 0..18 {
        let x = rng.range(4.0, 62.0);
        let (w, h) = (rng.range(2.2, 3.8), rng.range(1.8, 3.0));
        let y = cape(x) + rng.range(1.0, 6.0);
        pen.fill(
            (250, 248, 242),
            &[(x, y), (x, y - h), (x + w, y - h), (x + w, y)],
        );
        if rng.chance(0.4) {
            pen.fill(
                (200, 112, 76),
                &[
                    (x - 0.3, y - h),
                    (x + w / 2.0, y - h - 1.0),
                    (x + w + 0.3, y - h),
                ],
            );
        }
    }
    pen.fill(
        (250, 248, 242),
        &[
            (30.0, cape(30.0) + 2.0),
            (30.0, cape(30.0) - 7.0),
            (33.0, cape(30.0) - 7.0),
            (33.0, cape(30.0) + 2.0),
        ],
    );
    pen.circles((120, 160, 200), &[((31.5, cape(30.0) - 7.0), 1.6)]);

    // Terraced hills with olive trees, the furthest first.
    let land = |x: f64| 182.0 + 0.07 * x + 3.0 * (x / 25.0).sin();
    pen.fill((226, 198, 112), &below(land));
    let mut offset = 0.0;
    let mut step = 7.0;
    while offset < 80.0 {
        let wall = curve(|x| land(x) + offset + 0.8 * (x / 7.0 + offset).sin());
        // Each terrace: olive trees standing on it, then the wall below.
        let s = 0.35 + offset / 60.0;
        let mut x = rng.range(-4.0, 6.0);
        while x < PAGE_WIDTH + 6.0 {
            let y = land(x) + offset - 0.5;
            let at = (x + rng.range(-2.0, 2.0) * s, y);
            olive_tree(pen, &mut rng, at, 9.0 * s);
            x += rng.range(14.0, 22.0) * s;
        }
        pen.line((226, 220, 204), 0.8 + 0.6 * s, &wall);
        pen.line(
            (170, 160, 132),
            0.4 + 0.2 * s,
            &wall
                .iter()
                .map(|&(x, y)| (x, y + 0.6 + 0.5 * s))
                .collect::<Vec<_>>(),
        );
        offset += step;
        step *= 1.35;
    }

    // A dry stone wall in front, with herbs in pots and a bowl of olives.
    let top = |x: f64| 268.0 + 1.5 * (x / 17.0).sin();
    pen.fill((178, 160, 126), &below(top));
    for row in 0..4 {
        let y = top(0.0) + 4.0 + f64::from(row) * 7.0;
        let mut x = if row % 2 == 0 { -4.0 } else { 2.0 };
        while x < PAGE_WIDTH + 6.0 {
            let w = rng.range(8.0, 14.0);
            let tone = mix((222, 210, 186), (190, 176, 150), rng.range(0.0, 1.0));
            stone(pen, (x + w / 2.0, y), w / 2.0, 3.2, tone);
            x += w + 0.8;
        }
    }
    pot(pen, &mut rng, (36.0, top(36.0)), 20.0, Herb::Rosemary, tint);
    bowl(pen, &mut rng, (78.0, top(78.0)), 20.0);
    pot(pen, &mut rng, (118.0, top(118.0)), 24.0, Herb::Basil, tint);
    pot(
        pen,
        &mut rng,
        (172.0, top(172.0)),
        19.0,
        Herb::Lavender,
        tint,
    );
}

/// A stone in a dry stone wall: a rounded block, lighter on top.
fn stone(pen: &mut Pen, (x, y): Point, rx: f64, ry: f64, color: Rgb) {
    pen.fill(mix(color, BLACK, 0.2), &ellipse((x, y), rx, ry));
    pen.fill(
        color,
        &ellipse((x - rx * 0.06, y - ry * 0.12), rx * 0.92, ry * 0.85),
    );
    pen.fill(
        mix(color, WHITE, 0.3),
        &ellipse((x - rx * 0.25, y - ry * 0.4), rx * 0.5, ry * 0.32),
    );
}

/// An olive tree: a gnarled trunk under a wide, silvery crown.
fn olive_tree(pen: &mut Pen, rng: &mut Random, (x, y): Point, size: f64) {
    let bark = (120, 104, 90);
    let lean = rng.range(-0.3, 0.3);
    let fork = (x + lean * size * 0.5, y - size * 0.55);
    pen.fill(
        bark,
        &[
            (x - size * 0.12, y),
            (fork.0 - size * 0.06, fork.1),
            (fork.0 + size * 0.08, fork.1),
            (x + size * 0.14, y),
        ],
    );
    pen.line(
        bark,
        size * 0.05,
        &[fork, (fork.0 - size * 0.3, fork.1 - size * 0.25)],
    );
    pen.line(
        bark,
        size * 0.05,
        &[fork, (fork.0 + size * 0.35, fork.1 - size * 0.2)],
    );
    let centre = (fork.0, fork.1 - size * 0.35);
    let lobes = |rng: &mut Random, n: usize, dy: (f64, f64), scale: f64| -> Vec<(Point, f64)> {
        (0..n)
            .map(|_| {
                (
                    (
                        centre.0 + rng.range(-0.75, 0.75) * size,
                        centre.1 + rng.range(dy.0, dy.1) * size,
                    ),
                    size * scale * rng.range(0.7, 1.0),
                )
            })
            .collect()
    };
    // Fewer, larger lobes for small trees far away.
    let n = if size < 6.0 { 3 } else { 5 };
    let shade = lobes(rng, n, (-0.05, 0.25), 0.34);
    let body = lobes(rng, n + 2, (-0.3, 0.1), 0.3);
    let light = lobes(rng, n - 1, (-0.35, -0.1), 0.16);
    pen.circles((96, 130, 70), &shade);
    pen.circles((134, 168, 92), &body);
    pen.circles((190, 210, 140), &light);
}

#[derive(Clone, Copy)]
enum Herb {
    Basil,
    Rosemary,
    Lavender,
}

/// A terracotta pot, `width` mm wide at the rim, standing on `base`, with
/// a herb growing in it.
fn pot(pen: &mut Pen, rng: &mut Random, (x, y): Point, width: f64, herb: Herb, tint: Rgb) {
    let clay = (210, 100, 52);
    let h = width * 0.8;
    let rim = y - h;
    let top = rim - width * 0.12;
    // The plant first, so the pot's rim covers its base.
    match herb {
        Herb::Basil => {
            let leaves: Vec<_> = (0..26)
                .map(|_| {
                    let a = rng.range(PI * 1.05, PI * 1.95);
                    let r = rng.range(0.2, 0.62) * width;
                    (
                        (x + r * a.cos(), top + r * 0.9 * a.sin()),
                        width * 0.2,
                        width * 0.13,
                        a + PI / 2.0 + rng.range(-0.5, 0.5),
                    )
                })
                .collect();
            pen.stamps((88, 160, 64), Stamp::Leaf, &leaves[..13]);
            pen.stamps((124, 188, 86), Stamp::Leaf, &leaves[13..]);
        }
        Herb::Rosemary => {
            let needles: Vec<(Point, Point)> = (0..60)
                .map(|_| {
                    let a = rng.range(-0.55, 0.55);
                    let base = (x + rng.range(-0.3, 0.3) * width, top);
                    let length = rng.range(0.4, 1.0) * width;
                    (base, (base.0 + length * a.sin(), base.1 - length * a.cos()))
                })
                .collect();
            pen.strokes((92, 128, 104), 0.35, &needles);
            let flowers: Vec<(Point, f64)> = needles
                .iter()
                .step_by(4)
                .map(|&(_, tip)| (tip, 0.45))
                .collect();
            pen.circles((170, 186, 230), &flowers);
        }
        Herb::Lavender => {
            let stems: Vec<(Point, Point)> = (0..26)
                .map(|_| {
                    let a = rng.range(-0.5, 0.5);
                    let base = (x + rng.range(-0.25, 0.25) * width, top);
                    let length = rng.range(0.7, 1.1) * width;
                    (base, (base.0 + length * a.sin(), base.1 - length * a.cos()))
                })
                .collect();
            pen.strokes((130, 150, 120), 0.3, &stems);
            let spikes: Vec<_> = stems
                .iter()
                .map(|&(b, t)| {
                    let angle = (t.1 - b.1).atan2(t.0 - b.0);
                    (t, width * 0.22, width * 0.07, angle)
                })
                .collect();
            pen.stamps(mix(tint, (134, 96, 186), 0.75), Stamp::Leaf, &spikes);
        }
    }
    pen.fill(
        clay,
        &[
            (x - width * 0.42, rim),
            (x + width * 0.42, rim),
            (x + width * 0.3, y),
            (x - width * 0.3, y),
        ],
    );
    pen.fill(
        mix(clay, BLACK, 0.15),
        &[
            (x + width * 0.12, rim),
            (x + width * 0.42, rim),
            (x + width * 0.3, y),
            (x + width * 0.08, y),
        ],
    );
    pen.fill(
        mix(clay, WHITE, 0.12),
        &[
            (x - width / 2.0, top),
            (x + width / 2.0, top),
            (x + width / 2.0, rim),
            (x - width / 2.0, rim),
        ],
    );
}

/// A ceramic bowl full of green and black olives, `width` mm wide.
fn bowl(pen: &mut Pen, rng: &mut Random, (x, y): Point, width: f64) {
    let rim = y - width * 0.4;
    let olives: Vec<_> = (0..12)
        .map(|_| {
            (
                (
                    x + rng.range(-0.38, 0.38) * width,
                    rim - rng.range(0.0, 0.14) * width,
                ),
                width * 0.13,
                width * 0.09,
                rng.range(-0.4, 0.4),
            )
        })
        .collect();
    pen.stamps((108, 120, 52), Stamp::Leaf, &olives[..7]);
    pen.stamps((68, 52, 62), Stamp::Leaf, &olives[7..]);
    let mut shape = arc((x, rim), width / 2.0, width * 0.4, 0.0, PI, 16);
    shape.push((x + width / 2.0, rim));
    pen.fill((60, 120, 170), &shape);
    pen.line(
        (250, 248, 240),
        0.6,
        &arc(
            (x, rim + width * 0.06),
            width * 0.47,
            width * 0.32,
            0.25,
            PI - 0.25,
            12,
        ),
    );
}
