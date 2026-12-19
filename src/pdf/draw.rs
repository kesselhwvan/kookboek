//! Tools for the illustrations on the front page and the chapter pages.
//!
//! genpdf cannot draw curves or transparency, so the illustrations are
//! written as vector paths into the finished PDF, underneath the text of
//! their page. Coordinates are in mm from the top left of the page.

use super::{PAGE_HEIGHT, PAGE_WIDTH};
use anyhow::Result;
use std::f64::consts::PI;
use std::fmt::Write;

pub(super) type Rgb = (u8, u8, u8);
pub(super) type Point = (f64, f64);

/// Mixes two colours: `t` = 0 gives `a`, 1 gives `b`.
pub(super) fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |x: u8, y: u8| {
        (f64::from(x) + (f64::from(y) - f64::from(x)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// A small deterministic random generator, so a drawing is the same in
/// every build.
pub(super) struct Random(pub(super) u64);

impl Random {
    /// A number from `lo` to `hi`.
    pub(super) fn range(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        lo + (hi - lo) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }

    /// True with probability `p`.
    pub(super) fn chance(&mut self, p: f64) -> bool {
        self.range(0.0, 1.0) < p
    }

    /// One of `items`.
    pub(super) fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[(self.range(0.0, items.len() as f64) as usize).min(items.len() - 1)]
    }
}

/// Points along an elliptical arc from angle `a0` to `a1` (radians, 0 is
/// right, increasing clockwise on the page).
pub(super) fn arc((cx, cy): Point, rx: f64, ry: f64, a0: f64, a1: f64, n: usize) -> Vec<Point> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// A full ellipse.
pub(super) fn ellipse(centre: Point, rx: f64, ry: f64) -> Vec<Point> {
    let n = ((rx.max(ry) * 4.0) as usize).clamp(12, 64);
    arc(centre, rx, ry, 0.0, 2.0 * PI, n)
}

/// The curve `y = f(x)` across the width of the page, from left to right.
pub(super) fn curve(f: impl Fn(f64) -> f64) -> Vec<Point> {
    (0..=105)
        .map(|i| f64::from(i) * 2.0)
        .map(|x| (x, f(x)))
        .collect()
}

/// A band from the curve `top`, sampled every `step` mm, down to the
/// bottom of the page.
pub(super) fn below_fine(top: impl Fn(f64) -> f64, step: f64) -> Vec<Point> {
    let n = (PAGE_WIDTH / step).ceil() as usize;
    let mut points: Vec<Point> = (0..=n)
        .map(|i| (i as f64 * step).min(PAGE_WIDTH))
        .map(|x| (x, top(x)))
        .collect();
    points.push((PAGE_WIDTH, PAGE_HEIGHT));
    points.push((0.0, PAGE_HEIGHT));
    points
}

/// The top edge of a row of overlapping circles `(x, y, r)`: where circles
/// are, the highest point of them at `x`; elsewhere `base`.
pub(super) fn scallop(circles: &[(f64, f64, f64)], base: f64) -> impl Fn(f64) -> f64 + '_ {
    move |x| {
        circles
            .iter()
            .filter_map(|&(cx, cy, r)| {
                let d = x - cx;
                (d.abs() < r).then(|| cy - (r * r - d * d).sqrt())
            })
            .fold(base, f64::min)
    }
}

/// A band from the curve `top` down to the bottom of the page.
pub(super) fn below(top: impl Fn(f64) -> f64) -> Vec<Point> {
    let mut points = curve(top);
    points.push((PAGE_WIDTH, PAGE_HEIGHT));
    points.push((0.0, PAGE_HEIGHT));
    points
}

/// `points` turned by `angle` (radians, clockwise) around `centre`.
pub(super) fn rotate(points: &[Point], (cx, cy): Point, angle: f64) -> Vec<Point> {
    let (s, c) = angle.sin_cos();
    points
        .iter()
        .map(|&(x, y)| {
            (
                cx + (x - cx) * c - (y - cy) * s,
                cy + (x - cx) * s + (y - cy) * c,
            )
        })
        .collect()
}

/// A leaf or petal: a pointed oval of `length` by `width`, centred on
/// `centre` and turned by `angle`.
pub(super) fn leaf(centre: Point, length: f64, width: f64, angle: f64) -> Vec<Point> {
    let points: Vec<Point> = (0..=24)
        .map(|i| {
            let a = 2.0 * PI * f64::from(i) / 24.0;
            // Sharper at both tips than an ellipse.
            let w = a.sin() * a.sin().abs().sqrt();
            (
                centre.0 + length / 2.0 * a.cos(),
                centre.1 + width / 2.0 * w,
            )
        })
        .collect();
    rotate(&points, centre, angle)
}

/// A shape stored once in the PDF and repeated by reference: much smaller
/// than writing out the same path many times. It is filled with the current
/// colour, so one stamp serves every colour.
#[derive(Clone, Copy)]
pub(super) enum Stamp {
    /// A circle of radius 1.
    Circle,
    /// A leaf of length 1 and width 1, pointing right.
    Leaf,
    /// A tulip flower 1 wide, standing on the origin.
    Cup,
}

impl Stamp {
    pub(super) const ALL: [Stamp; 3] = [Stamp::Circle, Stamp::Leaf, Stamp::Cup];

    pub(super) fn name(self) -> &'static str {
        match self {
            Stamp::Circle => "C",
            Stamp::Leaf => "L",
            Stamp::Cup => "U",
        }
    }

    /// The outline, in the stamp's own units, with y pointing down.
    fn outline(self) -> Vec<Point> {
        match self {
            Stamp::Circle => arc((0.0, 0.0), 1.0, 1.0, 0.0, 2.0 * PI, 40),
            Stamp::Leaf => leaf((0.0, 0.0), 1.0, 1.0, 0.0),
            Stamp::Cup => {
                let mut cup = arc((0.0, -0.55), 0.5, 0.58, 0.0, PI, 14);
                cup.extend([
                    (-0.53, -1.15),
                    (-0.2, -0.9),
                    (0.0, -1.25),
                    (0.2, -0.9),
                    (0.53, -1.15),
                ]);
                cup
            }
        }
    }

    /// The stamp as a PDF form: its outline, filled. Units are flipped so
    /// that y points up, as everywhere in PDF.
    pub(super) fn form(self) -> String {
        let mut ops = String::new();
        for (i, (x, y)) in self.outline().into_iter().enumerate() {
            let _ = writeln!(ops, "{x:.3} {:.3} {}", -y, if i == 0 { "m" } else { "l" });
        }
        ops.push_str("h f\n");
        ops
    }
}

