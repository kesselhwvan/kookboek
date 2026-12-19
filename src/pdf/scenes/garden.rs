//! Salades: a vegetable garden (moestuin). Beds of leeks, carrots,
//! pumpkins, lettuce, red cabbage, radishes and tomatoes run back to a
//! picket fence with sunflowers, a greenhouse and a shed; a scarecrow
//! keeps watch.

use super::prelude::*;

#[derive(Clone, Copy)]
enum Crop {
    Leek,
    Carrot,
    Lettuce,
    Pumpkin,
    Cabbage,
    Radish,
    Tomato,
}

pub(super) fn garden(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(19);
    const H: f64 = 166.0;
    const V: Point = (105.0, H);

    for (at, width) in [((74.0, 138.0), 32.0), ((176.0, 144.0), 26.0)] {
        cloud(pen, &mut rng, at, width, (224, 234, 242));
    }

    // Trees behind the garden, then the greenhouse and the shed.
    let mut x = -2.0;
    while x < PAGE_WIDTH + 2.0 {
        let r = rng.range(3.0, 5.5);
        let color = rng.pick(&[(118, 158, 110), (132, 170, 118), (104, 144, 104)]);
        crown(pen, &mut rng, (x, H - r * 0.9), r, color);
        x += rng.range(4.0, 8.0);
    }
    greenhouse(pen, 14.0, 56.0, H);
    house(
        pen,
        (162.0, H),
        20.0,
        12.0,
        (156, 112, 80),
        (96, 82, 76),
        false,
    );

    // Sunflowers behind a white picket fence.
    for (x, height) in [
        (70.0, 22.0),
        (83.0, 26.0),
        (96.0, 20.0),
        (132.0, 24.0),
        (146.0, 21.0),
    ] {
        sunflower(pen, (x, H + 1.0), height);
    }
    let pickets: Vec<Vec<Point>> = (0..30)
        .map(|i| {
            let x = 58.0 + f64::from(i) * 3.4;
            vec![
                (x, H + 1.0),
                (x, H - 5.5),
                (x + 0.7, H - 7.0),
                (x + 1.4, H - 5.5),
                (x + 1.4, H + 1.0),
            ]
        })
        .collect();
    pen.fill_all((240, 236, 226), &pickets);
    pen.strokes(
        (228, 222, 210),
        0.8,
        &[
            ((58.0, H - 1.5), (159.0, H - 1.5)),
            ((58.0, H - 4.5), (159.0, H - 4.5)),
        ],
    );

    // Beds of dark soil with grass paths in between, all running to the
    // fence, so the garden goes back into the distance.
    pen.fill(mix((166, 200, 130), tint, 0.1), &below(|_| H + 0.5));
    // Wide enough to reach the sides of the page; lettuce in the middle.
    let crops = [
        Crop::Cabbage,
        Crop::Tomato,
        Crop::Leek,
        Crop::Carrot,
        Crop::Pumpkin,
        Crop::Lettuce,
        Crop::Cabbage,
        Crop::Radish,
        Crop::Tomato,
        Crop::Leek,
        Crop::Carrot,
    ];
    let (width, path) = (48.0, 16.0);
    let start = V.0 - (width * crops.len() as f64 + path * (crops.len() - 1) as f64) / 2.0;
    let beds: Vec<(f64, f64, Crop)> = crops
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let x0 = start + i as f64 * (width + path);
            (x0, x0 + width, c)
        })
        .collect();
    for &(x0, x1, _) in &beds {
        pen.fill((126, 94, 72), &wedge(V, x0, x1));
        for edge in [x0, x1] {
            pen.line((182, 148, 108), 1.1, &[V, (edge, PAGE_HEIGHT)]);
        }
    }

    // The crops, row by row from the back to the front, larger closer by.
    let mut d = 0.05;
    let mut scarecrow_done = false;
    while d < 1.12 {
        let y = H + d * (PAGE_HEIGHT - H);
        // A scarecrow on the path right of the lettuce, with a crow on its arm.
        if !scarecrow_done && d > 0.45 {
            let path_mid = V.0 + (start + 5.0 * (width + path) + width + path / 2.0 - V.0) * 0.45;
            scarecrow(pen, (path_mid, H + 0.45 * (PAGE_HEIGHT - H)), 30.0);
            scarecrow_done = true;
        }
        for &(x0, x1, crop) in &beds {
            let (left, right) = (V.0 + (x0 - V.0) * d, V.0 + (x1 - V.0) * d);
            if right < -10.0 || left > PAGE_WIDTH + 10.0 {
                continue;
            }
            for t in [0.2, 0.5, 0.8] {
                let x = left + (right - left) * t + rng.range(-0.03, 0.03) * (right - left);
                plant(pen, &mut rng, crop, (x, y), 7.0 * d, tint);
            }
        }
        d *= 1.13;
    }
}

