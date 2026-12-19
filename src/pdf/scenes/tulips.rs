//! Lunch: tulip fields in bands of colour from left to right, up to a farm
//! on the horizon.

use super::prelude::*;

pub(super) fn tulips(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(17);
    const H: f64 = 170.0;
    let leaves = mix(GRASS, tint, 0.25);

    // Clouds, then the land on the horizon: a farm and rows of trees.
    for (at, width) in [
        ((58.0, 140.0), 34.0),
        ((150.0, 136.0), 42.0),
        ((190.0, 150.0), 24.0),
    ] {
        cloud(pen, &mut rng, at, width, (222, 232, 242));
    }
    pen.fill(mix(leaves, WHITE, 0.2), &below(|_| H));
    let mut x = -2.0;
    while x < PAGE_WIDTH + 2.0 {
        if !(26.0..64.0).contains(&x) {
            let r = rng.range(1.8, 3.6);
            crown(pen, &mut rng, (x, H - r * 0.8), r, (128, 158, 118));
        }
        x += rng.range(3.0, 8.0);
    }
    farm(pen, &mut rng);

    // The fields: bands of colour running from left to right, every flower
    // a real tulip, smaller towards the horizon. Five rows make a band;
    // a strip of grass separates the bands.
    let colors: [Rgb; 6] = [
        (216, 50, 56),
        (246, 196, 42),
        (236, 112, 152),
        (242, 132, 40),
        (144, 84, 168),
        (248, 242, 232),
    ];
    let foliage = mix(leaves, BLACK, 0.12);
    let mut y = H + 1.2;
    let mut row = 0;
    while y < PAGE_HEIGHT + 14.0 {
        let d = (y - H) / (PAGE_HEIGHT - H);
        let size = 1.0 + 11.0 * d;
        if row % 6 != 5 {
            let color = colors[(row / 6) % colors.len()];
            pen.line(
                foliage,
                size * 0.5,
                &[(0.0, y - size * 0.2), (PAGE_WIDTH, y - size * 0.2)],
            );
            // Close together far away; in front, room to see each flower.
            let step = if size < 6.0 {
                (size * 0.48).max(1.5)
            } else {
                size * 0.6
            };
            // Every other row shifted by half a step, so the flowers interlock.
            let mut x = rng.range(-0.1, 0.1) * step - if row % 2 == 0 { 0.0 } else { step / 2.0 };
            if size < 6.0 {
                // Small tulips far away: stems and flowers, one command each.
                let mut stems = Vec::new();
                let mut heads = Vec::new();
                while x < PAGE_WIDTH + step {
                    let base = (x + rng.range(-0.15, 0.15) * step, y);
                    let head = (base.0, y - size);
                    stems.push((base, head));
                    heads.push((head, 0.36 * size, 0.36 * size, 0.0));
                    x += step;
                }
                pen.strokes(mix(leaves, BLACK, 0.05), 0.08 * size + 0.05, &stems);
                pen.stamps(mix(color, BLACK, 0.05), Stamp::Cup, &heads);
            } else {
                while x < PAGE_WIDTH + step {
                    let at = (x + rng.range(-0.15, 0.15) * step, y);
                    tulip(pen, &mut rng, at, size, color, leaves);
                    x += step;
                }
            }
        }
        y += (size * 0.34).max(1.1);
        row += 1;
    }
}

/// A single tulip standing on `base`, its flower `size` mm above it.
fn tulip(pen: &mut Pen, rng: &mut Random, (x, y): Point, size: f64, color: Rgb, green: Rgb) {
    let lean = rng.range(-0.08, 0.08) * size;
    let head = (x + lean, y - size);
    pen.line(
        green,
        0.07 * size,
        &[(x, y), (x + lean * 0.5, y - size * 0.5), head],
    );
    let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
    let blade = (
        (x + side * 0.12 * size, y - 0.3 * size),
        0.62 * size,
        0.16 * size,
        -PI / 2.0 + side * 0.35,
    );
    pen.stamps(mix(green, BLACK, 0.1), Stamp::Leaf, &[blade]);
    let shade = mix(color, BLACK, rng.range(0.0, 0.12));
    pen.stamps(
        shade,
        Stamp::Cup,
        &[(head, 0.36 * size, 0.36 * size, lean / size)],
    );
    pen.line(
        mix(shade, BLACK, 0.2),
        0.03 * size,
        &[
            (head.0, head.1 - 0.06 * size),
            (head.0, head.1 - 0.34 * size),
        ],
    );
}

/// A small Dutch farm on the horizon: house, barn and trees.
fn farm(pen: &mut Pen, rng: &mut Random) {
    let ground = 170.0;
    crown(pen, rng, (30.0, ground - 9.0), 5.5, (110, 146, 104));
    crown(pen, rng, (61.0, ground - 8.0), 5.0, (118, 152, 108));
    // The barn, with a large dark roof.
    pen.fill(
        (160, 82, 66),
        &[
            (42.0, ground),
            (42.0, ground - 6.0),
            (58.0, ground - 6.0),
            (58.0, ground),
        ],
    );
    pen.fill(
        (78, 74, 72),
        &[
            (40.5, ground - 5.5),
            (45.0, ground - 12.0),
            (55.0, ground - 12.0),
            (59.5, ground - 5.5),
        ],
    );
    pen.fill(
        (236, 232, 222),
        &[
            (48.0, ground),
            (48.0, ground - 3.6),
            (52.0, ground - 3.6),
            (52.0, ground),
        ],
    );
    // The farmhouse in front of it, with a gable and a white window.
    pen.fill(
        (184, 92, 72),
        &[
            (33.0, ground),
            (33.0, ground - 5.0),
            (43.0, ground - 5.0),
            (43.0, ground),
        ],
    );
    pen.fill(
        (96, 84, 80),
        &[
            (32.0, ground - 4.6),
            (38.0, ground - 10.5),
            (44.0, ground - 4.6),
        ],
    );
    pen.fill(
        WHITE,
        &[
            (35.0, ground - 1.6),
            (35.0, ground - 3.4),
            (37.0, ground - 3.4),
            (37.0, ground - 1.6),
        ],
    );
}
