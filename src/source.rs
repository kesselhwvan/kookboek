//! Source layer: reads Markdown files and parses them into `Recipe` values.
//! The YAML front matter becomes typed fields; the Markdown body becomes
//! sections split on `##` headings.

use crate::ingredient::Ingredient;
use anyhow::{Context, Result, bail};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One recipe. The front matter is in Dutch; `jsonld.rs` writes it with the
/// property names of https://schema.org/Recipe.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    #[serde(rename = "naam")]
    pub name: String,
    /// Group within the chapter, e.g. `pasta`. Missing or equal to the
    /// chapter means the recipe is not grouped.
    #[serde(rename = "categorie")]
    pub recipe_category: Option<String>,
    #[serde(rename = "keuken")]
    pub recipe_cuisine: Option<String>,
    #[serde(rename = "aangemaakt", default, deserialize_with = "text")]
    pub date_created: Option<String>,
    #[serde(rename = "gewijzigd", default, deserialize_with = "text")]
    pub date_modified: Option<String>,
    /// The months the recipe can be made in, e.g. `{van: oktober, tot: maart}`.
    /// Empty means all year.
    #[serde(rename = "seizoen", default)]
    pub season: Option<Season>,
    #[serde(rename = "benodigdheden", default)]
    pub tool: Vec<String>,
    /// E.g. `35 minuten` or `1 uur 30 minuten`.
    #[serde(rename = "tijd", default, deserialize_with = "text")]
    pub total_time: Option<String>,
    /// Free text, e.g. `4 porties (250 ml)`.
    #[serde(rename = "opbrengst", default, deserialize_with = "text")]
    pub recipe_yield: Option<String>,
    /// Dutch diet names in the file, e.g. `glutenvrij`; stored as the
    /// schema.org names, e.g. `GlutenFreeDiet`. See `lang::DUTCH.diets`.
    #[serde(rename = "dieet", default)]
    pub suitable_for_diet: Vec<String>,
    /// One ingredient per line, e.g. `{product: ui, hoeveelheid: 1}`;
    /// see `ingredient.rs`. JSON-LD gets each as one line of text.
    #[serde(rename = "ingredienten", default)]
    pub recipe_ingredient: Vec<Ingredient>,

    /// Chapter slug, e.g. `dinner`: the name of the folder the file is in.
    #[serde(skip)]
    pub chapter: String,
    /// File name without `.md`, e.g. `tzatziki`.
    #[serde(skip)]
    pub file: String,
    /// `total_time` in minutes.
    #[serde(skip)]
    pub minutes: Option<u32>,
    /// Filled from the Markdown body, not the front matter.
    #[serde(skip)]
    pub sections: Vec<Section>,
}

/// The months a recipe can be made in, from `van` up to and including
/// `tot`. The range may cross the new year: oktober to maart.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Season {
    pub van: String,
    pub tot: String,
    /// `van` and `tot` as month numbers, 1 to 12.
    #[serde(skip)]
    pub months: (u32, u32),
}

impl Recipe {
    /// Whether the recipe can be made in `month` (1 to 12).
    pub fn in_season(&self, month: u32) -> bool {
        match &self.season {
            None => true,
            Some(Season {
                months: (from, to), ..
            }) if from <= to => (*from..=*to).contains(&month),
            Some(Season {
                months: (from, to), ..
            }) => month >= *from || month <= *to,
        }
    }
}

/// The number of a Dutch month name: "maart" -> 3.
pub fn month_number(name: &str) -> Option<u32> {
    let name = name.trim().to_lowercase();
    crate::lang::DUTCH
        .months
        .iter()
        .position(|m| *m == name)
        .map(|i| i as u32 + 1)
}

/// Reads a number, date or text as text, so `opbrengst: 4` also works.
pub fn text<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(
        Option::<serde_yaml::Value>::deserialize(d)?.and_then(|v| match v {
            serde_yaml::Value::String(s) => Some(s),
            serde_yaml::Value::Number(n) => Some(n.to_string()),
            serde_yaml::Value::Bool(b) => Some(b.to_string()),
            _ => None,
        }),
    )
}

