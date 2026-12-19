//! The front page illustration: a sky-blue upper half with the sun at the
//! top right and a flock of white birds at the top left, and below the
//! middle of the page a view from the Dutch dunes over the beach and the
//! North Sea.

use super::draw::{Pen, Point, Random, Rgb, arc, below, underlay};
use super::{PAGE_HEIGHT, PAGE_WIDTH};
use anyhow::Result;
use std::f64::consts::PI;

/// Strength of the landscape colours, 0 (white) to 1 (full colour).
const LANDSCAPE: f64 = 0.75;

const ORANGE: Rgb = (255, 124, 0);
const WHITE: Rgb = (255, 255, 255);
const SKY_TOP: Rgb = (132, 188, 230);
const SKY_LOW: Rgb = (196, 224, 244);
const SEA_FAR: Rgb = (30, 70, 108);
const SEA_NEAR: Rgb = (48, 96, 130);
const FOAM: Rgb = (236, 244, 248);
const WET_SAND: Rgb = (205, 190, 150);
const SAND: Rgb = (236, 214, 166);
const DUNE_BACK: Rgb = (222, 196, 140);
const DUNE_FRONT: Rgb = (208, 178, 118);
const MARRAM: Rgb = (118, 136, 84);
const MARRAM_DRY: Rgb = (170, 160, 104);

/// The horizon, in mm from the top: just below the middle of the page.
const HORIZON: f64 = 160.0;

/// Sun centre and radius, in mm from the top left of the page.
const SUN: (f64, f64) = (178.0, 42.0);
const SUN_RADIUS: f64 = 14.0;

/// Birds: centre and wingspan in mm, a loose flock at the top left.
const BIRDS: [(f64, f64, f64); 10] = [
    (24.0, 30.0, 7.0),
    (38.0, 24.0, 6.0),
    (33.0, 41.0, 5.5),
    (52.0, 33.0, 5.0),
    (46.0, 48.0, 4.5),
    (64.0, 26.0, 4.5),
    (18.0, 52.0, 4.0),
    (62.0, 44.0, 3.5),
    (76.0, 36.0, 3.0),
    (30.0, 60.0, 3.0),
];

/// The height of the front dunes at `x`: high on both sides, with a dip in
/// the middle that opens the view to the beach.
fn front_dune(x: f64) -> f64 {
    let t = x / PAGE_WIDTH;
    let dip = (-((t - 0.55) / 0.2).powi(2)).exp();
    236.0 + 34.0 * dip - 6.0 * (x / 23.0).sin() - 3.0 * (x / 9.0).cos()
}

