//! Parts that several scenes share: trees, grass, clouds and rocks.

use super::prelude::*;

/// A tree trunk from `base` up to `height` mm, `width` mm wide at the foot.
pub(super) fn trunk(pen: &mut Pen, (x, y): Point, height: f64, width: f64, color: Rgb) {
    let top = y - height;
    pen.fill(
        color,
        &[
            (x - width / 2.0, y),
            (x - width * 0.3, top),
            (x + width * 0.3, top),
            (x + width / 2.0, y),
        ],
    );
}

/// A leafy crown of overlapping circles around `centre` with radius `r`:
/// shadow at the lower right, the colour itself, light at the upper left.
pub(super) fn crown(pen: &mut Pen, rng: &mut Random, (cx, cy): Point, r: f64, color: Rgb) {
    let dark = mix(color, BLACK, 0.22);
    let light = mix(color, (255, 250, 225), 0.35);
    let lobes = |rng: &mut Random,
                 n: usize,
                 dx: (f64, f64),
                 dy: (f64, f64),
                 size: (f64, f64)|
     -> Vec<(Point, f64)> {
        (0..n)
            .map(|_| {
                let c = (
                    cx + rng.range(dx.0, dx.1) * r,
                    cy + rng.range(dy.0, dy.1) * r,
                );
                (c, r * rng.range(size.0, size.1))
            })
            .collect()
    };
    let shadow = lobes(rng, 5, (-0.45, 0.6), (0.0, 0.45), (0.42, 0.6));
    let body = lobes(rng, 6, (-0.55, 0.5), (-0.5, 0.25), (0.4, 0.58));
    let shine = lobes(rng, 3, (-0.5, 0.05), (-0.55, -0.15), (0.18, 0.3));
    pen.circles(dark, &shadow);
    pen.circles(color, &body);
    pen.circles(light, &shine);
}

/// A pine tree: stacked triangles, `height` mm tall, standing on `base`.
pub(super) fn pine(pen: &mut Pen, (x, y): Point, height: f64, color: Rgb) {
    let width = height * 0.42;
    pen.fill(
        mix(BARK, color, 0.3),
        &[
            (x - 0.5, y),
            (x - 0.4, y - height * 0.2),
            (x + 0.4, y - height * 0.2),
            (x + 0.5, y),
        ],
    );
    let tiers: Vec<Vec<Point>> = (0..3)
        .map(|k| {
            let k = f64::from(k);
            let bottom = y - height * (0.12 + 0.26 * k);
            let w = width * (1.0 - 0.27 * k) / 2.0;
            vec![
                (x - w, bottom),
                (x, bottom - height * (0.5 - 0.06 * k)),
                (x + w, bottom),
            ]
        })
        .collect();
    pen.fill_all(color, &tiers);
}

/// A tuft of grass blades growing from `(x, y)`, bent by the wind.
pub(super) fn tuft(pen: &mut Pen, rng: &mut Random, (x, y): Point, size: f64, colors: &[Rgb]) {
    let wind = rng.range(-0.2, 0.35);
    for _ in 0..(rng.range(6.0, 11.0) as usize) {
        let length = rng.range(0.5, 1.0) * size;
        let lean = rng.range(-0.55, 0.55) + wind;
        let base = (x + rng.range(-0.15, 0.15) * size, y);
        let blade: Vec<Point> = (0..=5)
            .map(|i| {
                let t = f64::from(i) / 5.0;
                (
                    base.0 + length * (lean * t + 0.3 * wind * t * t),
                    base.1 - length * t * (1.0 - 0.15 * t),
                )
            })
            .collect();
        pen.line(rng.pick(colors), 0.06 * size + 0.08, &blade);
    }
}