/// One plant of `crop`, standing on `(x, y)`, about `r` mm in radius.
fn plant(pen: &mut Pen, rng: &mut Random, crop: Crop, (x, y): Point, r: f64, tint: Rgb) {
    match crop {
        Crop::Lettuce => {
            let leaves: Vec<_> = (0..9)
                .map(|k| {
                    let a = f64::from(k) * 2.0 * PI / 9.0 + rng.range(-0.2, 0.2);
                    (
                        (x + r * 0.55 * a.cos(), y - r * 0.4 + r * 0.32 * a.sin()),
                        r * 0.9,
                        r * 0.55,
                        a,
                    )
                })
                .collect();
            pen.stamps((122, 178, 86), Stamp::Leaf, &leaves);
            pen.circles((172, 216, 120), &[((x, y - r * 0.45), r * 0.42)]);
            pen.circles((206, 232, 160), &[((x - r * 0.1, y - r * 0.55), r * 0.2)]);
        }
        Crop::Cabbage => {
            let purple = mix(tint, (120, 70, 126), 0.6);
            let leaves: Vec<_> = (0..8)
                .map(|k| {
                    let a = f64::from(k) * PI / 4.0;
                    (
                        (x + r * 0.6 * a.cos(), y - r * 0.4 + r * 0.3 * a.sin()),
                        r * 0.85,
                        r * 0.6,
                        a,
                    )
                })
                .collect();
            pen.stamps(mix(purple, (110, 150, 140), 0.35), Stamp::Leaf, &leaves);
            pen.circles(purple, &[((x, y - r * 0.5), r * 0.5)]);
            pen.circles(
                mix(purple, WHITE, 0.3),
                &[((x - r * 0.15, y - r * 0.65), r * 0.18)],
            );
        }
        Crop::Carrot => {
            let stems: Vec<(Point, Point)> = (0..7)
                .map(|k| {
                    let a = -PI / 2.0 + (f64::from(k) - 3.0) * 0.22;
                    (
                        (x, y - r * 0.1),
                        (x + r * 1.3 * a.cos(), y - r * 0.1 + r * 1.3 * a.sin()),
                    )
                })
                .collect();
            pen.strokes((104, 164, 76), 0.08 * r + 0.06, &stems);
            let fronds: Vec<(Point, f64)> = stems.iter().map(|&(_, tip)| (tip, r * 0.18)).collect();
            pen.circles((130, 186, 92), &fronds);
            pen.fill(
                (236, 132, 52),
                &ellipse((x, y - r * 0.05), r * 0.22, r * 0.12),
            );
        }
        Crop::Leek => {
            pen.line((232, 236, 218), 0.3 * r, &[(x, y), (x, y - r * 0.7)]);
            let blades: Vec<(Point, Point)> = (0..4)
                .map(|k| {
                    let lean = (f64::from(k) - 1.5) * 0.35;
                    ((x, y - r * 0.6), (x + lean * r, y - r * 1.9))
                })
                .collect();
            pen.strokes((108, 150, 124), 0.2 * r, &blades);
        }
        Crop::Pumpkin => {
            let leaves: Vec<_> = (0..5)
                .map(|k| {
                    let a = PI + f64::from(k) * PI / 4.0;
                    (
                        (x + r * 0.7 * a.cos(), y - r * 0.5 + r * 0.4 * a.sin()),
                        r * 0.9,
                        r * 0.7,
                        a,
                    )
                })
                .collect();
            pen.stamps((96, 150, 80), Stamp::Leaf, &leaves);
            let orange = (232, 128, 40);
            pen.fill(orange, &ellipse((x, y - r * 0.38), r * 0.62, r * 0.42));
            let ribs: Vec<(Point, Point)> = [-0.3, 0.0, 0.3]
                .iter()
                .map(|&dx| ((x + dx * r, y - r * 0.76), (x + dx * r * 1.2, y - r * 0.02)))
                .collect();
            pen.strokes(mix(orange, BLACK, 0.2), 0.06 * r, &ribs);
            pen.line(
                (110, 120, 60),
                0.12 * r,
                &[(x, y - r * 0.78), (x + r * 0.1, y - r * 0.98)],
            );
        }
        Crop::Radish => {
            let leaves: Vec<_> = (0..4)
                .map(|k| {
                    let a = -PI / 2.0 + (f64::from(k) - 1.5) * 0.45;
                    (
                        (x + r * 0.45 * a.cos(), y - r * 0.3 + r * 0.45 * a.sin()),
                        r * 0.8,
                        r * 0.4,
                        a,
                    )
                })
                .collect();
            pen.stamps((104, 162, 82), Stamp::Leaf, &leaves);
            pen.circles(
                mix(tint, (210, 40, 70), 0.6),
                &[((x, y - r * 0.12), r * 0.26)],
            );
        }
        Crop::Tomato => {
            pen.line(
                (150, 116, 80),
                0.1 * r,
                &[(x + r * 0.1, y), (x + r * 0.1, y - r * 2.6)],
            );
            crown(pen, rng, (x, y - r * 1.3), r * 0.9, (96, 150, 82));
            let fruit: Vec<(Point, f64)> = (0..4)
                .map(|_| {
                    (
                        (x + rng.range(-0.6, 0.6) * r, y - r * rng.range(0.7, 1.9)),
                        r * 0.2,
                    )
                })
                .collect();
            pen.circles((222, 62, 50), &fruit);
        }
    }
}