/// The sea, beach, dunes and marram grass.
fn dunes(pen: &mut Pen) {
    let mut rng = Random(7);

    // The North Sea, darker towards the horizon.
    pen.fill(SEA_FAR, &below(|_| HORIZON));
    pen.fill(
        SEA_NEAR,
        &below(|x| HORIZON + 14.0 + 1.5 * (x / 17.0).sin()),
    );
    // Waves: short crests on the open sea, longer ones closer to the beach.
    for row in 0..7 {
        let y = HORIZON + 4.0 + f64::from(row) * 6.0;
        let length = 4.0 + f64::from(row) * 2.0;
        let mut x = rng.range(-10.0, 10.0);
        while x < PAGE_WIDTH {
            let (cx, cy) = (x + rng.range(0.0, 6.0), y + rng.range(-1.5, 1.5));
            pen.line(
                FOAM,
                0.3 + f64::from(row) * 0.08,
                &arc(
                    (cx, cy + length * 0.6),
                    length / 2.0,
                    length * 0.35,
                    PI * 1.25,
                    PI * 1.75,
                    8,
                ),
            );
            x += length * 2.5 + rng.range(4.0, 16.0);
        }
    }

    // The beach: breaking waves on wet sand, then dry sand.
    let shore = |x: f64| 206.0 + 2.0 * (x / 13.0).sin() + 1.2 * (x / 5.0).cos();
    pen.fill(WET_SAND, &below(shore));
    pen.fill(
        FOAM,
        &below(|x| shore(x) - 0.6 - 0.6 * (x / 3.0).sin().abs()),
    );
    pen.fill(WET_SAND, &below(|x| shore(x) + 1.0));
    pen.line(
        FOAM,
        0.4,
        &(0..=105)
            .map(|i| f64::from(i) * 2.0)
            .map(|x| (x, shore(x) - 5.0 + 0.8 * (x / 4.0).sin()))
            .collect::<Vec<_>>(),
    );
    pen.fill(SAND, &below(|x| shore(x) + 6.0 + 1.5 * (x / 21.0).sin()));

    // Two rows of dunes, the front one with a dip in the middle.
    let back = |x: f64| 226.0 - 7.0 * (x / 31.0 + 1.0).sin().max(-0.2) - 3.0 * (x / 11.0).sin();
    pen.fill(DUNE_BACK, &below(back));
    pen.fill(DUNE_FRONT, &below(front_dune));

    // Marram grass (helmgras): tufts of thin, curved blades on the dunes.
    for (top, count, scale) in [
        (&back as &dyn Fn(f64) -> f64, 16, 0.6),
        (&front_dune, 26, 1.0),
    ] {
        for _ in 0..count {
            let x = rng.range(2.0, PAGE_WIDTH - 2.0);
            let y = top(x) + rng.range(0.5, 10.0) * scale;
            if y > PAGE_HEIGHT - 3.0 {
                continue;
            }
            let wind = rng.range(0.1, 0.5);
            for _ in 0..(rng.range(7.0, 14.0) as usize) {
                let length = rng.range(6.0, 16.0) * scale;
                let lean = rng.range(-0.6, 0.6) + wind;
                let color = if rng.range(0.0, 1.0) < 0.3 {
                    MARRAM_DRY
                } else {
                    MARRAM
                };
                let base = (x + rng.range(-1.5, 1.5) * scale, y);
                // A blade bends more towards its tip.
                let blade: Vec<Point> = (0..=6)
                    .map(|i| {
                        let t = f64::from(i) / 6.0;
                        (
                            base.0 + length * (lean * t + 0.35 * wind * t * t),
                            base.1 - length * t * (1.0 - 0.15 * t),
                        )
                    })
                    .collect();
                pen.line(color, 0.25 * scale + 0.05, &blade);
            }
        }
    }
}

/// PDF drawing operators for the whole illustration.
fn content() -> String {
    let mut pen = Pen::new(Some(LANDSCAPE));
    // The sky, lighter towards the horizon.
    let steps = 30;
    for i in 0..steps {
        let t = f64::from(i) / f64::from(steps - 1);
        let y = HORIZON * f64::from(i) / f64::from(steps);
        pen.fill(
            super::draw::mix(SKY_TOP, SKY_LOW, t),
            &[
                (0.0, y),
                (PAGE_WIDTH, y),
                (PAGE_WIDTH, HORIZON),
                (0.0, HORIZON),
            ],
        );
    }
    dunes(&mut pen);
    pen.fill(ORANGE, &arc(SUN, SUN_RADIUS, SUN_RADIUS, 0.0, 2.0 * PI, 48));
    for k in 0..12 {
        let a = PI / 6.0 * f64::from(k);
        let (c, s) = (a.cos(), a.sin());
        let ray = |r: f64| (SUN.0 + r * c, SUN.1 + r * s);
        pen.line(ORANGE, 0.8, &[ray(SUN_RADIUS + 3.0), ray(SUN_RADIUS + 7.0)]);
    }
    // Each bird is two shallow arcs meeting in the middle.
    for (x, y, span) in BIRDS {
        let span = span * 1.4;
        let (w, h) = (span / 4.0, span / 5.0);
        let width = 0.35 + span * 0.06;
        pen.line(WHITE, width, &arc((x - w, y), w, h, PI * 1.1, PI * 1.9, 10));
        pen.line(WHITE, width, &arc((x + w, y), w, h, PI * 1.1, PI * 1.9, 10));
    }
    pen.finish()
}

/// Draws the illustration on the first page, underneath its text.
pub(super) fn add(doc: &mut lopdf::Document) -> Result<()> {
    underlay(doc, 1, content(), &[], &[])
}
