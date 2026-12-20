//! A meal plan: random recipes from chosen chapters or subheadings, with one combined
//! grocery list. Ingredients with the same product add up: equal units
//! into one total, other units after a plus, as in "uien: 500 g + 3".

use crate::format::capitalize;
use crate::ingredient::{self, Amount, Ingredient};
use crate::source::Recipe;
use anyhow::{Result, bail};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Units that add up into another unit, with the factor (1 kg = 1000 g).
const SCALED: &[(&str, &str, f64)] = &[
    ("kg", "g", 1000.0),
    ("l", "ml", 1000.0),
    ("dl", "ml", 100.0),
    ("cl", "ml", 10.0),
];

/// An amount the Dutch way: "1,5", "250", "1/2" for a half.
fn number(value: f64) -> String {
    if (value - value.round()).abs() < 0.01 {
        return format!("{}", value.round());
    }
    for (part, text) in [(0.25, "1/4"), (0.5, "1/2"), (0.75, "3/4")] {
        if (value - part).abs() < 0.01 {
            return text.to_string();
        }
    }
    format!("{value:.2}")
        .trim_end_matches('0')
        .replace('.', ",")
}

/// Everything one product adds up to on the grocery list.
#[derive(Default)]
struct Total {
    /// Per unit in the singular ("" for a count): the total.
    units: BTreeMap<String, f64>,
    /// Comments such as "kruimig", in the order they come.
    notes: Vec<String>,
    /// Whether it is optional in every recipe.
    optional: bool,
    /// Whether it is only used to taste, without an amount, everywhere.
    to_taste: bool,
    /// Whether any recipe names it without an amount.
    loose: bool,
}

impl Total {
    fn add(&mut self, i: &Ingredient, first: bool) {
        if first {
            self.optional = true;
            self.to_taste = true;
        }
        self.optional &= i.optional();
        let amount = i.amount();
        self.to_taste &= amount.is_none() && i.has("naar smaak");
        match &amount {
            Some(a) => {
                let (unit, factor) = SCALED
                    .iter()
                    .find(|(u, _, _)| *u == a.unit)
                    .map_or((ingredient::singular_unit(&a.unit), 1.0), |(_, to, f)| {
                        (*to, *f)
                    });
                *self.units.entry(unit.to_string()).or_insert(0.0) += a.value * factor;
            }
            None => self.loose = true,
        }
        for note in i.opmerking.iter().flat_map(|o| o.split(", ")) {
            let note = note.trim();
            if !matches!(note, "optioneel" | "naar smaak") && !self.notes.iter().any(|n| n == note)
            {
                self.notes.push(note.to_string());
            }
        }
    }

    /// The amounts, counts last: "500 g + 3".
    fn amounts(&self) -> Vec<Amount> {
        let mut out: Vec<Amount> = self
            .units
            .iter()
            .map(|(unit, &value)| {
                let (value, unit) = match unit.as_str() {
                    "g" if value >= 1000.0 => (value / 1000.0, "kg".to_string()),
                    "ml" if value >= 1000.0 => (value / 1000.0, "l".to_string()),
                    _ => (value, ingredient::unit_for(unit, value)),
                };
                Amount {
                    value,
                    number: number(value),
                    unit,
                }
            })
            .collect();
        out.sort_by_key(|a| a.unit.is_empty());
        out
    }
}