/// A soft cloud of overlapping circles around `centre`, `width` mm wide.
pub(super) fn cloud(pen: &mut Pen, rng: &mut Random, (cx, cy): Point, width: f64, color: Rgb) {
    let puffs: Vec<(Point, f64)> = (0..9)
        .map(|i| {
            let t = f64::from(i) / 8.0 - 0.5;
            let r = width * (0.16 - 0.2 * t * t) * rng.range(0.85, 1.15);
            (
                (cx + t * width * 0.8, cy - r * 0.4 + rng.range(-0.5, 0.5)),
                r,
            )
        })
        .collect();
    pen.circles(color, &puffs);
    // A flat underside.
    pen.fill(
        color,
        &[
            (cx - width * 0.42, cy),
            (cx + width * 0.42, cy),
            (cx + width * 0.42, cy - 1.5),
            (cx - width * 0.42, cy - 1.5),
        ],
    );
}

/// A boulder: a rounded, slightly faceted shape with light on its upper
/// left, shade below and a cap of moss.
pub(super) fn boulder(
    pen: &mut Pen,
    rng: &mut Random,
    (cx, cy): Point,
    rx: f64,
    ry: f64,
    color: Rgb,
    moss: bool,
) {
    let n = 16;
    let jitter: Vec<f64> = (0..n).map(|_| rng.range(0.9, 1.08)).collect();
    let shape = |scale: f64, dx: f64, dy: f64| -> Vec<Point> {
        (0..n)
            .map(|i| {
                let a = 2.0 * PI * i as f64 / n as f64;
                // Flatter at the bottom, where it rests on the ground.
                let sy = if a.sin() > 0.0 { 0.75 } else { 1.0 };
                (
                    cx + dx + rx * scale * jitter[i] * a.cos(),
                    cy + dy + ry * scale * sy * jitter[i] * a.sin(),
                )
            })
            .collect()
    };
    pen.fill(mix(color, BLACK, 0.25), &shape(1.0, 0.0, 0.0));
    pen.fill(color, &shape(0.9, -rx * 0.06, -ry * 0.1));
    pen.fill(mix(color, WHITE, 0.3), &shape(0.5, -rx * 0.3, -ry * 0.4));
    if moss {
        let cap: Vec<Point> = arc(
            (cx - rx * 0.1, cy - ry * 0.55),
            rx * 0.62,
            ry * 0.42,
            PI * 1.05,
            PI * 1.95,
            14,
        );
        pen.fill(mix(GRASS, color, 0.15), &cap);
    }
}

/// A bird in flight: two shallow arcs meeting in the middle.
pub(super) fn bird(pen: &mut Pen, (x, y): Point, span: f64, color: Rgb) {
    let (w, h) = (span / 4.0, span / 5.0);
    let width = 0.25 + span * 0.05;
    pen.line(color, width, &arc((x - w, y), w, h, PI * 1.1, PI * 1.9, 8));
    pen.line(color, width, &arc((x + w, y), w, h, PI * 1.1, PI * 1.9, 8));
}

/// A strip of land from the vanishing point `v` to the bottom of the page,
/// between `x0` and `x1` there.
pub(super) fn wedge(v: Point, x0: f64, x1: f64) -> Vec<Point> {
    vec![v, (x1, PAGE_HEIGHT), (x0, PAGE_HEIGHT)]
}

/// The colour a share `t` (0 to 1) along a row of colours.
pub(super) fn ramp(colors: &[Rgb], t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0) * (colors.len() - 1) as f64;
    let i = (t as usize).min(colors.len() - 2);
    mix(colors[i], colors[i + 1], t - i as f64)
}

/// A sky that fades from `colors[0]` at `top` to the last colour at
/// `bottom`, in thin bands across the page.
pub(super) fn gradient(pen: &mut Pen, top: f64, bottom: f64, colors: &[Rgb]) {
    let steps = 40;
    for i in 0..steps {
        let t = f64::from(i) / f64::from(steps - 1);
        let y = top + (bottom - top) * f64::from(i) / f64::from(steps);
        pen.fill(
            ramp(colors, t),
            &[
                (0.0, y),
                (PAGE_WIDTH, y),
                (PAGE_WIDTH, bottom),
                (0.0, bottom),
            ],
        );
    }
}

