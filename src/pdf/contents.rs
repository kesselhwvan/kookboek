//! Contents pages: the main contents (one line per chapter) and each
//! chapter's two-column recipe list, with links to its group headings at
//! the top. Every line is a link.

use super::pages::{Link, Shared, Target};
use super::{GREY, MARGIN};
use crate::book::{Book, Chapter};
use anyhow::Result;
use genpdf::{Element, Mm, Position, RenderResult, Size, elements, fonts, render, style};

pub(super) fn main(
    pdf: &mut genpdf::Document,
    b: &Book,
    pages: &[Option<usize>],
    state: &Shared,
) -> Result<()> {
    pdf.push(
        elements::Paragraph::new(b.lang.contents)
            .styled(style::Style::new().bold().with_font_size(24)),
    );
    pdf.push(elements::Break::new(1.5));
    for (i, (chapter, page)) in b.chapters.iter().zip(pages).enumerate() {
        pdf.push(ContentsLine {
            label: format!("{} {}:", b.lang.chapter, chapter.number),
            title: chapter.title.clone(),
            page: page.map(|p| p.to_string()).unwrap_or_default(),
            font_size: 14,
            spacing: 1.8,
            // Straight to the chapter's recipe list, past the opening page.
            link: (state.clone(), Target::ChapterContents(i)),
        });
    }
    Ok(())
}

/// Contents of one chapter: its recipes in two columns, ungrouped recipes
/// first, then a bold heading per category. The left column fills to the
/// bottom of the page first, then the right; a long list continues on the
/// next page.
pub(super) fn chapter(
    pdf: &mut genpdf::Document,
    i: usize,
    chapter: &Chapter,
    pages: &[Option<usize>],
    state: &Shared,
    lang: &crate::lang::Lang,
) -> Result<()> {
    pdf.push(
        elements::Paragraph::new(lang.recipes)
            .styled(style::Style::new().bold().with_font_size(18)),
    );
    pdf.push(elements::Break::new(0.5));
    // Links to the group headings, e.g. "Cocktails · Smoothies · Soft drinks".
    let headings: Vec<(usize, String)> = (chapter.groups.iter().enumerate())
        .filter_map(|(g, group)| Some((g, group.heading.clone()?)))
        .collect();
    if !headings.is_empty() {
        pdf.push(GroupIndex {
            chapter: i,
            headings,
            state: state.clone(),
        });
    }
    pdf.push(elements::Break::new(1.0));
    let mut entries = Vec::new();
    for (g, group) in chapter.groups.iter().enumerate() {
        if let Some(heading) = &group.heading {
            entries.push(Entry::Heading(heading.clone(), g));
        }
        for j in group.docs.clone() {
            entries.push(Entry::Line(ContentsLine {
                label: String::new(),
                title: chapter.docs[j].title.clone(),
                page: pages[j].map(|p| p.to_string()).unwrap_or_default(),
                font_size: COLUMN_FONT_SIZE,
                spacing: 1.35,
                link: (state.clone(), Target::Recipe(i, j)),
            }));
        }
    }
    pdf.push(Columns {
        entries,
        next: 0,
        chapter: i,
        state: state.clone(),
    });
    Ok(())
}

const COLUMN_FONT_SIZE: u8 = 10;
/// Space above a category heading, as a share of a row.
const HEADING_SPACE: f64 = 0.4;

enum Entry {
    /// Category heading and its group index; not a link, but a link target.
    Heading(String, usize),
    Line(ContentsLine),
}

/// Contents entries in two columns, filled column by column and page by page.
struct Columns {
    entries: Vec<Entry>,
    /// First entry not yet drawn.
    next: usize,
    chapter: usize,
    state: Shared,
}

impl Element for Columns {
    fn render(
        &mut self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let row = base
            .with_font_size(COLUMN_FONT_SIZE)
            .line_height(&ctx.font_cache)
            * 1.35;
        // Positions are counted in rows; a column holds `rows` of them.
        let rows = f64::from(area.size().height) / f64::from(row);
        if rows < 2.0 {
            return Ok(RenderResult {
                size: Size::new(0, 0),
                has_more: true,
            });
        }
        let gap = Mm::from(12.0);
        let width = (area.size().width - gap) / 2.0;
        let cell = |col: usize, y: f64| {
            let left = (width + gap) * col as f64;
            let mut cell = area.clone();
            cell.add_offset(Position {
                x: left,
                y: row * y,
            });
            cell.set_width(width);
            (cell, MARGIN + f64::from(left))
        };

        let (mut col, mut y, mut used) = (0, 0.0, 0.0_f64);
        while let Some(entry) = self.entries.get(self.next) {
            match entry {
                Entry::Heading(text, g) => {
                    // A little space above, unless at the top of a column, and
                    // never a heading alone at the bottom of a column.
                    let above = if y > 0.0 { HEADING_SPACE } else { 0.0 };
                    if y + above + 2.0 > rows {
                        (col, y) = (col + 1, 0.0);
                    } else {
                        y += above;
                    }
                    if col == 2 {
                        break;
                    }
                    let (cell, _) = cell(col, y);
                    let style = base.with_font_size(COLUMN_FONT_SIZE).bold();
                    cell.print_str(&ctx.font_cache, Position::default(), style, text)?;
                    // Remember the page of the heading, for links that jump to it.
                    let mut state = self.state.borrow_mut();
                    let page = state.page;
                    state.group_marks[self.chapter][*g].get_or_insert(page);
                }
                Entry::Line(line) => {
                    if y + 1.0 > rows {
                        (col, y) = (col + 1, 0.0);
                    }
                    if col == 2 {
                        break;
                    }
                    let (cell, x) = cell(col, y);
                    line.draw(ctx, cell, base, x)?;
                }
            }
            y += 1.0;
            used = used.max(y);
            self.next += 1;
        }
        Ok(RenderResult {
            size: Size::new(area.size().width, row * used),
            has_more: self.next < self.entries.len(),
        })
    }
}

