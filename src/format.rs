//! Conversion layer: turns a `Recipe` into a `Doc`, a list of display-ready
//! text blocks. All wording and number formatting lives here, so the PDF
//! renderer only lays out text and could be swapped for HTML or LaTeX.

use crate::lang::Lang;
use crate::source::{Block, Recipe};

pub struct Doc {
    pub title: String,
    pub meta: Vec<String>,
    pub sections: Vec<DocSection>,
}

pub struct DocSection {
    pub heading: String,
    pub blocks: Vec<Block>,
}

pub fn to_doc(r: &Recipe, lang: &Lang) -> Doc {
    let mut meta = Vec::new();

    let mut line = Vec::new();
    if let Some(c) = &r.recipe_category {
        line.push(capitalize(c));
    }
    if let Some(c) = &r.recipe_cuisine {
        line.push(capitalize(c));
    }
    if let (Some(m), Some(t)) = (r.minutes, &r.total_time) {
        line.push(duration(m, t.contains(['H', 'D']), lang));
    }
    if let Some(y) = &r.recipe_yield {
        line.push(y.clone());
    }
    // Diets on the same line, in the order of the label list, so every
    // recipe lists them alike.
    line.extend(
        (lang.diets.iter())
            .filter(|(d, _)| r.suitable_for_diet.iter().any(|x| x == d))
            .filter_map(|(d, _)| lang.diet(d).map(String::from)),
    );
    if !line.is_empty() {
        meta.push(line.join("  ·  "));
    }
    // The author's name on its own line.
    if let Some(a) = &r.author {
        meta.push(a.clone());
    }

    let mut sections = Vec::new();
    // Description first, then ingredients, equipment and the remaining sections.
    let (desc, rest): (Vec<_>, Vec<_>) = r
        .sections
        .iter()
        .partition(|s| s.heading.eq_ignore_ascii_case(lang.description));
    for s in desc {
        sections.push(DocSection {
            heading: String::new(),
            blocks: s.blocks.clone(),
        });
    }
    if !r.recipe_ingredient.is_empty() {
        sections.push(DocSection {
            heading: lang.ingredients.into(),
            blocks: vec![Block::Bullets(
                r.recipe_ingredient
                    .iter()
                    .map(|i| capitalize(&fractions(&i.text())))
                    .collect(),
            )],
        });
    }
    if !r.tool.is_empty() {
        sections.push(DocSection {
            heading: lang.equipment.into(),
            blocks: vec![Block::Bullets(
                r.tool.iter().map(|e| capitalize(e)).collect(),
            )],
        });
    }
    for s in rest {
        sections.push(DocSection {
            heading: s.heading.clone(),
            blocks: s.blocks.clone(),
        });
    }

    Doc {
        title: capitalize(&r.name),
        meta,
        sections,
    }
}

/// 45 -> "45 minutes"; with `hours`, 90 -> "1 hour 30 minutes".
fn duration(minutes: u32, hours: bool, lang: &Lang) -> String {
    let plural =
        |n: u32, (one, more): (&str, &str)| format!("{n} {}", if n == 1 { one } else { more });
    let (h, m) = (minutes / 60, minutes % 60);
    match (hours && h > 0, m) {
        (false, _) => plural(minutes, lang.minute),
        (true, 0) => plural(h, lang.hour),
        (true, _) => format!("{} {}", plural(h, lang.hour), plural(m, lang.minute)),
    }
}

/// Typesets simple fractions: "1/2 cucumber" -> "½ cucumber", "1 1/2 l" -> "1½ l".
fn fractions(text: &str) -> String {
    const SIGNS: &[(&str, &str)] = &[
        ("1/4", "¼"),
        ("1/3", "⅓"),
        ("1/2", "½"),
        ("2/3", "⅔"),
        ("3/4", "¾"),
    ];
    let mut out: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match SIGNS.iter().find(|(f, _)| *f == word) {
            Some((_, sign)) => match out.last_mut() {
                Some(prev) if prev.chars().all(|c| c.is_ascii_digit()) && !prev.is_empty() => {
                    prev.push_str(sign)
                }
                _ => out.push(sign.to_string()),
            },
            None => out.push(word.to_string()),
        }
    }
    out.join(" ")
}

/// First letter upper case; Dutch "ij" becomes "IJ", as in "IJs".
pub fn capitalize(s: &str) -> String {
    if let Some(rest) = s.strip_prefix("ij") {
        return format!("IJ{rest}");
    }
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
