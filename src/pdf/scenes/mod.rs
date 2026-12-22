//! The landscapes in the lower half of the chapter opening pages, in the
//! same soft style as the dunes on the front page. Each chapter has its own
//! scene, in the tone of its chapter colour; a chapter without one gets
//! rolling hills.
//!
//! Nothing is drawn above `TOP`, so the chapter number and title above the
//! landscape stay on plain white.

mod forest;
mod garden;
mod hills;
mod lake;
mod olives;
mod orchard;
mod parts;
mod polder;
mod tulips;
mod waterfall;
mod wheat;
mod winter;

use super::draw::{Pen, Rgb, add_stamps, underlay};
use anyhow::Result;

/// What every scene uses.
mod prelude {
    pub(super) use super::super::draw::{
        Pen, Point, Random, Rgb, Stamp, arc, below, below_fine, curve, ellipse, mix, scallop,
    };
    pub(super) use super::super::{PAGE_HEIGHT, PAGE_WIDTH};
    pub(super) use super::parts::*;
    pub(super) use super::{BARK, BLACK, GRASS, GRASS_DARK, TOP, WHITE};
    pub(super) use std::f64::consts::PI;
}

/// Strength of the colours, as on the front page: 0 is white, 1 full colour.
const STRENGTH: f64 = 0.75;
/// The highest point any scene reaches, in mm from the top of the page.
pub(super) const TOP: f64 = 125.0;

pub(super) const WHITE: Rgb = (255, 255, 255);
pub(super) const BLACK: Rgb = (30, 25, 20);
pub(super) const GRASS: Rgb = (112, 150, 84);
pub(super) const GRASS_DARK: Rgb = (84, 122, 70);
pub(super) const BARK: Rgb = (96, 72, 56);

/// Draws the scene of each chapter on its opening page: `(page, folder
/// name, chapter colour)`, pages counted from 1.
pub(super) fn add(doc: &mut lopdf::Document, chapters: &[(usize, String, Rgb)]) -> Result<()> {
    let stamps = add_stamps(doc);
    for (page, slug, tint) in chapters {
        let mut pen = Pen::new(Some(STRENGTH));
        match slug.as_str() {
            "ontbijt" => polder::polder(&mut pen, *tint),
            "lunch" => tulips::tulips(&mut pen, *tint),
            "diner" => lake::lake(&mut pen, *tint),
            "desserts" => winter::winter(&mut pen, *tint),
            "salades" => garden::garden(&mut pen, *tint),
            "soepen" => forest::forest(&mut pen, *tint),
            "dranken" => waterfall::waterfall(&mut pen, *tint),
            "bakken" => wheat::wheat(&mut pen, *tint),
            "dressings-dips" => olives::olives(&mut pen, *tint),
            "basisrecepten" => orchard::orchard(&mut pen, *tint),
            _ => hills::hills(&mut pen, *tint),
        }
        underlay(doc, *page as u32, pen.finish(), &[], &stamps)?;
    }
    Ok(())
}
