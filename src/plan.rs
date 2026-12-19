//! A meal plan: random recipes from chosen chapters, with one combined
//! grocery list. Ingredients are free text ("300 g rode linzen", "1 ui"),
//! so amounts are read from the start of each line where possible and
//! added up when the same ingredient comes in the same unit.

use crate::format::capitalize;
use crate::source::Recipe;
use anyhow::{Result, bail};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Units that can come after the amount, with the unit they add up in and
/// the factor to it (1 kg = 1000 g).
const UNITS: &[(&str, &str, f64)] = &[
    ("kg", "g", 1000.0),
    ("g", "g", 1.0),
    ("l", "ml", 1000.0),
    ("dl", "ml", 100.0),
    ("cl", "ml", 10.0),
    ("ml", "ml", 1.0),
    ("el", "el", 1.0),
    ("tl", "tl", 1.0),
    ("snufje", "snufje", 1.0),
    ("teentje", "teentjes", 1.0),
    ("teentjes", "teentjes", 1.0),
    ("takje", "takjes", 1.0),
    ("takjes", "takjes", 1.0),
    ("stengel", "stengels", 1.0),
    ("stengels", "stengels", 1.0),
    ("plak", "plakken", 1.0),
    ("plakken", "plakken", 1.0),
    ("plakjes", "plakjes", 1.0),
    ("sneetjes", "sneetjes", 1.0),
    ("blaadjes", "blaadjes", 1.0),
    ("bosje", "bosjes", 1.0),
    ("bos", "bosjes", 1.0),
    ("pot", "potten", 1.0),
    ("potten", "potten", 1.0),
    ("blik", "blikken", 1.0),
    ("stukje", "stukjes", 1.0),
];

/// One line of the grocery list: an amount (if the line has one), a unit
/// and the ingredient's name.
#[derive(Debug, PartialEq)]
pub struct Item {
    pub amount: Option<f64>,
    pub unit: String,
    pub name: String,
}

/// Reads "1 1/2", "1,5", "0.5" or "1/2" at the start of `words`; returns
/// the amount and how many words it took.
fn amount(words: &[&str]) -> Option<(f64, usize)> {
    let one = |w: &str| -> Option<f64> {
        if let Some((a, b)) = w.split_once('/') {
            let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
            return (b != 0.0).then(|| a / b);
        }
        w.replace(',', ".").parse().ok()
    };
    let first = one(words.first()?)?;
    if let Some(second) = words
        .get(1)
        .filter(|w| w.contains('/'))
        .and_then(|w| one(w))
    {
        return Some((first + second, 2));
    }
    Some((first, 1))
}

/// Splits an ingredient line into amount, unit and name. The name stops
/// before a comma or a bracket: "1 kg kruimige aardappelen, geschild" is
/// 1000 g "kruimige aardappelen".
pub fn parse(line: &str) -> Item {
    let words: Vec<&str> = line.split_whitespace().collect();
    let name_of = |rest: &[&str]| {
        let text = rest.join(" ");
        let end = text.find([',', '(']).unwrap_or(text.len());
        text[..end].trim().to_string()
    };
    match amount(&words) {
        Some((value, used)) => {
            let rest = &words[used..];
            if let Some(&(_, unit, factor)) = rest
                .first()
                .and_then(|w| UNITS.iter().find(|(u, _, _)| u == w))
            {
                Item {
                    amount: Some(value * factor),
                    unit: unit.to_string(),
                    name: name_of(&rest[1..]),
                }
            } else {
                Item {
                    amount: Some(value),
                    unit: String::new(),
                    name: name_of(rest),
                }
            }
        }
        None => Item {
            amount: None,
            unit: String::new(),
            name: name_of(&words),
        },
    }
}

/// An amount the Dutch way: "1,5", "250", "1/2" for a half.
fn number(value: f64) -> String {
    if (value - value.round()).abs() < 0.01 {
        return format!("{}", value.round());
    }
    if (value - 0.5).abs() < 0.01 {
        return "1/2".to_string();
    }
    format!("{value:.1}").replace('.', ",")
}

/// The combined grocery list for `recipes`: equal ingredients in the same
/// unit are added up; lines without an amount appear once.
pub fn groceries(recipes: &[&Recipe]) -> Vec<String> {
    // Per ingredient and unit: the total, the name as first written, and
    // whether it is optional in every recipe.
    let mut counted: BTreeMap<(String, String), (f64, String, bool)> = BTreeMap::new();
    let mut plain: BTreeMap<String, String> = BTreeMap::new();
    for line in recipes.iter().flat_map(|r| &r.recipe_ingredient) {
        let item = parse(line);
        let key = item.name.to_lowercase();
        let optional = line.contains("optioneel");
        match item.amount {
            Some(value) if !key.is_empty() => {
                let entry =
                    counted
                        .entry((key, item.unit))
                        .or_insert((0.0, item.name.clone(), true));
                entry.0 += value;
                entry.2 &= optional;
            }
            _ => {
                plain.entry(key).or_insert_with(|| line.trim().to_string());
            }
        }
    }
    let mut lines: Vec<(String, String)> = counted
        .into_iter()
        .map(|((key, unit), (value, name, optional))| {
            // Large amounts read better in kg and l.
            let (value, unit) = match unit.as_str() {
                "g" if value >= 1000.0 => (value / 1000.0, "kg".to_string()),
                "ml" if value >= 1000.0 => (value / 1000.0, "l".to_string()),
                _ => (value, unit),
            };
            let mut text = if unit.is_empty() {
                format!("{} {name}", number(value))
            } else {
                format!("{} {unit} {name}", number(value))
            };
            if optional {
                text.push_str(" (optioneel)");
            }
            (key, text)
        })
        .collect();
    lines.extend(
        plain
            .into_iter()
            .filter(|(_, line)| !line.is_empty())
            .map(|(name, line)| (name, capitalize(&line))),
    );
    lines.sort_by(|a, b| a.0.cmp(&b.0));
    lines.into_iter().map(|(_, text)| text).collect()
}

