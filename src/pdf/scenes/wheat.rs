//! Bakken: a field of ripe wheat at harvest time, with sheaves standing in
//! rows, swallows overhead, and poppies and cornflowers between the ears in
//! front.

use super::prelude::*;

pub(super) fn wheat(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(37);
    const H: f64 = 166.0;
    let gold = mix((236, 200, 108), tint, 0.15);
    let straw = (222, 184, 96);

    // The sun, high in the sky.
    let sun = (176.0, 140.0);
    pen.circles((250, 214, 110), &[(sun, 9.0)]);
    let rays: Vec<(Point, Point)> = (0..12)
        .map(|k| {
            let a = PI / 6.0 * f64::from(k);
            (
                (sun.0 + 11.5 * a.cos(), sun.1 + 11.5 * a.sin()),
                (sun.0 + 14.5 * a.cos(), sun.1 + 14.5 * a.sin()),
            )
        })
        .collect();
    pen.strokes((246, 196, 90), 0.8, &rays);
    for (at, width) in [
        ((40.0, 142.0), 34.0),
        ((120.0, 134.0), 28.0),
        ((112.0, 152.0), 22.0),
    ] {
        cloud(pen, &mut rng, at, width, (226, 232, 240));
    }
    for (x, y, span) in [
        (92.0, 150.0, 3.0),
        (104.0, 144.0, 2.6),
        (150.0, 154.0, 2.4),
        (72.0, 156.0, 2.2),
    ] {
        bird(pen, (x, y), span, (70, 78, 96));
    }

    // Hills in the distance: meadows with trees and a farm.
    let far = |x: f64| H - 6.0 - 5.0 * (x / 30.0 + 2.0).sin() - 2.0 * (x / 12.0).sin();
    pen.fill((184, 206, 152), &below(far));
    let mut x = rng.range(0.0, 8.0);
    while x < PAGE_WIDTH {
        if !(140.0..170.0).contains(&x) {
            let r = rng.range(1.2, 2.4);
            crown(pen, &mut rng, (x, far(x) + 1.0 - r), r, (124, 156, 112));
        }
        x += rng.range(5.0, 16.0);
    }
    house(
        pen,
        (146.0, far(152.0) + 2.0),
        9.0,
        5.0,
        (176, 92, 72),
        (92, 84, 80),
        false,
    );
    // A field of young green wheat, then the ripe field in front.
    let middle = |x: f64| 172.0 + 3.0 * (x / 25.0 + 1.0).sin();
    pen.fill((206, 214, 140), &below(middle));
    let field = |x: f64| 180.0 + 5.0 * (x / 40.0 + 1.0).sin();
    pen.fill(gold, &below(field));
    // Rows in the wheat, following the roll of the land.
    let mut offset = 2.0;
    while offset < 130.0 {
        let row = curve(|x| field(x) + offset * (1.0 - 0.02 * (x / 40.0 + 1.0).sin()));
        pen.line(mix(gold, BLACK, 0.08), 0.25 + offset * 0.008, &row);
        offset *= 1.22;
    }

    // Sheaves in rows, smaller further away.
    for (y, s, xs) in [
        (196.0, 0.7, &[24.0, 56.0, 88.0, 134.0, 168.0, 198.0][..]),
        (214.0, 1.05, &[12.0, 62.0, 118.0, 176.0][..]),
        (242.0, 1.6, &[38.0, 156.0][..]),
    ] {
        for &x in xs {
            let at = (x + rng.range(-3.0, 3.0), y + rng.range(-2.0, 2.0));
            sheaf(pen, &mut rng, at, s, straw);
        }
    }

    // A tractor at work in the field, leaving a trail of dust.
    tractor(pen, &mut rng, (92.0, 234.0), 26.0);

    // Tall wheat in front, with poppies and cornflowers.
    for (y, shade) in [(250.0, 0.02), (262.0, 0.04), (276.0, 0.06)] {
        pen.fill(
            mix(gold, BLACK, shade),
            &below(|x| y + 3.0 * (x / 33.0).sin()),
        );
    }
    let straw = (204, 158, 66);
    let mut stalks: Vec<(f64, f64)> = (0..130)
        .map(|_| (rng.range(-4.0, PAGE_WIDTH + 4.0), rng.range(30.0, 56.0)))
        .collect();
    stalks.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (i, (x, height)) in stalks.into_iter().enumerate() {
        let lean = rng.range(-0.18, 0.12);
        let base = (x, PAGE_HEIGHT + 2.0);
        let top = (x + lean * height, base.1 - height);
        pen.line(
            mix(straw, BLACK, 0.05),
            0.4,
            &[base, (x + lean * height * 0.4, base.1 - height * 0.55), top],
        );
        let angle = -PI / 2.0 + lean;
        let ear = (top.0 + 2.6 * angle.cos(), top.1 + 2.6 * angle.sin());
        pen.stamps(
            mix(straw, WHITE, 0.1),
            Stamp::Leaf,
            &[(ear, 6.0, 1.7, angle)],
        );
        let tip = (ear.0 + 3.0 * angle.cos(), ear.1 + 3.0 * angle.sin());
        let awns: Vec<(Point, Point)> = [-0.25, 0.0, 0.25]
            .iter()
            .map(|&a| {
                (
                    tip,
                    (
                        tip.0 + 3.5 * (angle + a).cos(),
                        tip.1 + 3.5 * (angle + a).sin(),
                    ),
                )
            })
            .collect();
        pen.strokes(mix(straw, WHITE, 0.2), 0.15, &awns);
        if i % 3 != 0 {
            let at = (x + rng.range(-3.0, 3.0), PAGE_HEIGHT + 2.0);
            let tall = height * rng.range(0.6, 0.85);
            flower(pen, &mut rng, at, tall, i % 10 == 4);
        }
    }
}