/// A glass greenhouse (kas) on a low brick wall, from `x0` to `x1`.
fn greenhouse(pen: &mut Pen, x0: f64, x1: f64, ground: f64) {
    let eave = ground - 12.0;
    let ridge = (f64::midpoint(x0, x1), ground - 21.0);
    pen.fill(
        (222, 236, 240),
        &[(x0, ground), (x0, eave), (x1, eave), (x1, ground)],
    );
    pen.fill(
        (206, 226, 234),
        &[(x0 - 1.5, eave), ridge, (x1 + 1.5, eave)],
    );
    pen.fill(
        (172, 112, 92),
        &[
            (x0, ground),
            (x0, ground - 2.5),
            (x1, ground - 2.5),
            (x1, ground),
        ],
    );
    let frame = (250, 250, 248);
    let mut bars = Vec::new();
    let mut x = x0;
    while x <= x1 + 0.1 {
        bars.push(((x, ground - 2.5), (x, eave)));
        let t = (x - x0) / (x1 - x0);
        bars.push((
            (x, eave),
            (
                ridge.0 + (x - ridge.0) * 0.1,
                ridge.1 + (eave - ridge.1) * (t - 0.5).abs() * 0.2,
            ),
        ));
        x += (x1 - x0) / 8.0;
    }
    bars.push(((x0 - 1.5, eave), ridge));
    bars.push((ridge, (x1 + 1.5, eave)));
    bars.push(((x0, eave), (x1, eave)));
    pen.strokes(frame, 0.45, &bars);
    // Plants inside, seen through the glass.
    let inside: Vec<(Point, f64)> = (0..9)
        .map(|i| {
            (
                (
                    x0 + 3.0 + f64::from(i) * (x1 - x0 - 6.0) / 8.0,
                    ground - 4.5,
                ),
                1.8,
            )
        })
        .collect();
    pen.circles((168, 204, 160), &inside);
}

/// A sunflower standing on `base`, `height` mm tall.
fn sunflower(pen: &mut Pen, (x, y): Point, height: f64) {
    let green = (104, 150, 80);
    let head = (x + 0.8, y - height);
    pen.line(green, 0.7, &[(x, y), (x + 0.3, y - height * 0.5), head]);
    pen.stamps(
        green,
        Stamp::Leaf,
        &[
            ((x - 2.0, y - height * 0.45), 4.0, 2.0, -0.6),
            ((x + 2.3, y - height * 0.65), 3.6, 1.8, 0.6),
        ],
    );
    let petals: Vec<_> = (0..12)
        .map(|k| {
            let a = f64::from(k) * PI / 6.0;
            (
                (head.0 + 2.6 * a.cos(), head.1 + 2.6 * a.sin()),
                2.6,
                1.1,
                a,
            )
        })
        .collect();
    pen.stamps((246, 196, 40), Stamp::Leaf, &petals);
    pen.circles((120, 80, 44), &[(head, 1.7)]);
}

