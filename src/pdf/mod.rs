//! Output layer: lays out the book as a PDF.
//!
//! Page order: front page, contents, then per chapter an opening page with a
//! coloured bar, a contents page listing the chapter's recipes, and the
//! recipes, one recipe per page. genpdf handles line wrapping and page breaks;
//! a custom page decorator draws everything that is not flowing text (front
//! page, bars, running headers, page numbers).
//! Coloured areas are a one-pixel image stretched to size: genpdf cannot fill
//! shapes, and an image gives one solid colour without stripes.
//!
//! Marker elements tell the decorator what kind the next page is. The PDF is
//! rendered twice: the first pass records on which page each chapter and
//! recipe starts, the second writes those page numbers into the contents.
//!
//! Submodules: `pages` (page kinds and the decorator that draws headers, bars
//! and page numbers), `contents` (main and chapter contents pages),
//! `links` (clickable links added to the finished PDF), `sky` (the front
//! page illustration, also added to the finished PDF) and `shrink` (smaller
//! fonts and compressed streams in the finished PDF).

mod contents;
mod draw;
mod links;
mod pages;
mod scenes;
mod shrink;
mod sky;

use crate::book::Book;
use crate::format::Doc;
use crate::source::Block;
use anyhow::{Result, anyhow};
use genpdf::{Element, elements, fonts, style};
use indicatif::{ProgressBar, ProgressStyle};
use pages::{Chrome, MarkRecipe, NextPage, PageKind, Shared, State};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

const PAGE_WIDTH: f64 = 210.0;
const PAGE_HEIGHT: f64 = 297.0;
const MARGIN: f64 = 20.0;
/// Top and bottom margin of pages with a running header.
const HEADER_MARGIN: f64 = 14.0;
const GREY: style::Color = style::Color::Rgb(110, 110, 110);

// Fonts are compiled into the binary, so it runs from any folder.
fn font_family() -> Result<fonts::FontFamily<fonts::FontData>> {
    let load =
        |bytes: &[u8]| fonts::FontData::new(bytes.to_vec(), None).map_err(|e| anyhow!("{e}"));
    Ok(fonts::FontFamily {
        regular: load(include_bytes!("../../fonts/Inter-Regular.ttf"))?,
        bold: load(include_bytes!("../../fonts/Inter-Bold.ttf"))?,
        italic: load(include_bytes!("../../fonts/Inter-Italic.ttf"))?,
        bold_italic: load(include_bytes!("../../fonts/Inter-BoldItalic.ttf"))?,
    })
}

/// Printed page numbers found in the first pass, for the contents pages.
struct Pages {
    chapters: Vec<Option<usize>>,
    recipes: Vec<Vec<Option<usize>>>,
}

/// Builds the document. `pages` holds the printed page numbers of chapters
/// and recipes, known only after the first pass.
fn document(b: &Book, pages: &Pages, bar: &ProgressBar) -> Result<(genpdf::Document, Shared)> {
    let state = Rc::new(RefCell::new(State {
        kind: PageKind::Front,
        page: 0,
        chapter_pages: vec![None; b.chapters.len()],
        recipe_pages: b
            .chapters
            .iter()
            .map(|c| vec![None; c.docs.len()])
            .collect(),
        group_marks: b
            .chapters
            .iter()
            .map(|c| vec![None; c.groups.len()])
            .collect(),
        contents_page: None,
        bottom: PAGE_HEIGHT - MARGIN,
        links: Vec::new(),
    }));

    let mut pdf = genpdf::Document::new(font_family()?);
    pdf.set_title(b.lang.title);
    pdf.set_paper_size(genpdf::PaperSize::A4);
    pdf.set_font_size(11);
    pdf.set_line_spacing(1.1);
    pdf.set_page_decorator(Chrome {
        state: state.clone(),
        chapters: b
            .chapters
            .iter()
            .map(|c| (c.number, c.title.clone(), c.color))
            .collect(),
        groups: b
            .chapters
            .iter()
            .map(|c| c.groups.iter().map(|g| g.heading.clone()).collect())
            .collect(),
        edition: b.edition.clone(),
        lang: b.lang,
    });

    // Front page is drawn by the decorator; move on to the contents.
    pdf.push(NextPage(state.clone(), PageKind::Contents));
    pdf.push(elements::PageBreak::new());
    contents::main(&mut pdf, b, &pages.chapters, &state)?;

    for (i, chapter) in b.chapters.iter().enumerate() {
        pdf.push(NextPage(state.clone(), PageKind::Opening(i)));
        pdf.push(elements::PageBreak::new());
        pdf.push(NextPage(state.clone(), PageKind::Recipe(i, None)));
        pdf.push(elements::PageBreak::new());
        contents::chapter(&mut pdf, i, chapter, &pages.recipes[i], &state, b.lang)?;
        for (j, doc) in chapter.docs.iter().enumerate() {
            // The group with a heading this recipe belongs to, for the header.
            let group = chapter
                .groups
                .iter()
                .position(|g| g.heading.is_some() && g.docs.contains(&j));
            pdf.push(NextPage(state.clone(), PageKind::Recipe(i, group)));
            pdf.push(elements::PageBreak::new());
            pdf.push(MarkRecipe(state.clone(), i, j, bar.clone()));
            recipe(&mut pdf, doc);
        }
    }
    Ok((pdf, state))
}