/// A small random number generator, seeded from the clock unless a seed is
/// given, so the same seed always gives the same plan.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
}

/// Picks recipes for `wishes` ("diner 2 ontbijt 1") and writes the plan
/// with its grocery list as Markdown.
pub fn plan(recipes: &[Recipe], wishes: &[String], seed: Option<u64>) -> Result<String> {
    if wishes.is_empty() || !wishes.len().is_multiple_of(2) {
        bail!(
            "give a chapter and a number, for example: plan diner 2 (or: plan diner 2 ontbijt 1)"
        );
    }
    let seed = seed.unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
    });
    let mut rng = Random(seed);
    let mut chosen: Vec<&Recipe> = Vec::new();
    for pair in wishes.chunks(2) {
        let chapter = pair[0].to_lowercase();
        let Ok(count) = pair[1].parse::<usize>() else {
            bail!("'{}' is not a number of recipes", pair[1]);
        };
        let mut pool: Vec<&Recipe> = recipes
            .iter()
            .filter(|r| r.chapter == chapter && !chosen.iter().any(|c| std::ptr::eq(*c, *r)))
            .collect();
        if pool.is_empty() {
            let mut chapters: Vec<&str> = recipes.iter().map(|r| r.chapter.as_str()).collect();
            chapters.sort_unstable();
            chapters.dedup();
            bail!(
                "no recipes in chapter '{chapter}'; choose from: {}",
                chapters.join(", ")
            );
        }
        if count > pool.len() {
            eprintln!(
                "warning: '{chapter}' has only {} recipe(s); taking all of them",
                pool.len()
            );
        }
        for _ in 0..count.min(pool.len()) {
            chosen.push(pool.remove(rng.below(pool.len())));
        }
    }

    let mut out = String::from("# Weekmenu\n\n## Recepten\n\n");
    for r in &chosen {
        let _ = writeln!(out, "- {} ({})", capitalize(&r.name), r.chapter);
    }
    out.push_str("\n## Boodschappen\n\n");
    for line in groceries(&chosen) {
        let _ = writeln!(out, "- [ ] {line}");
    }
    let _ = write!(
        out,
        "\nNog eens hetzelfde menu: `cargo run -- plan {} --seed {seed}`\n",
        wishes.join(" ")
    );
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(amount: Option<f64>, unit: &str, name: &str) -> Item {
        Item {
            amount,
            unit: unit.to_string(),
            name: name.to_string(),
        }
    }

    #[test]
    fn reads_amounts_units_and_names() {
        assert_eq!(
            parse("300 g rode linzen"),
            item(Some(300.0), "g", "rode linzen")
        );
        assert_eq!(
            parse("1 kg kruimige aardappelen, geschild"),
            item(Some(1000.0), "g", "kruimige aardappelen")
        );
        assert_eq!(parse("1/2 komkommer"), item(Some(0.5), "", "komkommer"));
        assert_eq!(parse("1 1/2 l melk"), item(Some(1500.0), "ml", "melk"));
        assert_eq!(
            parse("2 teentjes knoflook"),
            item(Some(2.0), "teentjes", "knoflook")
        );
        assert_eq!(
            parse("1 el honing (optioneel)"),
            item(Some(1.0), "el", "honing")
        );
        assert_eq!(parse("Zout (naar smaak)"), item(None, "", "Zout"));
    }

    #[test]
    fn adds_up_equal_ingredients() {
        let recipe = |lines: &[&str]| Recipe {
            name: "x".into(),
            author: None,
            recipe_category: None,
            recipe_cuisine: None,
            date_created: None,
            date_modified: None,
            image: None,
            tool: Vec::new(),
            total_time: None,
            recipe_yield: None,
            suitable_for_diet: Vec::new(),
            recipe_ingredient: lines.iter().map(|s| s.to_string()).collect(),
            chapter: "diner".into(),
            file: "x".into(),
            minutes: None,
            sections: Vec::new(),
        };
        let a = recipe(&["600 g aardappelen", "1 ui", "Zout (naar smaak)"]);
        let b = recipe(&["1 kg aardappelen", "2 ui", "Zout (naar smaak)"]);
        assert_eq!(
            groceries(&[&a, &b]),
            vec!["1,6 kg aardappelen", "3 ui", "Zout (naar smaak)"]
        );
    }
}
