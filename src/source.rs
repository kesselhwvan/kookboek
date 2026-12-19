//! Source layer: reads Markdown files and parses them into `Recipe` values.
//! The YAML front matter becomes typed fields; the Markdown body becomes
//! sections split on `##` headings.

use crate::ingredient::Ingredient;
use anyhow::{Context, Result, bail};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// One recipe. The front matter uses the property names of
/// https://schema.org/Recipe, so it maps one to one onto JSON-LD.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Recipe {
    pub name: String,
    pub author: Option<String>,
    /// Group within the chapter, e.g. `pasta`. Missing or equal to the
    /// chapter means the recipe is not grouped.
    pub recipe_category: Option<String>,
    pub recipe_cuisine: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub date_created: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub date_modified: Option<String>,
    pub image: Option<String>,
    #[serde(default)]
    pub tool: Vec<String>,
    /// ISO 8601 duration, e.g. `PT1H30M`.
    pub total_time: Option<String>,
    /// Free text, e.g. `4 servings (250 ml)`.
    #[serde(default, deserialize_with = "text")]
    pub recipe_yield: Option<String>,
    /// schema.org diet names, e.g. `GlutenFreeDiet`; see `lang::DUTCH.diets`.
    #[serde(default)]
    pub suitable_for_diet: Vec<String>,
    /// One ingredient per line, e.g. `{product: ui, hoeveelheid: 1}`;
    /// see `ingredient.rs`. JSON-LD gets each as one line of text.
    #[serde(default)]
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

/// Reads a number, date or text as text, so `recipeYield: 4` also works.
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

/// Minutes in an ISO 8601 duration such as `PT45M`, `PT1H30M` or `P1DT2H`.
fn minutes(duration: &str) -> Option<u32> {
    let rest = duration.trim().strip_prefix('P')?;
    let (days, time) = rest.split_once('T').unwrap_or((rest, ""));
    let mut total = 0;
    for (part, units) in [
        (days, &[('D', 24 * 60)][..]),
        (time, &[('H', 60), ('M', 1), ('S', 0)][..]),
    ] {
        let mut number = String::new();
        for c in part.chars() {
            if c.is_ascii_digit() {
                number.push(c);
            } else {
                let &(_, factor) = units.iter().find(|(u, _)| *u == c)?;
                total += number.parse::<u32>().ok()? * factor;
                number.clear();
            }
        }
        if !number.is_empty() {
            return None;
        }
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

/// Loads every recipe under `dir`, in path order. The folder a file is in
/// is its chapter. A recipe is known by its file name (e.g. `tzatziki`), so
/// two files with the same name are a warning.
pub fn load_dir(dir: &Path) -> Result<Vec<Recipe>> {
    let mut recipes = Vec::new();
    let mut seen = std::collections::HashMap::new();
    for path in recipe_files(dir)? {
        let mut recipe = load_file(&path).with_context(|| format!("in {}", path.display()))?;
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
        recipe.chapter = folder.to_string_lossy().to_lowercase();
        recipe.file = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if let Some(first) = seen.insert(recipe.file.clone(), path.clone()) {
            eprintln!(
                "warning: {} and {} have the same file name",
                first.display(),
                path.display()
            );
        }
        recipes.push(recipe);
    }
    Ok(recipes)
}

pub fn load_file(path: &Path) -> Result<Recipe> {
    let text = std::fs::read_to_string(path)?;
    let (front, body) = split_front_matter(&text)?;
    let mut recipe: Recipe = serde_yaml::from_str(front).context("invalid front matter")?;
    let clean = |s: Option<String>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    recipe.recipe_category = clean(recipe.recipe_category).map(|c| c.to_lowercase());
    recipe.recipe_cuisine = clean(recipe.recipe_cuisine);
    recipe.author = clean(recipe.author);
    recipe.image = clean(recipe.image);
    recipe.total_time = clean(recipe.total_time);
    recipe.recipe_yield = clean(recipe.recipe_yield);
    if recipe.name.trim().is_empty() {
        bail!("'name' in the front matter is empty");
    }
    if let Some(t) = &recipe.total_time {
        recipe.minutes = Some(minutes(t).with_context(|| {
            format!("totalTime '{t}' is not an ISO 8601 duration such as PT30M or PT1H30M")
        })?);
    }
    for diet in &mut recipe.suitable_for_diet {
        let name = diet
            .trim()
            .trim_start_matches("https://schema.org/")
            .trim_start_matches("http://schema.org/");
        let diets = crate::lang::DUTCH.diets;
        if !diets.iter().any(|(d, _)| *d == name) {
            let known: Vec<_> = diets.iter().map(|(d, _)| *d).collect();
            bail!(
                "unknown diet '{diet}' in suitableForDiet; use one of {}",
                known.join(", ")
            );
        }
        *diet = name.to_string();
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
                a.number,
                i.product,
                path.display()
            );
        }
    }
    recipe.sections = parse_body(body);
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