fn recipe(pdf: &mut genpdf::Document, doc: &Doc) {
    pdf.push(
        elements::Paragraph::new(&doc.title).styled(style::Style::new().bold().with_font_size(24)),
    );
    for line in &doc.meta {
        pdf.push(elements::Paragraph::new(line).styled(style::Style::new().with_color(GREY)));
    }

    for section in &doc.sections {
        pdf.push(elements::Break::new(0.8));
        if !section.heading.is_empty() {
            pdf.push(
                elements::Paragraph::new(&section.heading)
                    .styled(style::Style::new().bold().with_font_size(14))
                    .padded(genpdf::Margins::trbl(0, 0, 1, 0)),
            );
        }
        for block in &section.blocks {
            match block {
                Block::Paragraph(text) => pdf.push(elements::Paragraph::new(text)),
                Block::Numbered(items) => {
                    let mut list = elements::OrderedList::new();
                    for item in items {
                        list.push(elements::Paragraph::new(item));
                    }
                    pdf.push(list);
                }
                Block::Bullets(items) => {
                    let mut list = elements::UnorderedList::new();
                    for item in items {
                        list.push(elements::Paragraph::new(item));
                    }
                    pdf.push(list);
                }
            }
        }
    }
}

/// Steps shown on stderr while rendering; hidden when stderr is not a terminal.
const STEPS: usize = 6;
const WIDTH: usize = 28;

/// A bar for one layout pass that counts recipes. After the last recipe,
/// genpdf still writes the pages, which the message shows.
fn progress(b: &Book, step: usize, name: &str) -> ProgressBar {
    let total = b.chapters.iter().map(|c| c.docs.len()).sum::<usize>();
    let template = format!("{{prefix:<{WIDTH}}} [{{bar:30}}] {{pos}}/{{len}} recipes {{msg}}");
    let style = ProgressStyle::with_template(&template)
        .expect("valid template")
        .progress_chars("=> ");
    let bar = ProgressBar::new(total as u64)
        .with_style(style)
        .with_prefix(format!("{step}/{STEPS} {name}"));
    bar.enable_steady_tick(Duration::from_millis(100));
    bar
}

/// Runs one finishing step behind a spinner, and leaves its line with a tick.
fn step<T>(step: usize, name: &str, f: impl FnOnce() -> Result<T>) -> Result<T> {
    let template = format!("{{prefix:<{WIDTH}}} {{spinner}}");
    let spinner = ProgressBar::new_spinner()
        .with_style(ProgressStyle::with_template(&template).expect("valid template"))
        .with_prefix(format!("{step}/{STEPS} {name}"));
    spinner.enable_steady_tick(Duration::from_millis(100));
    let result = f()?;
    let done = format!("{{prefix:<{WIDTH}}} \u{2713}");
    spinner.set_style(ProgressStyle::with_template(&done).expect("valid template"));
    spinner.finish();
    Ok(result)
}

pub fn render(b: &Book, output: &Path) -> Result<()> {
    // Pass 1: find the page on which each chapter and recipe starts.
    let empty = Pages {
        chapters: vec![None; b.chapters.len()],
        recipes: b
            .chapters
            .iter()
            .map(|c| vec![None; c.docs.len()])
            .collect(),
    };
    let bar = progress(b, 1, "Laying out pages");
    let (pdf, state) = document(b, &empty, &bar)?;
    pdf.render(std::io::sink())
        .map_err(|e| anyhow!("rendering PDF: {e}"))?;
    bar.finish_with_message("");
    let pages = {
        let s = state.borrow();
        let number = |p: &Option<usize>| p.and_then(|p| s.number(p));
        Pages {
            chapters: s.chapter_pages.iter().map(number).collect(),
            recipes: s
                .recipe_pages
                .iter()
                .map(|c| c.iter().map(number).collect())
                .collect(),
        }
    };

    // Pass 2: the same layout, with page numbers in the contents pages.
    let bar = progress(b, 2, "Writing recipes");
    let (pdf, state) = document(b, &pages, &bar)?;
    let mut bytes = Vec::new();
    pdf.render(&mut bytes)
        .map_err(|e| anyhow!("rendering PDF: {e}"))?;
    bar.finish_with_message("");

    // genpdf cannot draw curves or links: add both to the finished PDF.
    let mut doc = step(3, "Drawing the landscapes", || {
        let mut doc = lopdf::Document::load_mem(&bytes)?;
        sky::add(&mut doc)?;
        let s = state.borrow();
        let chapters: Vec<_> = (b.chapters.iter().zip(&s.chapter_pages))
            .filter_map(|(c, page)| Some(((*page)?, c.slug.clone(), c.color)))
            .collect();
        scenes::add(&mut doc, &chapters)?;
        Ok(doc)
    })?;
    step(4, "Adding links", || links::add(&mut doc, &state.borrow()))?;
    step(5, "Shrinking the file", || shrink::run(&mut doc))?;
    step(6, "Saving", || {
        doc.version = "1.4".into();
        doc.save(output)?;
        Ok(())
    })?;
    Ok(())
}