/// A house with a gable roof, a door and a window; with snow on the roof
/// if `snow`.
pub(super) fn house(
    pen: &mut Pen,
    (x, ground): Point,
    width: f64,
    height: f64,
    wall: Rgb,
    roof: Rgb,
    snow: bool,
) {
    let eave = ground - height;
    let ridge = eave - width * 0.55;
    pen.fill(
        wall,
        &[
            (x, ground),
            (x, eave),
            (x + width, eave),
            (x + width, ground),
        ],
    );
    let gable = [
        (x - width * 0.1, eave + 0.3),
        (x + width / 2.0, ridge),
        (x + width * 1.1, eave + 0.3),
    ];
    pen.fill(roof, &gable);
    if snow {
        pen.fill(
            WHITE,
            &[
                (x - width * 0.12, eave + 0.1),
                (x + width / 2.0, ridge - 0.6),
                (x + width * 1.12, eave + 0.1),
                (x + width * 0.8, eave - width * 0.08),
                (x + width * 0.5, eave - width * 0.02),
                (x + width * 0.2, eave - width * 0.1),
            ],
        );
    }
    let door = (x + width * 0.62, x + width * 0.82, ground - height * 0.62);
    pen.fill(
        mix(wall, BLACK, 0.45),
        &[
            (door.0, ground),
            (door.0, door.2),
            (door.1, door.2),
            (door.1, ground),
        ],
    );
    let window = (
        x + width * 0.16,
        ground - height * 0.72,
        width * 0.26,
        height * 0.34,
    );
    pen.fill(
        (246, 230, 170),
        &[
            (window.0, window.1),
            (window.0 + window.2, window.1),
            (window.0 + window.2, window.1 + window.3),
            (window.0, window.1 + window.3),
        ],
    );
}

/// A village church: a nave with a tower and spire, `size` mm tall.
pub(super) fn church(pen: &mut Pen, (x, ground): Point, size: f64, color: Rgb, roof: Rgb) {
    let nave = size * 0.28;
    pen.fill(
        color,
        &[
            (x, ground),
            (x, ground - nave),
            (x + size * 0.55, ground - nave),
            (x + size * 0.55, ground),
        ],
    );
    pen.fill(
        roof,
        &[
            (x - 0.3, ground - nave),
            (x + size * 0.1, ground - nave - size * 0.16),
            (x + size * 0.55, ground - nave - size * 0.16),
            (x + size * 0.6, ground - nave),
        ],
    );
    let (t0, t1) = (x - size * 0.16, x + size * 0.02);
    pen.fill(
        color,
        &[
            (t0, ground),
            (t0, ground - size * 0.62),
            (t1, ground - size * 0.62),
            (t1, ground),
        ],
    );
    pen.fill(
        roof,
        &[
            (t0 - 0.4, ground - size * 0.62),
            ((t0 + t1) / 2.0, ground - size),
            (t1 + 0.4, ground - size * 0.62),
        ],
    );
}

/// One branch: where it starts, its direction (radians from straight up,
/// clockwise), its length and its thickness, all in mm.
#[derive(Clone, Copy)]
pub(super) struct Limb {
    pub(super) start: Point,
    pub(super) angle: f64,
    pub(super) length: f64,
    pub(super) width: f64,
}