/// A scarecrow (vogelverschrikker) on a pole, `s` mm tall, with a crow on
/// its arm.
fn scarecrow(pen: &mut Pen, (x, y): Point, s: f64) {
    let wood = (138, 100, 70);
    let straw = (226, 190, 96);
    pen.line(wood, 0.06 * s, &[(x, y), (x, y - 0.8 * s)]);
    pen.line(
        wood,
        0.05 * s,
        &[(x - 0.4 * s, y - 0.62 * s), (x + 0.4 * s, y - 0.62 * s)],
    );
    // A checked shirt with straw sticking out of the sleeves.
    let shirt = (196, 70, 60);
    pen.fill(
        shirt,
        &[
            (x - 0.34 * s, y - 0.67 * s),
            (x + 0.34 * s, y - 0.67 * s),
            (x + 0.34 * s, y - 0.57 * s),
            (x + 0.15 * s, y - 0.56 * s),
            (x + 0.17 * s, y - 0.3 * s),
            (x - 0.17 * s, y - 0.3 * s),
            (x - 0.15 * s, y - 0.56 * s),
            (x - 0.34 * s, y - 0.57 * s),
        ],
    );
    pen.strokes(
        mix(shirt, BLACK, 0.3),
        0.012 * s,
        &[
            ((x - 0.16 * s, y - 0.48 * s), (x + 0.16 * s, y - 0.48 * s)),
            ((x - 0.16 * s, y - 0.38 * s), (x + 0.16 * s, y - 0.38 * s)),
            ((x - 0.06 * s, y - 0.66 * s), (x - 0.06 * s, y - 0.3 * s)),
            ((x + 0.06 * s, y - 0.66 * s), (x + 0.06 * s, y - 0.3 * s)),
        ],
    );
    let tufts: Vec<(Point, Point)> = [-1.0, 1.0]
        .iter()
        .flat_map(|&side| {
            (0..3).map(move |k| {
                let dy = (f64::from(k) - 1.0) * 0.03 * s;
                (
                    (x + side * 0.34 * s, y - 0.62 * s + dy),
                    (x + side * 0.42 * s, y - 0.62 * s + dy * 2.0),
                )
            })
        })
        .collect();
    pen.strokes(straw, 0.015 * s, &tufts);
    // Head: a sack with a straw hat.
    pen.circles((214, 190, 146), &[((x, y - 0.76 * s), 0.09 * s)]);
    pen.circles(
        (60, 50, 40),
        &[
            ((x - 0.03 * s, y - 0.77 * s), 0.012 * s),
            ((x + 0.03 * s, y - 0.77 * s), 0.012 * s),
        ],
    );
    pen.fill(
        straw,
        &[
            (x - 0.17 * s, y - 0.82 * s),
            (x + 0.17 * s, y - 0.82 * s),
            (x + 0.08 * s, y - 0.85 * s),
            (x + 0.06 * s, y - 0.95 * s),
            (x - 0.06 * s, y - 0.95 * s),
            (x - 0.08 * s, y - 0.85 * s),
        ],
    );
    // The crow, perched at the end of the right arm.
    let crow = (x + 0.33 * s, y - 0.69 * s);
    let black = (40, 38, 42);
    pen.stamps(black, Stamp::Leaf, &[(crow, 0.14 * s, 0.07 * s, -0.3)]);
    pen.circles(
        black,
        &[((crow.0 + 0.06 * s, crow.1 - 0.035 * s), 0.028 * s)],
    );
    pen.fill(
        (90, 80, 60),
        &[
            (crow.0 + 0.085 * s, crow.1 - 0.04 * s),
            (crow.0 + 0.12 * s, crow.1 - 0.03 * s),
            (crow.0 + 0.085 * s, crow.1 - 0.025 * s),
        ],
    );
}