/// Minutes in a Dutch duration such as `45 minuten`, `1 uur 30 minuten`
/// or `1 dag`.
fn minutes(duration: &str) -> Option<u32> {
    let words: Vec<&str> = duration.split_whitespace().collect();
    if words.is_empty() || !words.len().is_multiple_of(2) {
        return None;
    }
    let mut total = 0;
    for pair in words.chunks(2) {
        let n: u32 = pair[0].parse().ok()?;
        let factor = match pair[1].to_lowercase().as_str() {
            "minuut" | "minuten" | "min" => 1,
            "uur" | "uren" => 60,
            "dag" | "dagen" => 24 * 60,
            _ => return None,
        };
        total += n * factor;
    }
    Some(total)
}

#[derive(Debug)]
pub struct Section {
    pub heading: String,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone)]
pub enum Block {
    Paragraph(String),
    Numbered(Vec<String>),
    Bullets(Vec<String>),
}

/// Folders that are not part of the book: the recipe template, and draft recipes
/// that still need to be reviewed before they move to a chapter folder.
pub const DRAFT_FOLDER: &str = "concepten";
const SKIPPED_FOLDERS: &[&str] = &["template", DRAFT_FOLDER];

/// Every recipe file under `dir`, searched recursively and sorted by path.
/// The template and draft folders are skipped.
pub fn recipe_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            if path
                .file_name()
                .is_some_and(|n| !SKIPPED_FOLDERS.iter().any(|s| n == *s))
            {
                files.extend(recipe_files(&path)?);
            }
        } else if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// A recipe file as text, with the chapter (its folder) and its file
/// name without `.md`. The app gets the recipes in this form, as one JSON
/// file, and parses them on the phone.
#[derive(Serialize, Deserialize)]
pub struct RecipeFile {
    #[serde(rename = "hoofdstuk")]
    pub chapter: String,
    #[serde(rename = "bestand")]
    pub file: String,
    #[serde(rename = "tekst")]
    pub text: String,
}

/// Reads every recipe file under `dir`, in path order. The folder a file
/// is in is its chapter.
pub fn read_files(dir: &Path) -> Result<Vec<RecipeFile>> {
    let mut out = Vec::new();
    for path in recipe_files(dir)? {
        let Some(folder) = path
            .parent()
            .filter(|p| *p != dir)
            .and_then(|p| p.file_name())
        else {
            bail!(
                "{} is not in a chapter folder, e.g. {}/dinner/",
                path.display(),
                dir.display()
            );
        };
        out.push(RecipeFile {
            chapter: folder.to_string_lossy().to_lowercase(),
            file: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            text: std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?,
        });
    }
    Ok(out)
}

/// Loads every recipe under `dir`, in path order. A recipe is known by its
/// file name (e.g. `tzatziki`), so two files with the same name are a
/// warning.
pub fn load_dir(dir: &Path) -> Result<Vec<Recipe>> {
    let files = read_files(dir)?;
    let mut seen = std::collections::HashSet::new();
    for f in &files {
        if !seen.insert(&f.file) {
            eprintln!("warning: two recipes are called {}.md", f.file);
        }
    }
    parse_all(&files)
}

/// Parses recipe files, e.g. those `read_files` read.
pub fn parse_all(files: &[RecipeFile]) -> Result<Vec<Recipe>> {
    files
        .iter()
        .map(|f| parse(f).with_context(|| format!("in {}/{}.md", f.chapter, f.file)))
        .collect()
}

