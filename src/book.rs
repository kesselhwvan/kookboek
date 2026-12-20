//! Book layer: groups formatted recipes into chapters and holds the
//! front-page text. A chapter exists only if at least one recipe names it.

use crate::format::{self, Doc};
use crate::lang::Lang;
use crate::source::Recipe;

pub const AUTHOR: &str = "Hugo van Kessel";

/// Chapter order. Chapters not listed here go before `basics` (which stays
/// last), in alphabetical order.
const ORDER: &[&str] = &[
    "ontbijt",
    "lunch",
    "diner",
    "desserts",
    "salades",
    "soepen",
    "dranken",
    "bakken",
    "sauzen-dressings-dips",
];
const LAST: &str = "basisrecepten";

/// Light colours for the chapter bars.
pub const PALETTE: &[(u8, u8, u8)] = &[
    (250, 226, 150), // yellow
    (246, 200, 152), // orange
    (240, 178, 172), // red
    (240, 192, 212), // pink
    (212, 192, 232), // lavender
    (190, 200, 226), // slate
    (172, 206, 236), // blue
    (166, 216, 210), // teal
    (192, 225, 182), // green
    (208, 178, 144), // brown
];

/// Chapters with a colour of their own (index into `PALETTE`). Any other
/// chapter gets the next palette colour that no chapter uses yet.
const CHAPTER_COLORS: &[(&str, usize)] = &[
    ("ontbijt", 0),
    ("lunch", 8),
    ("diner", 2),
    ("sauzen-dressings-dips", 6),
    ("bakken", 9),
    ("desserts", 4),
    ("soepen", 1),
    ("dranken", 7),
    ("salades", 3),
    ("basisrecepten", 5),
];

pub struct Chapter {
    /// Folder name, e.g. `soepen`.
    pub slug: String,
    pub number: usize,
    pub title: String,
    pub color: (u8, u8, u8),
    /// Recipes in book order: ungrouped first, then each group.
    pub docs: Vec<Doc>,
    /// Consecutive runs of `docs`. The first may have no heading.
    pub groups: Vec<Group>,
}

pub struct Group {
    /// Category heading, e.g. "Pasta"; `None` for ungrouped recipes.
    pub heading: Option<String>,
    pub docs: std::ops::Range<usize>,
}

pub struct Book {
    pub lang: &'static Lang,
    pub chapters: Vec<Chapter>,
    /// "December 2026  ·  v0.1.0"
    pub edition: String,
}

/// The chapter folder names of `recipes`, in book order.
pub fn chapter_order(recipes: &[Recipe]) -> Vec<String> {
    let mut slugs: Vec<&str> = recipes.iter().map(|r| r.chapter.as_str()).collect();
    slugs.sort_by_key(|s| {
        let rank = match ORDER.iter().position(|o| o == s) {
            Some(i) => i,
            None if *s == LAST => ORDER.len() + 1,
            None => ORDER.len(),
        };
        (rank, *s)
    });
    slugs.dedup();
    slugs.into_iter().map(String::from).collect()
}

pub fn build(recipes: &[Recipe], lang: &'static Lang) -> Book {
    let slugs = chapter_order(recipes);

    // Fixed colours first, then free palette colours for new chapters.
    let fixed = |slug: &str| {
        CHAPTER_COLORS
            .iter()
            .find(|(s, _)| *s == slug)
            .map(|(_, c)| *c)
    };
    let mut free = (0..PALETTE.len())
        .filter(|i| !CHAPTER_COLORS.iter().any(|(_, c)| c == i))
        .chain((0..PALETTE.len()).cycle());

    let chapters = slugs
        .iter()
        .enumerate()
        .map(|(i, slug)| {
            let title = lang.chapter_title(slug);
            let (docs, groups) = group(recipes.iter().filter(|r| r.chapter == *slug), &title, lang);
            Chapter {
                slug: slug.to_string(),
                number: i + 1,
                title,
                color: PALETTE[fixed(slug).unwrap_or_else(|| free.next().unwrap())],
                docs,
                groups,
            }
        })
        .collect();

    Book {
        lang,
        chapters,
        // The short form "v0.2.2" reads the same in both languages.
        edition: format!("{}  ·  v{}", month_year(lang), env!("CARGO_PKG_VERSION")),
    }
}

/// Orders a chapter's recipes into groups: recipes without a category of
/// their own first, then one group per category in alphabetical order.
/// Within a group, recipes are in alphabetical order of title. A category
/// equal to the chapter's folder name or title means no category.
fn group<'a>(
    recipes: impl Iterator<Item = &'a Recipe>,
    title: &str,
    lang: &Lang,
) -> (Vec<Doc>, Vec<Group>) {
    let title = title.to_lowercase();
    let mut recipes: Vec<(Option<&str>, &Recipe)> = recipes
        .map(|r| {
            (
                r.recipe_category
                    .as_deref()
                    .filter(|c| *c != r.chapter && *c != title),
                r,
            )
        })
        .collect();
    // None sorts before Some, so ungrouped recipes come first.
    recipes.sort_by_cached_key(|(category, r)| (*category, sort_key(&r.name)));

    let mut groups: Vec<Group> = Vec::new();
    for (i, (category, _)) in recipes.iter().enumerate() {
        let heading = category.map(format::capitalize);
        match groups.last_mut() {
            Some(g) if g.heading == heading => g.docs.end = i + 1,
            _ => groups.push(Group {
                heading,
                docs: i..i + 1,
            }),
        }
    }
    let docs = recipes
        .into_iter()
        .map(|(_, r)| format::to_doc(r, lang))
        .collect();
    (docs, groups)
}

/// Title for alphabetical sorting: lower case, with accents dropped so that
/// an accented title still sorts as if written without accents.
fn sort_key(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            c => c,
        })
        .collect()
}

/// Current month and year (UTC), e.g. "December 2026".
fn month_year(lang: &Lang) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Days since 1970-01-01 to civil date (Howard Hinnant's algorithm).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{} {year}", lang.months[(month - 1) as usize])
}