/// The group headings of a chapter as one line of links, separated by dots
/// and wrapped onto more lines if needed.
struct GroupIndex {
    chapter: usize,
    headings: Vec<(usize, String)>,
    state: Shared,
}

impl Element for GroupIndex {
    fn render(
        &mut self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let fonts = &ctx.font_cache;
        let text = base.with_font_size(COLUMN_FONT_SIZE).bold();
        let grey = base.with_font_size(COLUMN_FONT_SIZE).with_color(GREY);
        let separator = "  ·  ";
        let row = text.line_height(fonts) * 1.35;
        let width = area.size().width;

        let mut state = self.state.borrow_mut();
        let page = state.page;
        let top = state.bottom - f64::from(area.size().height);
        let (mut x, mut y) = (Mm::from(0.0), Mm::from(0.0));
        for (n, (g, heading)) in self.headings.iter().enumerate() {
            let w = text.str_width(fonts, heading);
            let sep = grey.str_width(fonts, separator);
            if n > 0 {
                if x + sep + w > width {
                    (x, y) = (Mm::from(0.0), y + row);
                } else {
                    area.print_str(fonts, Position::new(x, y), grey, separator)?;
                    x += sep;
                }
            }
            area.print_str(fonts, Position::new(x, y), text, heading)?;
            let (x0, y0) = (MARGIN + f64::from(x), top + f64::from(y));
            let rect = (
                x0 - 1.0,
                y0 - 1.0,
                x0 + f64::from(w) + 1.0,
                y0 + f64::from(text.line_height(fonts)) + 1.0,
            );
            state.links.push(Link {
                page,
                rect,
                target: Target::Group(self.chapter, *g),
            });
            x += w;
        }
        Ok(RenderResult {
            size: Size::new(width, y + row),
            has_more: false,
        })
    }
}

/// "Chapter 1:  Breakfast . . . . . . . . 1", dots aligned across lines.
/// Without a label the title starts at the left edge. The whole line is a
/// link to its target.
struct ContentsLine {
    label: String,
    title: String,
    page: String,
    font_size: u8,
    /// Row height as a multiple of the line height.
    spacing: f64,
    link: (Shared, Target),
}

impl ContentsLine {
    fn row_height(&self, ctx: &genpdf::Context, base: style::Style) -> Mm {
        base.with_font_size(self.font_size)
            .line_height(&ctx.font_cache)
            * self.spacing
    }

    /// Draws the line at the top of `area`, which starts `x` mm from the
    /// left edge of the page, and records its link.
    fn draw(
        &self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
        x: f64,
    ) -> Result<(), genpdf::error::Error> {
        let fonts = &ctx.font_cache;
        let text = base.with_font_size(self.font_size);
        let grey = text.with_color(GREY);
        let width = area.size().width;

        let title_x = if self.label.is_empty() {
            Mm::from(0.0)
        } else {
            area.print_str(fonts, Position::new(0, 0), grey, &self.label)?;
            grey.str_width(fonts, &self.label) + Mm::from(2.5)
        };
        let page_x = width - text.str_width(fonts, &self.page);
        area.print_str(
            fonts,
            Position::new(page_x, Mm::from(0.0)),
            text,
            &self.page,
        )?;

        // Shorten a title that would run into the page number.
        let step = Mm::from(f64::from(self.font_size) * 0.18);
        let room = width - title_x - text.str_width(fonts, "000") - step * 2.0;
        let title = fit(fonts, text, &self.title, room);
        area.print_str(fonts, Position::new(title_x, Mm::from(0.0)), text, &title)?;

        // Dots on a fixed grid from the right edge, so they line up.
        let start = title_x + text.str_width(fonts, &title) + step;
        // Stop short of the widest page number expected (three digits).
        let mut dot = width - text.str_width(fonts, "000") - step;
        while dot > start {
            area.print_str(fonts, Position::new(dot, Mm::from(0.0)), grey, ".")?;
            dot -= step;
        }

        // Remember where this line sits on the page, for the link.
        let mut state = self.link.0.borrow_mut();
        let top = state.bottom - f64::from(area.size().height);
        let rect = (
            x,
            top - 1.0,
            x + f64::from(width),
            top + f64::from(text.line_height(fonts)) + 1.0,
        );
        let page = state.page;
        state.links.push(Link {
            page,
            rect,
            target: self.link.1,
        });
        Ok(())
    }
}

/// `s`, or as much of it as fits in `room` followed by an ellipsis.
fn fit(fonts: &fonts::FontCache, style: style::Style, s: &str, room: Mm) -> String {
    if style.str_width(fonts, s) <= room {
        return s.to_string();
    }
    let mut cut = s.to_string();
    while !cut.is_empty() && style.str_width(fonts, &format!("{cut}…")) > room {
        cut.pop();
    }
    format!("{}…", cut.trim_end())
}

impl Element for ContentsLine {
    fn render(
        &mut self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let height = self.row_height(ctx, base);
        if area.size().height < height {
            return Ok(RenderResult {
                size: Size::new(0, 0),
                has_more: true,
            });
        }
        let width = area.size().width;
        self.draw(ctx, area, base, MARGIN)?;
        Ok(RenderResult {
            size: Size::new(width, height),
            has_more: false,
        })
    }
}
