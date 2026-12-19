//! Writes a recipe as schema.org JSON-LD (https://schema.org/Recipe), the
//! standard format that search engines and recipe apps read. The Notes and
//! Variations sections have no schema.org property and are left out.

use crate::format::capitalize;
use crate::lang::Lang;
use crate::source::{Block, Recipe};
use serde_json::{Map, Value, json};

pub fn to_jsonld(r: &Recipe, lang: &Lang) -> Value {
    let mut m = Map::new();
    let mut put = |key: &str, value: Value| {
        m.insert(key.to_string(), value);
    };
    put("@context", json!("https://schema.org"));
    put("@type", json!("Recipe"));
    put("name", json!(capitalize(&r.name)));
    put("inLanguage", json!(lang.code));
    if let Some(a) = &r.author {
        put("author", json!({ "@type": "Person", "name": a }));
    }
    if let Some(d) = section_text(r, lang.description).first() {
        put("description", json!(d));
    }
    if let Some(i) = &r.image {
        put("image", json!(i));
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
    if let Some(t) = &r.total_time {
        put("totalTime", json!(t));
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
