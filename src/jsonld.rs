//! Writes a recipe as schema.org JSON-LD (https://schema.org/Recipe), the
//! standard format that search engines and recipe apps read. The Dutch
//! front matter is translated here: field names, the time as an ISO 8601
//! duration and the diets as schema.org names. The season and the Tips and
//! Variaties sections have no schema.org property and are left out.

use crate::format::capitalize;
use crate::lang::Lang;
use crate::source::{Block, Recipe};
use serde_json::{Map, Value, json};
use std::fmt::Write as _;

pub fn to_jsonld(r: &Recipe, lang: &Lang) -> Value {
    let mut m = Map::new();
    let mut put = |key: &str, value: Value| {
        m.insert(key.to_string(), value);
    };
    put("@context", json!("https://schema.org"));
    put("@type", json!("Recipe"));
    put("name", json!(capitalize(&r.name)));
    put("inLanguage", json!(lang.code));
    if let Some(d) = section_text(r, lang.description).first() {
        put("description", json!(d));
    }
    if let Some(d) = &r.date_created {
        put("dateCreated", json!(d));
    }
    if let Some(d) = &r.date_modified {
        put("dateModified", json!(d));
    }
    let category = r
        .recipe_category
        .clone()
        .unwrap_or_else(|| lang.chapter_title(&r.chapter));
    put("recipeCategory", json!(capitalize(&category)));
    if let Some(c) = &r.recipe_cuisine {
        put("recipeCuisine", json!(capitalize(c)));
    }
    if let Some(m) = r.minutes {
        put("totalTime", json!(iso_duration(m)));
    }
    if let Some(y) = &r.recipe_yield {
        put("recipeYield", json!(y));
    }
    if !r.suitable_for_diet.is_empty() {
        let diets: Vec<String> = r
            .suitable_for_diet
            .iter()
            .map(|d| format!("https://schema.org/{d}"))
            .collect();
        put("suitableForDiet", json!(diets));
    }
    if !r.tool.is_empty() {
        let tools: Vec<Value> = r
            .tool
            .iter()
            .map(|t| json!({ "@type": "HowToTool", "name": t }))
            .collect();
        put("tool", json!(tools));
    }
    let ingredients: Vec<String> = r
        .recipe_ingredient
        .iter()
        .map(|i| crate::format::capitalize(&i.text()))
        .collect();
    put("recipeIngredient", json!(ingredients));
    let steps: Vec<Value> = section_text(r, lang.instructions)
        .iter()
        .map(|s| json!({ "@type": "HowToStep", "text": s }))
        .collect();
    if !steps.is_empty() {
        put("recipeInstructions", json!(steps));
    }
    Value::Object(m)
}

/// Minutes as an ISO 8601 duration, as schema.org wants it: 90 -> "PT1H30M".
fn iso_duration(minutes: u32) -> String {
    let (d, h, m) = (minutes / 1440, minutes % 1440 / 60, minutes % 60);
    let mut out = String::from("P");
    if d > 0 {
        let _ = write!(out, "{d}D");
    }
    if h > 0 || m > 0 || d == 0 {
        out.push('T');
        if h > 0 {
            let _ = write!(out, "{h}H");
        }
        if m > 0 || h == 0 {
            let _ = write!(out, "{m}M");
        }
    }
    out
}

/// The paragraphs and list items of a section, e.g. each step of the instructions.
fn section_text(r: &Recipe, heading: &str) -> Vec<String> {
    r.sections
        .iter()
        .filter(|s| s.heading.eq_ignore_ascii_case(heading))
        .flat_map(|s| &s.blocks)
        .flat_map(|b| match b {
            Block::Paragraph(p) => vec![p.clone()],
            Block::Numbered(items) | Block::Bullets(items) => items.clone(),
        })
        .collect()
}
