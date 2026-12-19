//! Diner: sunset over a lake. The low sun lights the sky and leaves a
//! glittering path on the water; someone fishes from a rowing boat, and
//! reeds frame the view.

use super::prelude::*;

pub(super) fn lake(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(13);
    const H: f64 = 172.0;
    let sun_x = 72.0;
    let glow = mix(tint, (250, 186, 110), 0.55);
    let dusk = mix(tint, (120, 104, 150), 0.55);

    // The evening sky: almost white high up, warm towards the horizon.
    gradient(
        pen,
        TOP + 3.0,
        H,
        &[
            mix(tint, WHITE, 0.92),
            mix(tint, WHITE, 0.45),
            mix(tint, glow, 0.6),
            glow,
        ],
    );
    pen.circles(mix(glow, WHITE, 0.35), &[((sun_x, H - 2.0), 19.0)]);
    pen.circles(
        mix(tint, (250, 196, 110), 0.75),
        &[((sun_x, H - 2.0), 12.0)],
    );
    // Long clouds, lit from below.
    for (x0, x1, y) in [
        (96.0, 176.0, 146.0),
        (118.0, 204.0, 152.0),
        (8.0, 60.0, 150.0),
        (30.0, 52.0, 155.5),
    ] {
        pen.line(mix(dusk, tint, 0.35), 2.6, &[(x0, y), (x1, y)]);
        pen.line(
            mix(glow, WHITE, 0.2),
            0.7,
            &[(x0 + 3.0, y + 1.3), (x1 - 6.0, y + 1.3)],
        );
    }
    for (x, y, span) in [
        (150.0, 136.0, 4.0),
        (156.0, 140.0, 3.6),
        (162.0, 144.0, 3.2),
        (144.0, 140.0, 3.6),
        (138.0, 144.0, 3.2),
        (168.0, 148.0, 2.8),
    ] {
        bird(pen, (x, y), span, mix(dusk, BLACK, 0.3));
    }

    // The far shore: low hills with trees, in the haze of the evening.
    let shore =
        |x: f64| H - 3.0 - 4.0 * ((x - 150.0) / 40.0).cos().max(0.0) - 1.5 * (x / 9.0).sin().abs();
    pen.fill(mix(dusk, glow, 0.25), &below_fine(shore, 1.0));
    let mut trees = Vec::new();
    let mut x = 94.0;
    while x < PAGE_WIDTH + 3.0 {
        // The woods thin out towards the left.
        let grow = ((x - 94.0) / 30.0).clamp(0.25, 1.0);
        trees.push((
            x,
            shore(x) - rng.range(1.0, 3.0) * grow,
            rng.range(2.0, 3.6) * grow,
        ));
        x += rng.range(2.0, 4.5);
    }
    // Only between the tree tops and the shore line, so gaps stay open.
    let tops = scallop(&trees, PAGE_HEIGHT);
    let mut woods: Vec<Point> = (0..=420)
        .map(|i| f64::from(i) * 0.5)
        .map(|x| (x, tops(x).min(shore(x) + 0.3)))
        .collect();
    woods.extend(
        (0..=420)
            .rev()
            .map(|i| f64::from(i) * 0.5)
            .map(|x| (x, shore(x) + 0.3)),
    );
    pen.fill(mix(dusk, BLACK, 0.05), &woods);
    church(
        pen,
        (24.0, H - 1.0),
        13.0,
        mix(dusk, glow, 0.15),
        mix(dusk, BLACK, 0.1),
    );

    // The lake reflects the sky: bright near the horizon, darker in front.
    let water = [
        mix(glow, WHITE, 0.2),
        mix(tint, glow, 0.4),
        mix(tint, dusk, 0.45),
        mix(dusk, (70, 92, 130), 0.4),
    ];
    for i in 0..16 {
        let t = f64::from(i) / 15.0;
        let y = H + (PAGE_HEIGHT - H) * t.powf(1.6);
        pen.fill(ramp(&water, t), &below(|_| y));
    }
    pen.fill(
        mix(dusk, glow, 0.3),
        &[
            (96.0, H),
            (PAGE_WIDTH, H),
            (PAGE_WIDTH, H + 3.2),
            (150.0, H + 2.6),
            (120.0, H + 1.0),
        ],
    );
    // The sun's path: glittering strokes, wider closer by.
    let path: Vec<(Point, Point)> = (0..90)
        .map(|_| {
            let t: f64 = rng.range(0.0, 1.0);
            let y = H + 1.0 + (PAGE_HEIGHT - H - 20.0) * t * t;
            let spread = 4.0 + (y - H) * 0.32;
            let x = sun_x + rng.range(-1.0, 1.0) * spread * rng.range(0.2, 1.0);
            let half = rng.range(0.8, 2.5) * (1.0 + (y - H) * 0.04);
            ((x - half, y), (x + half, y))
        })
        .collect();
    pen.strokes(mix(glow, WHITE, 0.45), 0.55, &path);
    let ripples: Vec<(Point, Point)> = (0..60)
        .map(|_| {
            let y = rng.range(H + 4.0, PAGE_HEIGHT);
            let x = rng.range(0.0, PAGE_WIDTH);
            let half = rng.range(2.0, 6.0) * (0.4 + (y - H) / 120.0);
            ((x - half, y), (x + half, y))
        })
        .collect();
    pen.strokes(mix(tint, WHITE, 0.4), 0.3, &ripples);

    // A rowing boat with someone fishing, and its broken reflection.
    boat(pen, (138.0, 212.0), mix(dusk, BLACK, 0.35));

    // Reeds and cattails on the banks in front, framing the view.
    let bank = mix(dusk, (52, 58, 46), 0.7);
    pen.fill(
        bank,
        &[
            (0.0, 248.0),
            (18.0, 252.0),
            (42.0, 268.0),
            (60.0, PAGE_HEIGHT),
            (0.0, PAGE_HEIGHT),
        ],
    );
    pen.fill(
        bank,
        &[
            (PAGE_WIDTH, 256.0),
            (190.0, 262.0),
            (168.0, 280.0),
            (156.0, PAGE_HEIGHT),
            (PAGE_WIDTH, PAGE_HEIGHT),
        ],
    );
    let reed = mix(bank, (96, 100, 60), 0.35);
    let heads = (84, 54, 40);
    for (x, y, size) in [
        (6.0, 254.0, 60.0),
        (20.0, 262.0, 48.0),
        (34.0, 276.0, 40.0),
        (50.0, 292.0, 30.0),
        (2.0, 280.0, 56.0),
    ] {
        reeds(pen, &mut rng, (x, y), size, reed, heads);
    }
    for (x, y, size) in [
        (204.0, 262.0, 56.0_f64),
        (190.0, 270.0, 46.0),
        (176.0, 284.0, 36.0),
        (166.0, 296.0, 26.0),
        (208.0, 290.0, 50.0),
    ] {
        reeds(pen, &mut rng, (x, y), size.min(y - TOP), reed, heads);
    }
}