/// A bare branch that forks `depth` more times into thinner ones.
pub(super) fn branches(pen: &mut Pen, rng: &mut Random, limb: Limb, depth: u32, color: Rgb) {
    let Limb {
        start,
        angle,
        length,
        width,
    } = limb;
    let bend = rng.range(-0.15, 0.15);
    let mid = (
        start.0 + length * 0.5 * (angle + bend).sin(),
        start.1 - length * 0.5 * (angle + bend).cos(),
    );
    let end = (
        mid.0 + length * 0.5 * angle.sin(),
        mid.1 - length * 0.5 * angle.cos(),
    );
    pen.line(color, width, &[start, mid, end]);
    if depth == 0 {
        return;
    }
    let forks = if rng.chance(0.35) { 3 } else { 2 };
    for k in 0..forks {
        let spread = (f64::from(k) - f64::from(forks - 1) / 2.0) * rng.range(0.45, 0.75);
        let angle = angle * 0.85 + spread + rng.range(-0.15, 0.15);
        let length = length * rng.range(0.62, 0.78);
        branches(
            pen,
            rng,
            Limb {
                start: end,
                angle,
                length,
                width: width * 0.66,
            },
            depth - 1,
            color,
        );
    }
}

/// A pollard willow (knotwilg): a short, thick trunk with a knobbly head
/// and straight shoots, `s` mm per unit (about 16 units tall). Leafy in
/// summer, bare in winter, with snow on its head if `snow`.
pub(super) fn willow(
    pen: &mut Pen,
    rng: &mut Random,
    (x, y): Point,
    s: f64,
    leafy: bool,
    snow: bool,
) {
    let bark = (112, 98, 84);
    pen.fill(
        bark,
        &[
            (x - 1.9 * s, y),
            (x - 1.3 * s, y - 4.0 * s),
            (x - 1.6 * s, y - 7.2 * s),
            (x + 1.6 * s, y - 7.2 * s),
            (x + 1.3 * s, y - 4.0 * s),
            (x + 1.9 * s, y),
        ],
    );
    pen.line(
        mix(bark, BLACK, 0.3),
        0.25 * s,
        &[
            (x - 0.4 * s, y),
            (x - 0.2 * s, y - 3.5 * s),
            (x - 0.6 * s, y - 6.5 * s),
        ],
    );
    pen.fill(
        mix(bark, BLACK, 0.2),
        &ellipse((x, y - 7.4 * s), 2.3 * s, 1.4 * s),
    );
    if leafy {
        crown(pen, rng, (x, y - 11.5 * s), 4.8 * s, (170, 190, 140));
    }
    let shoot = if leafy {
        (138, 160, 104)
    } else {
        (128, 96, 78)
    };
    let mut tips = Vec::new();
    for _ in 0..14 {
        let start = (x + rng.range(-1.6, 1.6) * s, y - 7.8 * s);
        let angle = (start.0 - x) / s * 0.25 + rng.range(-0.3, 0.3);
        let length = rng.range(4.5, 8.0) * s;
        let end = (
            start.0 + length * angle.sin(),
            start.1 - length * angle.cos(),
        );
        pen.line(shoot, 0.16 * s, &[start, end]);
        tips.push(end);
    }
    if snow {
        pen.fill(
            WHITE,
            &arc((x, y - 7.6 * s), 2.2 * s, 1.0 * s, PI, 2.0 * PI, 12),
        );
    }
}

/// Reeds with a few cattails (lisdodde) growing from `(x, y)`, `size` mm tall.
pub(super) fn reeds(
    pen: &mut Pen,
    rng: &mut Random,
    (x, y): Point,
    size: f64,
    color: Rgb,
    head: Rgb,
) {
    for _ in 0..(rng.range(6.0, 10.0) as usize) {
        let length = rng.range(0.55, 1.0) * size;
        let lean = rng.range(-0.25, 0.25);
        let base = (x + rng.range(-0.08, 0.08) * size, y);
        let blade: Vec<Point> = (0..=5)
            .map(|i| {
                let t = f64::from(i) / 5.0;
                (
                    base.0 + length * (lean * t + 0.25 * lean * t * t),
                    base.1 - length * t,
                )
            })
            .collect();
        pen.line(color, 0.025 * size + 0.1, &blade);
    }
    for _ in 0..(rng.range(1.0, 3.5) as usize) {
        let length = rng.range(0.75, 1.05) * size;
        let lean = rng.range(-0.1, 0.1);
        let base = (x + rng.range(-0.06, 0.06) * size, y);
        let top = (base.0 + lean * length, base.1 - length);
        pen.line(color, 0.02 * size + 0.08, &[base, top]);
        let at = (base.0 + lean * length * 0.82, base.1 - length * 0.82);
        pen.stamps(
            head,
            Stamp::Leaf,
            &[(at, size * 0.16, size * 0.055, -PI / 2.0 + lean)],
        );
    }
}