/// A sheaf of wheat standing in the field (korenschoof), tied in the
/// middle, `s` units big (about 13 mm tall at 1).
fn sheaf(pen: &mut Pen, rng: &mut Random, (x, y): Point, s: f64, straw: Rgb) {
    pen.fill(
        mix(straw, BLACK, 0.2),
        &ellipse((x + 3.0 * s, y), 7.0 * s, 1.2 * s),
    );
    let outline = [
        (x - 6.0 * s, y),
        (x - 3.0 * s, y - 6.0 * s),
        (x - 4.8 * s, y - 11.0 * s),
        (x, y - 13.0 * s),
        (x + 4.8 * s, y - 11.0 * s),
        (x + 3.0 * s, y - 6.0 * s),
        (x + 6.0 * s, y),
    ];
    pen.fill(straw, &outline);
    pen.fill(
        mix(straw, BLACK, 0.12),
        &[
            (x, y),
            (x, y - 13.0 * s),
            (x + 4.8 * s, y - 11.0 * s),
            (x + 3.0 * s, y - 6.0 * s),
            (x + 6.0 * s, y),
        ],
    );
    let lines: Vec<(Point, Point)> = (0..9)
        .map(|k| {
            let t = f64::from(k) / 8.0 - 0.5;
            ((x + t * 11.0 * s, y), (x + t * 5.0 * s, y - 6.0 * s))
        })
        .collect();
    pen.strokes(mix(straw, BLACK, 0.22), 0.2 * s + 0.1, &lines);
    pen.line(
        (120, 84, 50),
        0.7 * s,
        &[(x - 3.2 * s, y - 6.2 * s), (x + 3.2 * s, y - 6.2 * s)],
    );
    let ears: Vec<_> = (0..9)
        .map(|k| {
            let t = f64::from(k) / 8.0 - 0.5;
            let angle = -PI / 2.0 + t * 1.6 + rng.range(-0.1, 0.1);
            (
                (x + t * 8.5 * s, y - 11.8 * s + t.abs() * 2.0 * s),
                3.2 * s,
                1.1 * s,
                angle,
            )
        })
        .collect();
    pen.stamps(mix(straw, WHITE, 0.15), Stamp::Leaf, &ears);
}