/// A number for the PDF in as few characters as possible: at most
/// `decimals` decimals, no trailing zeros and no leading zero (`.5`).
fn num(value: f64, decimals: usize) -> String {
    let mut s = format!("{value:.decimals$}");
    if s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if s == "-0" || s.is_empty() {
        return "0".to_string();
    }
    if let Some(rest) = s.strip_prefix("0.") {
        s = format!(".{rest}");
    } else if let Some(rest) = s.strip_prefix("-0.") {
        s = format!("-.{rest}");
    }
    s
}

/// Collects PDF drawing operators. To keep the file small it works in
/// millimetres, writes them to a tenth of a mm (finer than a printer's
/// dot), and leaves out colours
/// and line widths that are already set.
pub(super) struct Pen {
    pub(super) ops: String,
    /// Mixes every colour with the white page by this share (0 to 1), as if
    /// drawn partly transparent. Real transparency would let overlapping
    /// shapes show through each other.
    pub(super) strength: Option<f64>,
    fill: String,
    stroke: String,
    width: String,
}

impl Pen {
    pub(super) fn new(strength: Option<f64>) -> Pen {
        // Work in millimetres from the top left, like the rest of the code:
        // scale points to mm and turn the y axis downwards.
        let start = format!(
            "q {} 0 0 {} 0 {} cm 1 J 1 j\n",
            num(72.0 / 25.4, 5),
            num(-72.0 / 25.4, 5),
            num(PAGE_HEIGHT * 72.0 / 25.4, 3)
        );
        Pen {
            ops: start,
            strength,
            fill: String::new(),
            stroke: String::new(),
            width: String::new(),
        }
    }

    /// The finished operators.
    pub(super) fn finish(mut self) -> String {
        self.ops.push_str("Q\n");
        self.ops
    }

    pub(super) fn path(&mut self, points: &[Point]) {
        for (i, &(x, y)) in points.iter().enumerate() {
            let op = if i == 0 { "m" } else { "l" };
            let _ = writeln!(self.ops, "{} {} {op}", num(x, 1), num(y, 1));
        }
    }

    pub(super) fn color(&mut self, (r, g, b): Rgb, op: &str) {
        let c = |v: u8| match self.strength {
            Some(s) => 1.0 - s * (1.0 - f64::from(v) / 255.0),
            None => f64::from(v) / 255.0,
        };
        let set = format!("{} {} {} {op}\n", num(c(r), 3), num(c(g), 3), num(c(b), 3));
        let last = if op == "rg" {
            &mut self.fill
        } else {
            &mut self.stroke
        };
        if *last != set {
            self.ops.push_str(&set);
            *last = set;
        }
    }

    fn line_width(&mut self, width: f64) {
        let set = format!("{} w\n", num(width, 3));
        if self.width != set {
            self.ops.push_str(&set);
            self.width = set;
        }
    }

    pub(super) fn fill(&mut self, rgb: Rgb, points: &[Point]) {
        self.color(rgb, "rg");
        self.path(points);
        self.ops.push_str("h f\n");
    }

    /// Fills several shapes in one colour at once.
    pub(super) fn fill_all(&mut self, rgb: Rgb, shapes: &[Vec<Point>]) {
        if shapes.is_empty() {
            return;
        }
        self.color(rgb, "rg");
        for shape in shapes {
            self.path(shape);
            self.ops.push_str("h\n");
        }
        self.ops.push_str("f\n");
    }