/// A black-and-white cow grazing, `s` mm long, facing right if `facing`
/// is positive and left if negative.
pub(super) fn cow(pen: &mut Pen, rng: &mut Random, (x, y): Point, s: f64, facing: f64) {
    let dark = (52, 48, 46);
    let body = (x, y - 0.42 * s);
    pen.fill(
        mix(GRASS, BLACK, 0.25),
        &ellipse((x, y + 0.02 * s), 0.48 * s, 0.05 * s),
    );
    let legs: Vec<(Point, Point)> = [-0.3, -0.18, 0.17, 0.29]
        .iter()
        .map(|&dx| ((x + dx * s, y - 0.32 * s), (x + dx * s, y)))
        .collect();
    pen.strokes((230, 226, 218), 0.07 * s, &legs);
    let hooves: Vec<(Point, Point)> = legs
        .iter()
        .map(|&(_, b)| ((b.0, b.1 - 0.04 * s), b))
        .collect();
    pen.strokes(dark, 0.075 * s, &hooves);
    // The neck and the head, low in the grass: a long black head with a
    // white blaze, a pale muzzle, an ear and a small horn.
    let head = (x + facing * 0.5 * s, y - 0.17 * s);
    pen.fill(
        dark,
        &[
            (x + facing * 0.3 * s, body.1 - 0.14 * s),
            (head.0, head.1 - 0.08 * s),
            (head.0 + facing * 0.04 * s, head.1 + 0.04 * s),
            (x + facing * 0.3 * s, body.1 + 0.08 * s),
        ],
    );
    let angle = if facing > 0.0 { 1.15 } else { PI - 1.15 };
    let (dx, dy) = (angle.cos(), angle.sin());
    pen.stamps(dark, Stamp::Leaf, &[(head, 0.3 * s, 0.15 * s, angle)]);
    pen.stamps(
        WHITE,
        Stamp::Leaf,
        &[(
            (head.0 + dx * 0.03 * s, head.1 + dy * 0.03 * s),
            0.17 * s,
            0.045 * s,
            angle,
        )],
    );
    pen.circles(
        (204, 176, 170),
        &[((head.0 + dx * 0.13 * s, head.1 + dy * 0.13 * s), 0.065 * s)],
    );
    let base = (head.0 - dx * 0.1 * s, head.1 - dy * 0.1 * s);
    pen.stamps(
        dark,
        Stamp::Leaf,
        &[(
            (base.0 + facing * 0.04 * s, base.1 - 0.01 * s),
            0.13 * s,
            0.05 * s,
            if facing > 0.0 { -0.4 } else { PI + 0.4 },
        )],
    );
    pen.line(
        (226, 214, 190),
        0.025 * s,
        &[
            (base.0 - facing * 0.01 * s, base.1 - 0.03 * s),
            (base.0 - facing * 0.05 * s, base.1 - 0.08 * s),
        ],
    );
    pen.fill(WHITE, &ellipse(body, 0.38 * s, 0.17 * s));
    let patches: Vec<(Point, f64)> = (0..3)
        .map(|_| {
            (
                (
                    body.0 + rng.range(-0.22, 0.22) * s,
                    body.1 + rng.range(-0.06, 0.05) * s,
                ),
                rng.range(0.07, 0.11) * s,
            )
        })
        .collect();
    pen.circles(dark, &patches);
    pen.fill(
        (236, 176, 176),
        &ellipse(
            (x - facing * 0.12 * s, body.1 + 0.16 * s),
            0.06 * s,
            0.035 * s,
        ),
    );
    pen.line(
        dark,
        0.03 * s,
        &[
            (x - facing * 0.37 * s, body.1 - 0.05 * s),
            (x - facing * 0.41 * s, body.1 + 0.22 * s),
        ],
    );
}