/// The combined grocery list for `recipes`, and apart from it what is only
/// used to taste, such as salt and pepper, to check in the cupboard.
pub fn groceries(recipes: &[&Recipe]) -> (Vec<String>, Vec<String>) {
    let mut totals: BTreeMap<String, Total> = BTreeMap::new();
    for i in recipes.iter().flat_map(|r| &r.recipe_ingredient) {
        let key = i.product.trim().to_string();
        let first = !totals.contains_key(&key);
        totals.entry(key).or_default().add(i, first);
    }
    let (mut buy, mut cupboard) = (Vec::new(), Vec::new());
    for (product, total) in &totals {
        let amounts = total.amounts();
        // Plural if any amount reads plural, or there is none.
        let plural = amounts.is_empty()
            || total.loose
            || amounts.iter().any(|a| ingredient::reads_plural(Some(a)));
        let name = match ingredient::plural(product) {
            Some(p) if plural => p,
            _ => product.clone(),
        };
        let mut line = capitalize(&name);
        if !amounts.is_empty() {
            let parts: Vec<String> = amounts
                .iter()
                .map(|a| format!("{} {}", a.number, a.unit).trim().to_string())
                .collect();
            line = format!("{line}: {}", parts.join(" + "));
        }
        let mut notes = total.notes.clone();
        if total.optional {
            notes.push("optioneel".into());
        }
        if !notes.is_empty() {
            line = format!("{line} ({})", notes.join(", "));
        }
        if total.to_taste {
            cupboard.push(line);
        } else {
            buy.push(line);
        }
    }
    let by_name = |v: &mut Vec<String>| v.sort_by_key(|l| l.to_lowercase());
    by_name(&mut buy);
    by_name(&mut cupboard);
    (buy, cupboard)
}

/// The current month, 1 to 12, from the system clock (UTC).
pub fn this_month() -> u32 {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400) as i64;
    month_of(days)
}

/// The month of a day counted from 1970-01-01, by Howard Hinnant's
/// civil-from-days algorithm.
fn month_of(days: i64) -> u32 {
    let z = days + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    (if mp < 10 { mp + 3 } else { mp - 9 }) as u32
}

/// A small random number generator, seeded from the clock unless a seed is
/// given, so the same seed always gives the same plan.
pub struct Random(pub u64);

impl Random {
    /// Seeded from the clock.
    pub fn from_clock() -> Self {
        Random(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1),
        )
    }

    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
}

/// A chosen recipe and the chapter or subheading it was chosen from.
#[cfg_attr(not(feature = "web"), allow(dead_code))]
pub struct Pick<'a> {
    pub recipe: &'a Recipe,
    pub group: String,
}

/// Recipes in `group`: a chapter (folder) or a subheading (`categorie`).
pub fn in_group<'a>(recipes: &'a [Recipe], group: &str) -> Vec<&'a Recipe> {
    recipes
        .iter()
        .filter(|r| r.chapter == group || r.recipe_category.as_deref() == Some(group))
        .collect()
}

/// The chapters, in book order, and the subheadings, alphabetically.
pub fn groups(recipes: &[Recipe]) -> (Vec<String>, Vec<String>) {
    let chapters = crate::book::chapter_order(recipes);
    let mut subheadings: Vec<String> = recipes
        .iter()
        .filter_map(|r| r.recipe_category.clone())
        .filter(|c| !chapters.contains(c))
        .collect();
    subheadings.sort_unstable();
    subheadings.dedup();
    (chapters, subheadings)
}

/// Picks `count` random recipes per group that are in season in `month`,
/// never the same recipe twice and none of `avoid`. Also returns warnings
/// for groups with too few recipes in season.
pub fn pick<'a>(
    recipes: &'a [Recipe],
    wishes: &[(String, usize)],
    avoid: &[&Recipe],
    month: u32,
    rng: &mut Random,
) -> Result<(Vec<Pick<'a>>, Vec<String>)> {
    let month_name = crate::lang::DUTCH.months[month as usize - 1];
    let mut chosen: Vec<Pick> = Vec::new();
    let mut warnings = Vec::new();
    for (group, count) in wishes {
        let group = group.to_lowercase();
        let mut pool = in_group(recipes, &group);
        if pool.is_empty() {
            let (chapters, subheadings) = groups(recipes);
            bail!(
                "no recipes in chapter or subheading '{group}'; chapters: {}; subheadings: {}",
                chapters.join(", "),
                subheadings.join(", ")
            );
        }
        pool.retain(|r| {
            r.in_season(month)
                && !chosen.iter().any(|c| std::ptr::eq(c.recipe, *r))
                && !avoid.iter().any(|a| a.file == r.file)
        });
        if pool.is_empty() {
            bail!("no recipes in '{group}' are in season in {month_name}");
        }
        if *count > pool.len() {
            warnings.push(format!(
                "'{group}' has only {} recipe(s) in season in {month_name}; taking all of them",
                pool.len()
            ));
        }
        for _ in 0..(*count).min(pool.len()) {
            chosen.push(Pick {
                recipe: pool.remove(rng.below(pool.len())),
                group: group.clone(),
            });
        }
    }
    Ok((chosen, warnings))
}