/// A rowing boat seen from the side, with an angler and a fishing rod.
fn boat(pen: &mut Pen, (x, y): Point, color: Rgb) {
    let half = 12.0;
    let mut hull = vec![(x - half - 1.5, y - 3.2), (x + half + 2.0, y - 3.6)];
    hull.extend(arc((x, y - 3.4), half, 3.4, 0.0, PI, 16));
    pen.fill(color, &hull);
    // The angler, sitting, with a rod bending out over the water.
    pen.fill(
        color,
        &[
            (x - 3.0, y - 3.0),
            (x - 2.4, y - 8.5),
            (x + 0.8, y - 8.5),
            (x + 1.2, y - 3.0),
        ],
    );
    pen.circles(color, &[((x - 0.6, y - 10.4), 1.6)]);
    pen.fill(
        color,
        &[
            (x - 2.6, y - 11.2),
            (x - 0.6, y - 13.0),
            (x + 1.4, y - 11.2),
        ],
    );
    let tip = (x + 22.0, y - 22.0);
    let rod: Vec<Point> = (0..=8)
        .map(|i| f64::from(i) / 8.0)
        .map(|t| {
            (
                x + 0.5 + (tip.0 - x) * t,
                y - 7.0 + (tip.1 - y + 7.0) * t + 4.0 * t * t,
            )
        })
        .collect();
    pen.line(color, 0.35, &rod);
    pen.line(color, 0.15, &[rod[8], (tip.0 + 1.5, y + 3.0)]);
    pen.line(color, 0.35, &[(x - 6.0, y - 4.0), (x - 13.0, y + 1.5)]);
    // The reflection: dark strokes, broken by the ripples.
    for k in 0..4 {
        let k = f64::from(k);
        pen.line(
            mix(color, WHITE, 0.25 + 0.12 * k),
            1.0,
            &[
                (x - half + k * 2.0, y + 1.2 + k * 1.4),
                (x + half - k * 2.5, y + 1.2 + k * 1.4),
            ],
        );
    }
}