/// A sheep grazing, `s` mm long: woolly body, dark face and legs.
pub(super) fn sheep(pen: &mut Pen, rng: &mut Random, (x, y): Point, s: f64, facing: f64) {
    let dark = (64, 58, 56);
    pen.fill(
        mix(GRASS, BLACK, 0.2),
        &ellipse((x, y + 0.02 * s), 0.45 * s, 0.05 * s),
    );
    let legs: Vec<(Point, Point)> = [-0.24, -0.12, 0.12, 0.24]
        .iter()
        .map(|&dx| ((x + dx * s, y - 0.24 * s), (x + dx * s, y)))
        .collect();
    pen.strokes(dark, 0.06 * s, &legs);
    // The wool: two rows of puffs, the lower one resting on the legs.
    let wool: Vec<(Point, f64)> = (0..10)
        .map(|i| {
            let (row, k) = (i / 5, f64::from(i % 5));
            let dx = (k - 2.0) * 0.12 + if row == 1 { 0.06 } else { 0.0 };
            (
                (
                    x + dx * s + rng.range(-0.02, 0.02) * s,
                    y - (0.3 + 0.11 * f64::from(row)) * s,
                ),
                rng.range(0.12, 0.15) * s,
            )
        })
        .collect();
    // The head against the front of the wool, bent to the grass.
    let head = (x + facing * 0.36 * s, y - 0.28 * s);
    pen.stamps(
        dark,
        Stamp::Leaf,
        &[(head, 0.24 * s, 0.14 * s, facing * 0.7)],
    );
    pen.circles((222, 218, 206), &wool);
    let light: Vec<(Point, f64)> = wool
        .iter()
        .map(|&((cx, cy), r)| ((cx - 0.02 * s, cy - 0.03 * s), r * 0.8))
        .collect();
    pen.circles((248, 246, 238), &light);
}

/// A skater, `s` mm tall, leaning forward with the hands on the back.
pub(super) fn skater(pen: &mut Pen, (x, y): Point, s: f64, facing: f64, coat: Rgb, scarf: Rgb) {
    let f = facing;
    let hip = (x, y - 0.47 * s);
    let shoulder = (x + f * 0.2 * s, y - 0.8 * s);
    let dark = (58, 54, 60);
    // Legs: one straight on the ice, one pushing off behind.
    pen.line(
        dark,
        0.075 * s,
        &[hip, (x + f * 0.04 * s, y - 0.22 * s), (x + f * 0.03 * s, y)],
    );
    pen.line(
        dark,
        0.07 * s,
        &[
            hip,
            (x - f * 0.16 * s, y - 0.22 * s),
            (x - f * 0.36 * s, y - 0.1 * s),
        ],
    );
    pen.line(
        dark,
        0.025 * s,
        &[(x - f * 0.06 * s, y), (x + f * 0.14 * s, y)],
    );
    pen.line(coat, 0.15 * s, &[hip, shoulder]);
    pen.line(
        mix(coat, BLACK, 0.2),
        0.05 * s,
        &[shoulder, (x - f * 0.02 * s, y - 0.55 * s)],
    );
    pen.line(
        scarf,
        0.05 * s,
        &[
            (shoulder.0 - f * 0.02 * s, shoulder.1 - 0.02 * s),
            (shoulder.0 - f * 0.2 * s, shoulder.1 + 0.05 * s),
        ],
    );
    let head = (x + f * 0.26 * s, y - 0.9 * s);
    pen.circles((236, 206, 184), &[(head, 0.065 * s)]);
    pen.fill(
        scarf,
        &arc(
            (head.0, head.1 - 0.01 * s),
            0.07 * s,
            0.065 * s,
            PI,
            2.0 * PI,
            10,
        ),
    );
}
