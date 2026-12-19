//! Ontbijt: sunrise over a misty polder. A long, straight ditch runs
//! towards the rising sun, lined with pollard willows; cows graze in the
//! meadows and a village church stands on the horizon.

use super::prelude::*;

pub(super) fn polder(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(3);
    const H: f64 = 168.0;
    // The ditches run to the sun, which is also the vanishing point.
    const V: Point = (148.0, H);

    // The sun, half risen, with a soft glow and thin clouds.
    for (r, t) in [(34.0, 0.62), (25.0, 0.38)] {
        pen.circles(mix(tint, WHITE, t), &[((V.0, H + 1.0), r)]);
    }
    pen.circles(mix(tint, (250, 156, 60), 0.5), &[((V.0, H + 1.0), 14.0)]);
    let streaks = [
        ((14.0, 70.0), 146.0),
        ((92.0, 128.0), 139.0),
        ((168.0, 206.0), 151.0),
        ((38.0, 84.0), 154.0),
        ((112.0, 140.0), 157.0),
    ];
    for ((x0, x1), y) in streaks {
        let color = mix(tint, (242, 176, 152), 0.45);
        pen.line(color, 1.3, &[(x0, y), (x1, y)]);
        pen.line(
            color,
            0.8,
            &[(x0 + (x1 - x0) * 0.3, y + 1.3), (x1 + 6.0, y + 1.3)],
        );
    }
    for (x, y, span) in [
        (112.0, 150.0, 3.4),
        (119.0, 146.0, 2.8),
        (104.0, 145.0, 2.4),
    ] {
        bird(pen, (x, y), span, (96, 96, 110));
    }

    // A village on the horizon: trees, roofs and a church tower.
    let mut row = Vec::new();
    let mut x = -3.0;
    while x < PAGE_WIDTH + 3.0 {
        if (x - V.0).abs() > 10.0 {
            row.push((x, H - rng.range(0.5, 2.0), rng.range(1.6, 3.2)));
        }
        x += rng.range(2.0, 4.0);
    }
    pen.fill((150, 176, 150), &below_fine(scallop(&row, H), 0.5));
    let village = (128, 146, 140);
    for (x, w, h) in [(30.0, 5.0, 3.5), (44.0, 6.0, 4.0), (52.0, 4.0, 3.0)] {
        pen.fill(
            village,
            &[
                (x, H),
                (x, H - h),
                (x + w / 2.0, H - h - w * 0.5),
                (x + w, H - h),
                (x + w, H),
            ],
        );
    }
    church(pen, (38.0, H), 20.0, village, mix(village, BLACK, 0.15));

    // Meadows, a little lighter in the distance.
    let meadow = mix(GRASS, tint, 0.35);
    pen.fill(mix(meadow, WHITE, 0.25), &below(|_| H));
    let depth = |d: f64| H + d * (PAGE_HEIGHT - H);
    for (d, shade) in [(0.1, 0.18), (0.3, 0.1), (0.6, 0.0)] {
        pen.fill(mix(meadow, WHITE, shade), &below(|_| depth(d)));
    }
    // Ditches: across the meadows, and along them towards the sun.
    let water = mix(tint, (164, 196, 218), 0.7);
    for d in [0.05, 0.12, 0.24, 0.45, 0.8] {
        let y = depth(d);
        let h = 0.3 + 2.2 * d;
        pen.fill(
            water,
            &[(0.0, y), (PAGE_WIDTH, y), (PAGE_WIDTH, y + h), (0.0, y + h)],
        );
        pen.line(
            mix(meadow, BLACK, 0.2),
            0.2 + 0.4 * d,
            &[(0.0, y + h), (PAGE_WIDTH, y + h)],
        );
    }
    for bx in [-700.0, -260.0, 360.0, 700.0] {
        pen.fill(water, &wedge(V, bx, bx + 7.0));
    }
    // The main ditch, catching the light of the sun.
    let (left, right) = (40.0, 88.0);
    pen.fill(mix(water, (128, 168, 196), 0.35), &wedge(V, left, right));
    // The sky's reflection, lighter towards the sun.
    pen.fill(mix(water, tint, 0.45), &wedge(V, left + 14.0, right - 14.0));
    let gleam: Vec<(Point, Point)> = (0..40)
        .map(|_| {
            let d = rng.range(0.0, 1.0).powi(2) * 0.9 + 0.01;
            let y = depth(d);
            let centre =
                V.0 + ((left + right) / 2.0 - V.0) * d + rng.range(-0.3, 0.3) * (right - left) * d;
            let half = rng.range(0.6, 2.5) * (0.3 + 2.0 * d);
            ((centre - half, y), (centre + half, y))
        })
        .collect();
    pen.strokes(mix(tint, (252, 214, 140), 0.6), 0.5, &gleam);
    for bx in [left, right] {
        pen.line(mix(meadow, BLACK, 0.25), 0.5, &[V, (bx, PAGE_HEIGHT)]);
    }

    // Morning mist lying over the meadows.
    let mist = mix(meadow, WHITE, 0.62);
    for _ in 0..8 {
        let at = (
            rng.range(-20.0, PAGE_WIDTH + 20.0),
            rng.range(H + 3.0, 186.0),
        );
        pen.fill(
            mist,
            &ellipse(at, rng.range(30.0, 60.0), rng.range(0.5, 1.2)),
        );
    }

    // Pollard willows along the far bank of the ditch, smaller further off.
    let mut willows: Vec<(f64, f64)> = [0.09, 0.13, 0.18, 0.25, 0.34, 0.46, 0.62, 0.84]
        .iter()
        .map(|&d| (d, right + 9.0))
        .collect();
    willows.extend(
        [0.11, 0.16, 0.23, 0.32, 0.44]
            .iter()
            .map(|&d| (d, left - 12.0)),
    );
    willows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (d, bx) in willows {
        let (x, y) = (V.0 + (bx - V.0) * d, depth(d));
        willow(
            pen,
            &mut rng,
            (x, y),
            (4.2 * d).min((y - TOP) / 16.0),
            true,
            false,
        );
    }

    // Cows grazing in the meadows, with their feet between the ditches (at
    // 174, 183, 199, 226 and 271 mm). First where they stand, so the grass
    // can keep clear of them.
    // A whole herd: placed at random, but only on dry land and not on top
    // of each other. Smaller further away.
    let bands = [
        (177.0, 182.0),
        (186.5, 197.0),
        (202.5, 224.0),
        (230.0, 268.0),
        (275.0, 290.0),
    ];
    let mut herd: Vec<(f64, f64, f64)> = vec![
        (176.0, 193.0, 9.0),
        (192.0, 217.0, 12.0),
        (58.0, 214.0, 12.0),
        (28.0, 252.0, 16.0),
        (156.0, 250.0, 15.0),
    ];
    let mut tries = 0;
    while herd.len() < 45 && tries < 8000 {
        tries += 1;
        let (lo, hi) =
            bands[(rng.range(0.0, 1.0).powf(0.7) * bands.len() as f64) as usize % bands.len()];
        let y = rng.range(lo, hi);
        let d = (y - H) / (PAGE_HEIGHT - H);
        let s = 3.0 + 14.0 * d;
        let x = rng.range(s * 0.6, PAGE_WIDTH - s * 0.6);
        // Keep clear of the main ditch, its willows and the side ditches.
        let ditch_l = V.0 + (left - 30.0 - V.0) * d;
        let ditch_r = V.0 + (right + 28.0 - V.0) * d;
        if x + s * 0.6 > ditch_l && x - s * 0.6 < ditch_r {
            continue;
        }
        if [-700.0, -260.0, 360.0, 700.0]
            .iter()
            .any(|&bx| (x - (V.0 + (bx + 3.5 - V.0) * d)).abs() < s * 0.6 + 2.0)
        {
            continue;
        }
        if herd.iter().any(|&(hx, hy, hs)| {
            (hx - x).abs() < (hs + s) * 0.55 && (hy - y).abs() < (hs + s) * 0.3
        }) {
            continue;
        }
        herd.push((x, y, s));
    }
    herd.sort_by(|a, b| a.1.total_cmp(&b.1));

    // Grass and flowers all over the meadows, smaller further back, never in
    // the water; drawn before the cows so they stand in it.
    for _ in 0..170 {
        let y = H + (PAGE_HEIGHT + 2.0 - H) * rng.range(0.12, 1.0).powf(0.7);
        let x = rng.range(0.0, PAGE_WIDTH);
        let d = (y - H) / (PAGE_HEIGHT - H);
        if (x - (V.0 + (left - V.0) * d) + 4.0) * (x - (V.0 + (right - V.0) * d) - 4.0) < 0.0 {
            continue;
        }
        let size = rng.range(0.5, 0.85) * (1.6 + 7.5 * d);
        if herd.iter().any(|&(cx, cy, cs)| {
            (x - cx).abs() < cs * 0.6 && y < cy + size * 0.4 && y > cy - cs * 0.7
        }) {
            continue;
        }
        tuft(
            pen,
            &mut rng,
            (x, y),
            size,
            &[GRASS, GRASS_DARK, (140, 170, 96)],
        );
    }
    let flowers: Vec<(Point, f64)> = (0..60)
        .map(|_| {
            (
                (rng.range(0.0, PAGE_WIDTH), rng.range(196.0, PAGE_HEIGHT)),
                rng.range(0.4, 1.0),
            )
        })
        .filter(|&((x, y), _)| {
            let d = (y - H) / (PAGE_HEIGHT - H);
            (x - (V.0 + (left - V.0) * d) + 3.0) * (x - (V.0 + (right - V.0) * d) - 3.0) > 0.0
        })
        .collect();
    pen.circles((250, 236, 120), &flowers);

    for (x, y, s) in herd {
        let facing = if rng.chance(0.5) { 1.0 } else { -1.0 };
        cow(pen, &mut rng, (x, y), s, facing);
    }

    // Reeds and cattails on the near banks of the ditch.
    for (x, y, size) in [
        (35.0, 295.0, 20.0),
        (29.0, 298.0, 14.0),
        (93.0, 295.0, 20.0),
        (99.0, 298.0, 14.0),
    ] {
        reeds(pen, &mut rng, (x, y), size, (112, 132, 76), (124, 86, 58));
    }
}