/// Parses one recipe file: the front matter and the Markdown body.
pub fn parse(f: &RecipeFile) -> Result<Recipe> {
    let text = &f.text;
    let (front, body) = split_front_matter(text)?;
    let mut recipe: Recipe = serde_yaml::from_str(front).context("invalid front matter")?;
    let clean = |s: Option<String>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    recipe.recipe_category = clean(recipe.recipe_category).map(|c| c.to_lowercase());
    recipe.recipe_cuisine = clean(recipe.recipe_cuisine);
    recipe.total_time = clean(recipe.total_time);
    recipe.recipe_yield = clean(recipe.recipe_yield);
    if recipe.name.trim().is_empty() {
        bail!("'naam' in the front matter is empty");
    }
    if let Some(t) = &recipe.total_time {
        recipe.minutes = Some(minutes(t).with_context(|| {
            format!("tijd '{t}' is not a duration such as 35 minuten or 1 uur 30 minuten")
        })?);
    }
    let diets = crate::lang::DUTCH.diets;
    for diet in &mut recipe.suitable_for_diet {
        let Some((name, _)) = diets
            .iter()
            .find(|(_, label)| label.eq_ignore_ascii_case(diet.trim()))
        else {
            let known: Vec<String> = diets.iter().map(|(_, l)| l.to_lowercase()).collect();
            bail!(
                "unknown diet '{diet}' in dieet; use one of {}",
                known.join(", ")
            );
        };
        *diet = name.to_string();
    }
    if let Some(season) = &mut recipe.season {
        let month = |m: &str| {
            month_number(m).with_context(|| {
                format!("'{m}' in seizoen is not a month; write it in full, e.g. oktober")
            })
        };
        season.months = (month(&season.van)?, month(&season.tot)?);
    }
    for i in &recipe.recipe_ingredient {
        i.check()?;
        if let Some(a) = i.amount()
            && a.unit.is_empty()
            && a.value > 1.0
            && crate::ingredient::plural(&i.product).is_none()
        {
            eprintln!(
                "warning: {} '{}' in {}: add its plural to PLURALS in src/ingredient.rs",
                a.number, i.product, f.file
            );
        }
    }
    recipe.sections = parse_body(body);
    recipe.chapter = f.chapter.clone();
    recipe.file = f.file.clone();
    Ok(recipe)
}

/// Splits `---\n<yaml>\n---\n<markdown>` into its two parts.
fn split_front_matter(text: &str) -> Result<(&str, &str)> {
    let text = text.trim_start_matches('\u{feff}');
    let Some(rest) = text.strip_prefix("---") else {
        bail!("file does not start with '---' front matter");
    };
    let Some(end) = rest.find("\n---") else {
        bail!("front matter has no closing '---'");
    };
    let front = &rest[..end];
    // The body starts on the line after the closing '---'. Trimming dashes
    // instead would eat the '-' of a body that starts with a bullet list.
    let after = &rest[end + 1..];
    let body = after.split_once('\n').map_or("", |(_, body)| body);
    Ok((front, body))
}

/// Turns the Markdown body into sections. `#` headings are skipped because
/// the title comes from the front matter. Inline styling is flattened.
fn parse_body(body: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut text = String::new(); // text of the current paragraph or item
    let mut items: Vec<String> = Vec::new();
    let mut ordered = false;
    let mut in_item = false;

    let current = |sections: &mut Vec<Section>| -> usize {
        if sections.is_empty() {
            sections.push(Section {
                heading: String::new(),
                blocks: Vec::new(),
            });
        }
        sections.len() - 1
    };

    for event in Parser::new(body) {
        match event {
            Event::Start(Tag::Heading { .. }) => {
                text.clear();
            }
            Event::End(TagEnd::Heading(level)) => {
                if level != HeadingLevel::H1 {
                    sections.push(Section {
                        heading: text.trim().to_string(),
                        blocks: Vec::new(),
                    });
                }
                text.clear();
            }
            Event::Start(Tag::List(start)) => {
                ordered = start.is_some();
                items.clear();
            }
            Event::End(TagEnd::List(_)) => {
                let i = current(&mut sections);
                let list = std::mem::take(&mut items);
                let block = if ordered {
                    Block::Numbered(list)
                } else {
                    Block::Bullets(list)
                };
                sections[i].blocks.push(block);
            }
            Event::Start(Tag::Item) => {
                in_item = true;
                text.clear();
            }
            Event::End(TagEnd::Item) => {
                items.push(text.trim().to_string());
                in_item = false;
                text.clear();
            }
            Event::Start(Tag::Paragraph) if !in_item => text.clear(),
            Event::End(TagEnd::Paragraph) if !in_item => {
                let i = current(&mut sections);
                sections[i]
                    .blocks
                    .push(Block::Paragraph(text.trim().to_string()));
                text.clear();
            }
            Event::End(TagEnd::Paragraph) => text.push(' '), // loose list item
            Event::Text(t) | Event::Code(t) => text.push_str(&t),
            Event::SoftBreak | Event::HardBreak => text.push(' '),
            _ => {}
        }
    }
    sections
}