/// The chapter and subheading of a recipe, e.g. "dranken, cocktails".
pub fn place(r: &Recipe) -> String {
    match r.recipe_category.as_deref() {
        Some(group) if group != r.chapter => format!("{}, {group}", r.chapter),
        _ => r.chapter.clone(),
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
    let seed = seed.unwrap_or_else(|| Random::from_clock().0);
    let month = this_month();
    let month_name = crate::lang::DUTCH.months[month as usize - 1];
    let mut pairs = Vec::new();
    for pair in wishes.chunks(2) {
        let Ok(count) = pair[1].parse::<usize>() else {
            bail!("'{}' is not a number of recipes", pair[1]);
        };
        pairs.push((pair[0].clone(), count));
    }
    let (picks, warnings) = pick(recipes, &pairs, &[], month, &mut Random(seed))?;
    for w in warnings {
        eprintln!("warning: {w}");
    }
    let chosen: Vec<&Recipe> = picks.iter().map(|p| p.recipe).collect();

    let mut out =
        format!("# Weekmenu\n\nRecepten van het seizoen in {month_name}.\n\n## Recepten\n\n");
    for r in &chosen {
        let _ = writeln!(out, "- {} ({})", capitalize(&r.name), place(r));
    }
    let (buy, cupboard) = groceries(&chosen);
    out.push_str("\n## Boodschappen\n\n");
    for line in buy {
        let _ = writeln!(out, "- [ ] {line}");
    }
    if !cupboard.is_empty() {
        out.push_str("\n## Naar smaak, uit de voorraad\n\n");
        for line in cupboard {
            let _ = writeln!(out, "- [ ] {line}");
        }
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

    fn recipe(ingredients: &[(&str, Option<&str>, Option<&str>)]) -> Recipe {
        Recipe {
            name: "x".into(),
            recipe_category: None,
            recipe_cuisine: None,
            date_created: None,
            date_modified: None,
            season: None,
            tool: Vec::new(),
            total_time: None,
            recipe_yield: None,
            suitable_for_diet: Vec::new(),
            recipe_ingredient: ingredients
                .iter()
                .map(|(p, h, o)| Ingredient {
                    product: p.to_string(),
                    hoeveelheid: h.map(Into::into),
                    bereiding: None,
                    opmerking: o.map(Into::into),
                })
                .collect(),
            chapter: "diner".into(),
            file: "x".into(),
            minutes: None,
            sections: Vec::new(),
        }
    }

    #[test]
    fn adds_up_equal_products() {
        let a = recipe(&[
            ("aardappel", Some("600 g"), Some("kruimig")),
            ("ui", Some("500 g"), None),
            ("knoflook", Some("1 teentje"), None),
            ("zout", None, Some("naar smaak")),
        ]);
        let b = recipe(&[
            ("aardappel", Some("1 kg"), None),
            ("ui", Some("1"), None),
            ("knoflook", Some("2 teentjes"), None),
            ("zout", None, Some("naar smaak")),
            ("bieslook", None, Some("optioneel")),
        ]);
        let (buy, cupboard) = groceries(&[&a, &b]);
        assert_eq!(
            buy,
            vec![
                "Aardappelen: 1,6 kg (kruimig)",
                "Bieslook (optioneel)",
                "Knoflook: 3 teentjes",
                "Uien: 500 g + 1",
            ]
        );
        assert_eq!(cupboard, vec!["Zout"]);
    }

    #[test]
    fn knows_the_month() {
        assert_eq!(month_of(0), 1); // 1970-01-01
        assert_eq!(month_of(20_807), 12); // 2026-12-20
        assert_eq!(month_of(20_513), 3); // 2026-03-01
    }

    #[test]
    fn checks_the_season() {
        let mut r = recipe(&[]);
        r.season = Some(crate::source::Season {
            van: "oktober".into(),
            tot: "maart".into(),
            months: (10, 3),
        });
        assert!(r.in_season(12) && r.in_season(1) && r.in_season(3));
        assert!(!r.in_season(7) && !r.in_season(4));
    }
}