/// A poppy (klaproos) or a cornflower (korenbloem) on a thin stem.
fn flower(pen: &mut Pen, rng: &mut Random, (x, y): Point, height: f64, cornflower: bool) {
    let head = (x + rng.range(-1.5, 1.5), y - height);
    pen.line(
        (112, 142, 84),
        0.35,
        &[(x, y), (x + (head.0 - x) * 0.5, y - height * 0.5), head],
    );
    if cornflower {
        let petals: Vec<_> = (0..7)
            .map(|k| {
                let a = f64::from(k) * 2.0 * PI / 7.0;
                (
                    (head.0 + 1.1 * a.cos(), head.1 + 1.1 * a.sin()),
                    2.0,
                    0.9,
                    a,
                )
            })
            .collect();
        pen.stamps((88, 124, 208), Stamp::Leaf, &petals);
        pen.circles((60, 70, 140), &[(head, 0.5)]);
    } else {
        let petals: Vec<(Point, f64)> = (0..4)
            .map(|k| {
                let a = f64::from(k) * PI / 2.0 + 0.4;
                ((head.0 + 1.2 * a.cos(), head.1 + 1.0 * a.sin()), 1.6)
            })
            .collect();
        pen.circles((222, 54, 44), &petals);
        pen.circles((60, 40, 40), &[(head, 0.6)]);
    }
}

/// A red tractor driving to the left, `s` mm long, with dust behind it.
fn tractor(pen: &mut Pen, rng: &mut Random, (x, y): Point, s: f64) {
    let red = (196, 52, 44);
    let dark = (52, 48, 46);
    let dust: Vec<(Point, f64)> = (0..8)
        .map(|k| {
            let k = f64::from(k);
            (
                (
                    x + 0.55 * s + k * 0.12 * s,
                    y - 0.12 * s - k * 0.02 * s + rng.range(-0.03, 0.03) * s,
                ),
                (0.07 + 0.03 * k) * s,
            )
        })
        .collect();
    pen.circles((236, 220, 180), &dust);
    pen.fill(
        mix((236, 200, 108), BLACK, 0.2),
        &ellipse((x, y), 0.55 * s, 0.05 * s),
    );
    // Body: the bonnet in front, the cab behind with a window.
    pen.fill(
        red,
        &[
            (x - 0.5 * s, y - 0.2 * s),
            (x - 0.5 * s, y - 0.4 * s),
            (x + 0.05 * s, y - 0.44 * s),
            (x + 0.05 * s, y - 0.2 * s),
        ],
    );
    pen.fill(
        red,
        &[
            (x + 0.02 * s, y - 0.2 * s),
            (x + 0.02 * s, y - 0.8 * s),
            (x + 0.4 * s, y - 0.8 * s),
            (x + 0.42 * s, y - 0.2 * s),
        ],
    );
    pen.fill(
        (210, 228, 236),
        &[
            (x + 0.08 * s, y - 0.48 * s),
            (x + 0.08 * s, y - 0.74 * s),
            (x + 0.34 * s, y - 0.74 * s),
            (x + 0.35 * s, y - 0.48 * s),
        ],
    );
    pen.fill(
        dark,
        &[
            (x - 0.02 * s, y - 0.84 * s),
            (x + 0.44 * s, y - 0.84 * s),
            (x + 0.44 * s, y - 0.8 * s),
            (x - 0.02 * s, y - 0.8 * s),
        ],
    );
    pen.line(
        dark,
        0.04 * s,
        &[(x - 0.32 * s, y - 0.42 * s), (x - 0.32 * s, y - 0.62 * s)],
    );
    pen.circles(
        (230, 230, 226),
        &[
            ((x - 0.3 * s, y - 0.68 * s), 0.04 * s),
            ((x - 0.26 * s, y - 0.75 * s), 0.05 * s),
        ],
    );
    // Wheels: a large one at the back, a small one in front.
    for (wx, r) in [(x + 0.24 * s, 0.24 * s), (x - 0.36 * s, 0.13 * s)] {
        pen.circles(dark, &[((wx, y - r), r)]);
        pen.circles((214, 190, 70), &[((wx, y - r), r * 0.42)]);
    }
}
