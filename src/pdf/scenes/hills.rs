//! Any chapter without a scene of its own: rolling hills with trees, in
//! the chapter's colour.

use super::prelude::*;

pub(super) fn hills(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(5);
    const H: f64 = 166.0;
    let sun = mix(tint, (250, 190, 90), 0.45);
    pen.circles(sun, &[((152.0, 150.0), 13.0)]);
    let greens: [Rgb; 4] = [
        (206, 224, 180),
        (176, 208, 150),
        (146, 188, 124),
        (120, 166, 104),
    ];
    let layers: [fn(f64) -> f64; 4] = [
        |x| H + 4.0 * (x / 23.0).sin() + 3.0 * (x / 9.0 + 1.0).sin(),
        |x| H + 16.0 + 7.0 * (x / 31.0 + 2.0).sin() + 2.0 * (x / 11.0).sin(),
        |x| H + 38.0 + 9.0 * (x / 37.0 + 4.0).sin() + 2.5 * (x / 13.0).cos(),
        |x| H + 68.0 + 10.0 * (x / 43.0 + 1.0).sin() + 3.0 * (x / 17.0).cos(),
    ];
    for (k, (layer, green)) in layers.iter().zip(greens).enumerate() {
        pen.fill(mix(green, tint, 0.3), &below(layer));
        // Trees and hedges along the crest of each hill.
        let scale = 0.5 + 0.35 * k as f64;
        let mut x = rng.range(0.0, 20.0);
        while x < PAGE_WIDTH {
            let r = rng.range(2.5, 4.5) * scale;
            let foot = layer(x) + 1.5;
            let top = foot - 2.2 * r;
            if top > TOP {
                trunk(pen, (x, foot), r * 1.4, r * 0.35, mix(BARK, green, 0.3));
                crown(
                    pen,
                    &mut rng,
                    (x, foot - r * 1.4),
                    r,
                    mix(mix(greens[3], tint, 0.25), BLACK, 0.1),
                );
            }
            x += rng.range(14.0, 34.0) / scale;
        }
    }
    // Flowers and grass at the front.
    let flowers: Vec<(Point, f64)> = (0..60)
        .map(|_| {
            (
                (rng.range(0.0, PAGE_WIDTH), rng.range(262.0, PAGE_HEIGHT)),
                rng.range(0.6, 1.2),
            )
        })
        .collect();
    pen.circles(mix(tint, BLACK, 0.15), &flowers);
    for _ in 0..12 {
        let at = (
            rng.range(0.0, PAGE_WIDTH),
            rng.range(275.0, PAGE_HEIGHT + 2.0),
        );
        tuft(pen, &mut rng, at, 8.0, &[GRASS, GRASS_DARK]);
    }
}