    /// Draws several straight strokes of one colour and width at once.
    pub(super) fn strokes(&mut self, rgb: Rgb, width: f64, segments: &[(Point, Point)]) {
        if segments.is_empty() {
            return;
        }
        self.color(rgb, "RG");
        self.line_width(width);
        for &(a, b) in segments {
            self.path(&[a, b]);
        }
        self.ops.push_str("S\n");
    }

    /// Places stamps in one colour: each at a centre, scaled by `(sx, sy)` mm
    /// and turned by an angle (radians, clockwise).
    pub(super) fn stamps(&mut self, rgb: Rgb, stamp: Stamp, places: &[(Point, f64, f64, f64)]) {
        if places.is_empty() {
            return;
        }
        self.color(rgb, "rg");
        for &((x, y), sx, sy, angle) in places {
            let (s, c) = angle.sin_cos();
            // Stamp units (y up) to page millimetres (y down): scale, turn,
            // move.
            let _ = writeln!(
                self.ops,
                "q {} {} {} {} {} {} cm /{} Do Q",
                num(sx * c, 2),
                num(sx * s, 2),
                num(sy * s, 2),
                num(-sy * c, 2),
                num(x, 1),
                num(y, 1),
                stamp.name()
            );
        }
    }

    /// Circles of one colour, as stamps: `(centre, radius)`.
    pub(super) fn circles(&mut self, rgb: Rgb, circles: &[(Point, f64)]) {
        let places: Vec<_> = circles.iter().map(|&(c, r)| (c, r, r, 0.0)).collect();
        self.stamps(rgb, Stamp::Circle, &places);
    }

    pub(super) fn line(&mut self, rgb: Rgb, width: f64, points: &[Point]) {
        self.color(rgb, "RG");
        self.line_width(width);
        self.path(points);
        self.ops.push_str("S\n");
    }
}

/// Adds the stamps to the PDF once, for `underlay`.
pub(super) fn add_stamps(doc: &mut lopdf::Document) -> Vec<(Stamp, lopdf::ObjectId)> {
    use lopdf::{Object, Stream, dictionary};
    Stamp::ALL
        .iter()
        .map(|&stamp| {
            let bbox: Vec<Object> = [-1.5, -1.5, 1.5, 1.5]
                .into_iter()
                .map(Object::Real)
                .collect();
            let form = dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => bbox };
            (
                stamp,
                doc.add_object(Stream::new(form, stamp.form().into_bytes())),
            )
        })
        .collect()
}

/// Paints `content` on page `number` (from 1) underneath its text. `fades`
/// names graphics states with a given opacity, for content that uses
/// `/Name gs`; `stamps` are the stamps the content places.
pub(super) fn underlay(
    doc: &mut lopdf::Document,
    number: u32,
    content: String,
    fades: &[(&str, f64)],
    stamps: &[(Stamp, lopdf::ObjectId)],
) -> Result<()> {
    use lopdf::{Dictionary, Object, Stream, dictionary};
    let Some(&page) = doc.get_pages().get(&number) else {
        return Ok(());
    };
    let draw = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));

    // The page's resources may be inline or a reference; work on a copy and
    // store it inline.
    let mut resources = match doc.get_object(page)?.as_dict()?.get(b"Resources") {
        Ok(Object::Reference(id)) => doc.get_object(*id)?.as_dict()?.clone(),
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => Dictionary::new(),
    };
    if !fades.is_empty() {
        let mut states = match resources.get(b"ExtGState") {
            Ok(Object::Reference(r)) => doc.get_object(*r)?.as_dict()?.clone(),
            Ok(Object::Dictionary(d)) => d.clone(),
            _ => Dictionary::new(),
        };
        for &(name, opacity) in fades {
            let state = doc.add_object(
                dictionary! { "Type" => "ExtGState", "ca" => opacity, "CA" => opacity },
            );
            states.set(name, state);
        }
        resources.set("ExtGState", states);
    }
    if !stamps.is_empty() {
        let mut forms = match resources.get(b"XObject") {
            Ok(Object::Reference(r)) => doc.get_object(*r)?.as_dict()?.clone(),
            Ok(Object::Dictionary(d)) => d.clone(),
            _ => Dictionary::new(),
        };
        for &(stamp, id) in stamps {
            forms.set(stamp.name(), id);
        }
        resources.set("XObject", forms);
    }

    let page = doc.get_object_mut(page)?.as_dict_mut()?;
    page.set("Resources", resources);
    // Painted first, so the text lies on top.
    let contents = match page.get(b"Contents")? {
        Object::Array(a) => std::iter::once(Object::from(draw))
            .chain(a.iter().cloned())
            .collect(),
        other => vec![Object::from(draw), other.clone()],
    };
    page.set("Contents", contents);
    Ok(())
}
