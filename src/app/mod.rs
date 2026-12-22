//! The app for the phone: Recept, Menu, Lijst and Archief, in the browser
//! and offline. `App::handle` answers a tap the way a web server would,
//! with a page or with where to go next; `wasm` connects it to the
//! browser, which keeps the lists in its storage. The recipes come with the
//! app as one JSON file.

pub mod html;
mod store;
#[cfg(feature = "app")]
mod wasm;

use crate::format::{capitalize, to_doc};
use crate::lang::DUTCH;
use crate::plan::{self, Random};
use crate::source::{self, Recipe, RecipeFile};
use anyhow::{Context, Result};
use html::{esc, page, url};
use std::collections::HashMap;
use std::fmt::Write;
use store::{Chosen, Item, Menu, Store};

/// A moment in the phone's local time.
pub struct LocalTime {
    /// 0 is Monday.
    pub weekday: usize,
    pub day: u32,
    /// 1 to 12.
    pub month: u32,
    pub hour: u32,
    pub minute: u32,
}

/// The phone's clock, and the dice for Menu and "Ander recept".
pub trait Clock {
    /// Seconds since 1970 (UTC).
    fn now(&self) -> i64;
    fn local(&self, seconds: i64) -> LocalTime;
    fn random(&self) -> u64;
}

/// The answer to a tap: a page to show, or where to go next.
pub struct Reply {
    pub title: String,
    /// The `<nav>` and `<main>` of the page.
    pub html: String,
    /// Go there instead, like a redirect.
    pub location: Option<String>,
    /// The lists changed, so the browser stores them again.
    pub changed: bool,
}

enum Out {
    Page {
        title: String,
        tab: &'static str,
        body: String,
    },
    Go(String),
    NotFound(&'static str),
    /// Done, nothing to show: a tick.
    Nothing,
}

fn go(to: impl Into<String>) -> Out {
    Out::Go(to.into())
}

pub struct App {
    recipes: Vec<Recipe>,
    store: Store,
}

impl App {
    /// `recipes` is the JSON of the recipe files (`source::RecipeFile`),
    /// `lists` the stored lists, or empty.
    pub fn new(recipes: &str, lists: &str) -> Result<App> {
        let files: Vec<RecipeFile> =
            serde_json::from_str(recipes).context("reading the recipes")?;
        Ok(App {
            recipes: source::parse_all(&files)?,
            store: Store::from_json(lists)?,
        })
    }

    /// The lists as JSON, to store.
    pub fn lists(&self) -> String {
        self.store.to_json()
    }

    /// Answers a tap: `method` GET or POST on `target`, e.g.
    /// `/recept/hutspot?groep=diner`, with a form's fields in `form`
    /// (`a=1&b=2`).
    pub fn handle(&mut self, method: &str, target: &str, form: &str, clock: &dyn Clock) -> Reply {
        let before = self.store.to_json();
        let out = self.route(
            method.eq_ignore_ascii_case("POST"),
            target,
            &fields(form),
            clock,
        );
        let changed = self.store.to_json() != before;
        let reply = |title: &str, tab: &str, body: &str| Reply {
            title: title.to_string(),
            html: page(tab, body),
            location: None,
            changed,
        };
        match out {
            Out::Page { title, tab, body } => reply(&title, tab, &body),
            Out::Go(to) => Reply {
                title: String::new(),
                html: String::new(),
                location: Some(to),
                changed,
            },
            Out::NotFound(what) => reply(
                "Niet gevonden",
                "",
                &format!("<h1>Niet gevonden</h1><p>{}</p>", esc(what)),
            ),
            Out::Nothing => Reply {
                title: String::new(),
                html: String::new(),
                location: None,
                changed,
            },
        }
    }

    fn route(
        &mut self,
        post: bool,
        target: &str,
        form: &HashMap<String, String>,
        clock: &dyn Clock,
    ) -> Out {
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let q = fields(query);
        let group = q.get("groep").map(String::as_str).filter(|g| !g.is_empty());
        let parts: Vec<String> = path
            .split('/')
            .filter(|p| !p.is_empty())
            .map(decode)
            .collect();
        let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
        let number = |text: &str| text.parse::<u64>().ok();
        match (post, parts.as_slice()) {
            (false, [] | ["recept"]) => self.recipe_list(group, clock),
            (false, ["recept", file]) => self.show_recipe(file, group, q.contains_key("lijst")),
            (true, ["recept", file, "toevoegen"]) => self.add_recipe(file, group, clock),
            (true, ["recept", file, "weghalen"]) => self.take_off_recipe(file, group),
            (false, ["menu"]) => menu_form(),
            (true, ["menu"]) => self.add_random(form, clock),
            (false, ["lijst"]) => self.show_list(),
            (true, ["lijst", "opslaan"]) => {
                self.store.save_current();
                go("/lijst")
            }
            (true, ["lijst", "reset"]) => self.reset_list(),
            (false, ["lijst", id]) => match number(id) {
                Some(id) => self.open_list(id),
                None => Out::NotFound("Deze lijst bestaat niet (meer)."),
            },
            (true, ["lijst", id, "vink"]) => match number(id) {
                Some(id) => self.tick(id, form),
                None => Out::Nothing,
            },
            (true, ["lijst", id, "ander", index]) => match (number(id), number(index)) {
                (Some(id), Some(index)) => self.swap_recipe(id, index as usize, clock),
                _ => go("/lijst"),
            },
            (true, ["lijst", id, "weg", index]) => match (number(id), number(index)) {
                (Some(id), Some(index)) => self.remove_recipe(id, index as usize),
                _ => go("/lijst"),
            },
            (false, ["archief"]) => self.archive(clock),
            (true, ["archief", "alles-verwijderen"]) => {
                self.store.delete_saved();
                go("/archief")
            }
            (true, ["archief", id, "verwijder"]) => {
                if let Some(id) = number(id) {
                    self.store.delete(Some(id));
                }
                go("/archief")
            }
            _ => Out::NotFound("Deze pagina bestaat niet."),
        }
    }
}

/// The fields of a query or form, `a=1&b=hallo+daar`.
fn fields(text: &str) -> HashMap<String, String> {
    text.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}

/// Undoes `html::url` and a form's `+` for a space.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' => match text
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                Some(b) => {
                    out.push(b);
                    i += 2;
                }
                None => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// "zondag 20 december, 14:05"
fn when(seconds: i64, clock: &dyn Clock) -> String {
    const DAYS: [&str; 7] = [
        "maandag",
        "dinsdag",
        "woensdag",
        "donderdag",
        "vrijdag",
        "zaterdag",
        "zondag",
    ];
    let t = clock.local(seconds);
    format!(
        "{} {} {}, {:02}:{:02}",
        DAYS[t.weekday % 7],
        t.day,
        DUTCH.months[(t.month as usize + 11) % 12],
        t.hour,
        t.minute
    )
}

fn this_month(clock: &dyn Clock) -> u32 {
    clock.local(clock.now()).month
}

// ---- Recept ----

fn choices(recipes: &[&Recipe], month: u32) -> Vec<html::Choice> {
    let mut out: Vec<html::Choice> = recipes
        .iter()
        .map(|r| html::Choice {
            file: r.file.clone(),
            name: capitalize(&r.name),
            in_season: r.in_season(month),
        })
        .collect();
    out.sort_by_key(|c| c.name.to_lowercase());
    out
}

/// A recipe as it is kept on a list; `group` is where "Ander" picks from.
fn chosen(r: &Recipe, group: String) -> Chosen {
    Chosen {
        file: r.file.clone(),
        name: capitalize(&r.name),
        place: plan::place(r),
        group,
    }
}

/// The groups Menu picks random recipes from, in this order: a chapter or
/// a subheading.
const MENU_GROUPS: &[&str] = &["diner", "cocktails", "smoothies"];

/// What the die picks a new recipe from: the Menu group the recipe is in
/// (all diners, all cocktails or all smoothies), otherwise its chapter. Not
/// a subheading such as "pasta", which may hold only one other recipe.
fn reroll_group(r: &Recipe) -> String {
    MENU_GROUPS
        .iter()
        .find(|g| r.chapter == **g || r.recipe_category.as_deref() == Some(**g))
        .map_or_else(|| r.chapter.clone(), |g| (*g).to_string())
}

/// Back to a recipe, in the list it was opened from.
fn recipe_page(file: &str, group: Option<&str>) -> Out {
    let mut to = format!("/recept/{}", url(file));
    if let Some(g) = group {
        let _ = write!(to, "?groep={}", url(g));
    }
    go(to)
}

/// Menu: a number of random recipes in season per group, added to the list.
fn menu_form() -> Out {
    let mut rows = String::new();
    for g in MENU_GROUPS {
        let name = if *g == "diner" {
            DUTCH.chapter_title(g)
        } else {
            capitalize(g)
        };
        let _ = write!(
            rows,
            "<tr><td>{}</td><td class=\"getal\"><div class=\"stapper\">\
<button type=\"button\" class=\"knop\" data-stap=\"-1\" data-veld=\"{g}\">−</button>\
<input id=\"{g}\" name=\"{g}\" type=\"number\" inputmode=\"numeric\" min=\"0\" max=\"99\" value=\"0\">\
<button type=\"button\" class=\"knop\" data-stap=\"1\" data-veld=\"{g}\">+</button></div></td></tr>",
            esc(&name)
        );
    }
    let body = format!(
        "<form method=\"post\" action=\"/menu\" id=\"menu-form\"><table class=\"aantal\">{rows}</table></form>\
<div class=\"knoppen helft menuknoppen\"><button type=\"button\" class=\"knop\" id=\"menu-reset\">Reset</button>\
<button class=\"knop\" form=\"menu-form\">Toevoegen</button></div>{}",
        html::STEPPERS
    );
    Out::Page {
        title: "Menu".into(),
        tab: "Menu",
        body,
    }
}

impl App {
    fn recipe(&self, file: &str) -> Option<&Recipe> {
        self.recipes.iter().find(|r| r.file == file)
    }

    /// All recipes, a chapter or a subheading, as a list to pick from. All
    /// recipes are split by chapter, a chapter by its subheadings.
    fn recipe_list(&self, group: Option<&str>, clock: &dyn Clock) -> Out {
        let recipes = &self.recipes;
        let (chapters, subheadings) = plan::groups(recipes);
        let month = this_month(clock);
        let in_chapter =
            |c: &str| -> Vec<&Recipe> { recipes.iter().filter(|r| r.chapter == c).collect() };
        let sections: Vec<(Option<String>, Vec<html::Choice>)> = match group {
            None => chapters
                .iter()
                .map(|c| (Some(DUTCH.chapter_title(c)), choices(&in_chapter(c), month)))
                .collect(),
            Some(g) if chapters.iter().any(|c| c == g) => {
                let mut out = Vec::new();
                let all = in_chapter(g);
                let plain: Vec<&Recipe> = all
                    .iter()
                    .copied()
                    .filter(|r| r.recipe_category.as_deref().is_none_or(|c| c == g))
                    .collect();
                if !plain.is_empty() {
                    out.push((None, choices(&plain, month)));
                }
                for sub in &subheadings {
                    let list: Vec<&Recipe> = all
                        .iter()
                        .copied()
                        .filter(|r| r.recipe_category.as_deref() == Some(sub))
                        .collect();
                    if !list.is_empty() {
                        out.push((Some(capitalize(sub)), choices(&list, month)));
                    }
                }
                out
            }
            Some(g) => vec![(None, choices(&plan::in_group(recipes, g), month))],
        };
        if sections.iter().all(|(_, c)| c.is_empty()) {
            return Out::NotFound("Geen recepten in deze groep.");
        }
        let query = group.map_or(String::new(), |g| format!("?groep={}", url(g)));
        Out::Page {
            title: "Recepten".into(),
            tab: "Recept",
            body: format!(
                "{}{}",
                html::group_select(&chapters, &subheadings, group),
                html::recipe_list(&sections, &query)
            ),
        }
    }

    /// One recipe, with "Terug" to where it was opened from and "Toevoegen"
    /// to put it on the shopping list.
    fn show_recipe(&mut self, file: &str, group: Option<&str>, from_list: bool) -> Out {
        let on_list = self.store.current_mut().is_some_and(|m| m.has(file));
        let Some(r) = self.recipe(file) else {
            return Out::NotFound("Dit recept bestaat niet (meer).");
        };
        let back = match (from_list, group) {
            (true, _) => "/lijst".to_string(),
            (false, Some(g)) => format!("/recept?groep={}", url(g)),
            (false, None) => "/recept".to_string(),
        };
        let mut toggle = format!(
            "/recept/{}/{}",
            url(&r.file),
            if on_list { "weghalen" } else { "toevoegen" }
        );
        if let Some(g) = group {
            let _ = write!(toggle, "?groep={}", url(g));
        }
        Out::Page {
            title: capitalize(&r.name),
            tab: "Recept",
            body: html::recipe(&to_doc(r, &DUTCH), &back, &toggle, on_list),
        }
    }

    /// "Toevoegen" on a recipe: back to the recipe, which now says it is on
    /// the list.
    fn add_recipe(&mut self, file: &str, group: Option<&str>, clock: &dyn Clock) -> Out {
        let Some(r) = self.recipe(file) else {
            return Out::NotFound("Dit recept bestaat niet (meer).");
        };
        let new = vec![chosen(r, reroll_group(r))];
        self.add_to_list(new, clock);
        recipe_page(file, group)
    }

    /// "Op de lijst" tapped again: the recipe comes off the current list,
    /// and what is already ticked stays ticked.
    fn take_off_recipe(&mut self, file: &str, group: Option<&str>) -> Out {
        let recipes = &self.recipes;
        if let Some(list) = self.store.current_mut()
            && let Some(index) = list.recipes.iter().position(|c| c.file == file)
        {
            list.recipes.remove(index);
            let (items, cupboard) = shopping(recipes, &list.recipes);
            list.relist(items, cupboard, true);
        }
        recipe_page(file, group)
    }

    // ---- Menu and Lijst ----

    /// Adds recipes to the current list, or to a new one if there is none,
    /// and makes the shopping list again.
    fn add_to_list(&mut self, new: Vec<Chosen>, clock: &dyn Clock) {
        if self.store.current_mut().is_none() {
            let id = self.store.next_id();
            self.store.menus.push(Menu {
                id,
                made: clock.now(),
                recipes: Vec::new(),
                items: Vec::new(),
                cupboard: Vec::new(),
                saved: false,
                source: None,
            });
            self.store.current = Some(id);
        }
        let recipes = &self.recipes;
        let list = self.store.current_mut().expect("made above");
        for c in new {
            if !list.has(&c.file) {
                list.recipes.push(c);
            }
        }
        let (items, cupboard) = shopping(recipes, &list.recipes);
        list.relist(items, cupboard, false);
    }

    /// Adds the asked number of random recipes per group, skipping recipes
    /// already on the list. A group with nothing in season is skipped.
    fn add_random(&mut self, form: &HashMap<String, String>, clock: &dyn Clock) -> Out {
        let wishes: Vec<(String, usize)> = MENU_GROUPS
            .iter()
            .filter_map(|g| {
                let n: usize = form.get(*g)?.trim().parse().ok()?;
                (n > 0).then(|| (g.to_string(), n.min(99)))
            })
            .collect();
        if wishes.is_empty() {
            return go("/menu");
        }
        let recipes = &self.recipes;
        let mut avoid: Vec<&Recipe> = self
            .store
            .current_mut()
            .map(|m| listed(recipes, m))
            .unwrap_or_default();
        let mut new = Vec::new();
        let mut rng = Random(clock.random());
        let month = this_month(clock);
        for wish in wishes {
            if let Ok((picks, _)) = plan::pick(recipes, &[wish], &avoid, month, &mut rng) {
                for p in picks {
                    avoid.push(p.recipe);
                    new.push(chosen(p.recipe, p.group.clone()));
                }
            }
        }
        self.add_to_list(new, clock);
        go("/lijst")
    }

    /// Lijst: the recipes on the current list and the shopping list.
    fn show_list(&mut self) -> Out {
        let list = self.store.current_mut().cloned();
        // An empty list shows only a short text, at the same height as on
        // an empty Archief.
        let Some(m) = list.filter(|m| !m.recipes.is_empty()) else {
            return Out::Page {
                title: "Lijst".into(),
                tab: "Lijst",
                body:
                    "<p class=\"leeg\">De lijst is leeg. Voeg recepten toe via Recept of Menu.</p>"
                        .into(),
            };
        };
        let mut body = format!(
            "<div class=\"knoppen helft lijstknoppen\">\
<form method=\"post\" action=\"/lijst/reset\" onsubmit=\"return confirm('{ask}')\">\
<button class=\"knop\">Verwijderen</button></form>\
<div><button type=\"button\" class=\"knop\" id=\"kopieren\">Kopiëren</button></div>\
<form method=\"post\" action=\"/lijst/opslaan\"><button class=\"knop\">Opslaan</button></form></div>",
            ask = if m.source.is_some() {
                "Deze lijst verwijderen? De opgeslagen versie in Archief blijft."
            } else {
                "Deze lijst verwijderen?"
            }
        );
        let id = m.id;
        body.push_str("<ul class=\"recepten\">");
        for (i, c) in m.recipes.iter().enumerate() {
            let _ = write!(
                body,
                "<li><span><a href=\"/recept/{}?lijst=1\">{}</a> <span class=\"meta\">{}</span></span>\
<span class=\"acties\"><form class=\"rij\" method=\"post\" action=\"/lijst/{id}/ander/{i}\"><button class=\"knop klein icoon\" aria-label=\"Ander recept\" title=\"Ander recept\">{}</button></form>\
<form class=\"rij\" method=\"post\" action=\"/lijst/{id}/weg/{i}\"><button class=\"knop klein prullenbak\" aria-label=\"Van de lijst halen\">{}</button></form></span></li>",
                url(&c.file),
                esc(&c.name),
                esc(&c.place),
                html::REROLL,
                html::BIN
            );
        }
        body.push_str("</ul>");
        // How far along, right after the heading; kept up to date by the
        // ticks.
        let _ = write!(
            body,
            "<h2>Boodschappen <span class=\"meta\" id=\"teller\">{} van {} afgevinkt</span></h2>",
            m.ticked(),
            m.total()
        );
        let lines = |key: &str, items: &[Item]| {
            let mut out = String::from("<ul class=\"lijst\">");
            for (i, item) in items.iter().enumerate() {
                let done = if item.done { " class=\"af\"" } else { "" };
                let _ = write!(
                    out,
                    "<li data-k=\"{key}{i}\"{done}><span class=\"vak\"></span><span>{}</span></li>",
                    esc(&item.text)
                );
            }
            out.push_str("</ul>");
            out
        };
        body.push_str(&lines("b", &m.items));
        if !m.cupboard.is_empty() {
            body.push_str("<h2>Naar smaak, uit de voorraad</h2>");
            body.push_str(&lines("v", &m.cupboard));
        }
        body.push_str(&html::tick_script(id));
        body.push_str(html::SHARE);
        body.push_str(html::STAY_AWAKE);
        Out::Page {
            title: "Lijst".into(),
            tab: "Lijst",
            body,
        }
    }

    /// "Verwijderen": the current list is thrown away. A copy opened from
    /// Archief goes; the saved list stays.
    fn reset_list(&mut self) -> Out {
        if let Some(id) = self.store.current {
            self.store.delete(Some(id));
        }
        self.store.current = None;
        go("/lijst")
    }

    /// Opens a list from Archief: a copy of it becomes the current list.
    fn open_list(&mut self, id: u64) -> Out {
        if self.store.open_copy(id).is_none() {
            return Out::NotFound("Deze lijst bestaat niet (meer).");
        }
        go("/lijst")
    }

    /// A tick on the shopping list: `k` is the item (`b3`, `v0`), `af` 1
    /// for ticked.
    fn tick(&mut self, id: u64, form: &HashMap<String, String>) -> Out {
        if let (Some(list), Some(key)) = (self.store.get_mut(id), form.get("k"))
            && let Some(item) = list.item_mut(key)
        {
            item.done = form.get("af").is_some_and(|v| v == "1");
        }
        Out::Nothing
    }

    /// Swaps one recipe for another in season from the same group.
    fn swap_recipe(&mut self, id: u64, index: usize, clock: &dyn Clock) -> Out {
        let recipes = &self.recipes;
        let month = this_month(clock);
        let Some(list) = self.store.get_mut(id) else {
            return Out::NotFound("Deze lijst bestaat niet (meer).");
        };
        if index >= list.recipes.len() {
            return go("/lijst");
        }
        let avoid = listed(recipes, list);
        let group = recipes
            .iter()
            .find(|r| r.file == list.recipes[index].file)
            .map_or_else(|| list.recipes[index].group.clone(), reroll_group);
        let wish = [(group, 1)];
        if let Ok((picks, _)) =
            plan::pick(recipes, &wish, &avoid, month, &mut Random(clock.random()))
            && let Some(p) = picks.first()
        {
            list.recipes[index] = chosen(p.recipe, p.group.clone());
            let (items, cupboard) = shopping(recipes, &list.recipes);
            list.relist(items, cupboard, false);
        }
        go("/lijst")
    }

    /// Takes one recipe off the list; what is already ticked stays ticked.
    fn remove_recipe(&mut self, id: u64, index: usize) -> Out {
        let recipes = &self.recipes;
        let Some(list) = self.store.get_mut(id) else {
            return Out::NotFound("Deze lijst bestaat niet (meer).");
        };
        if index < list.recipes.len() {
            list.recipes.remove(index);
            let (items, cupboard) = shopping(recipes, &list.recipes);
            list.relist(items, cupboard, true);
        }
        go("/lijst")
    }

    // ---- Archief ----

    fn archive(&self, clock: &dyn Clock) -> Out {
        let store = &self.store;
        // Only saved lists; one whose recipes were all taken off is not
        // shown.
        let lists: Vec<&Menu> = store
            .menus
            .iter()
            .rev()
            .filter(|m| m.saved && !m.recipes.is_empty())
            .collect();
        if lists.is_empty() {
            return Out::Page {
                title: "Archief".into(),
                tab: "Archief",
                body: "<p class=\"leeg\">Het archief is leeg. Lijsten komen hier met Opslaan.</p>"
                    .into(),
            };
        }
        let mut body = String::from(
            "<div class=\"knoppen helft lijstknoppen\"><span></span><form method=\"post\" action=\"/archief/alles-verwijderen\" \
onsubmit=\"return confirm('Wil je echt alle opgeslagen lijsten verwijderen?')\">\
<button class=\"knop\">Alles verwijderen</button></form></div>",
        );
        body.push_str("<div class=\"archief\">");
        let open = store
            .current
            .and_then(|c| store.get(c))
            .and_then(|c| c.source);
        for m in lists {
            let names: Vec<&str> = m.recipes.iter().map(|c| c.name.as_str()).collect();
            let now = if open == Some(m.id) {
                " · geopend op Lijst"
            } else {
                ""
            };
            let _ = write!(
                body,
                "<div class=\"rij\"><a href=\"/lijst/{id}\"><b>{}</b><div>{}</div><div class=\"meta\">{} van {} afgevinkt{now}</div></a>\
<form method=\"post\" action=\"/archief/{id}/verwijder\" onsubmit=\"return confirm('Wil je deze lijst echt verwijderen?')\">\
<button class=\"knop prullenbak\" aria-label=\"Verwijderen\">{}</button></form></div>",
                esc(&when(m.made, clock)),
                esc(&names.join(", ")),
                m.ticked(),
                m.total(),
                html::BIN,
                id = m.id,
            );
        }
        body.push_str("</div>");
        Out::Page {
            title: "Archief".into(),
            tab: "Archief",
            body,
        }
    }
}

/// The recipes that are on `list`.
fn listed<'a>(recipes: &'a [Recipe], list: &Menu) -> Vec<&'a Recipe> {
    recipes.iter().filter(|r| list.has(&r.file)).collect()
}

/// The shopping list of `chosen`, freshly made from the recipes.
fn shopping(recipes: &[Recipe], chosen: &[Chosen]) -> (Vec<Item>, Vec<Item>) {
    let found: Vec<&Recipe> = chosen
        .iter()
        .filter_map(|c| recipes.iter().find(|r| r.file == c.file))
        .collect();
    let (buy, cupboard) = plan::groceries(&found);
    let items = |lines: Vec<String>| {
        lines
            .into_iter()
            .map(|text| Item { text, done: false })
            .collect()
    };
    (items(buy), items(cupboard))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed clock: 22 December 2026, 12:00 UTC, and fixed dice.
    struct Fixed;

    impl Clock for Fixed {
        fn now(&self) -> i64 {
            1_797_940_800
        }
        fn local(&self, _: i64) -> LocalTime {
            LocalTime {
                weekday: 1,
                day: 22,
                month: 12,
                hour: 12,
                minute: 0,
            }
        }
        fn random(&self) -> u64 {
            7
        }
    }

    fn app() -> App {
        let files = source::read_files(std::path::Path::new("recepten")).unwrap();
        App::new(&serde_json::to_string(&files).unwrap(), "").unwrap()
    }

    /// Follows redirects, like `app.js`.
    fn tap(app: &mut App, method: &str, target: &str, form: &str) -> Reply {
        let mut reply = app.handle(method, target, form, &Fixed);
        let changed = reply.changed;
        while let Some(to) = reply.location.take() {
            reply = app.handle("GET", &to, "", &Fixed);
        }
        reply.changed |= changed;
        reply
    }

    #[test]
    fn a_list_from_archief_changes_only_with_opslaan() {
        let mut app = app();
        assert!(
            tap(&mut app, "GET", "/recept/hutspot", "")
                .html
                .contains("Toevoegen")
        );
        let added = tap(&mut app, "POST", "/recept/hutspot/toevoegen", "");
        assert!(added.changed && added.html.contains("Op de lijst"));
        let list = tap(&mut app, "GET", "/lijst", "");
        assert!(list.html.contains("Hutspot") && list.html.contains("0 van "));
        let id = app.store.current.unwrap();
        tap(&mut app, "POST", &format!("/lijst/{id}/vink"), "k=b0&af=1");
        tap(&mut app, "POST", "/lijst/opslaan", "");
        assert!(tap(&mut app, "GET", "/archief", "").html.contains("1 van "));
        // A copy: ticking it leaves Archief as it was.
        let copy = tap(&mut app, "GET", &format!("/lijst/{id}"), "");
        assert!(copy.html.contains("1 van "));
        let copy_id = app.store.current.unwrap();
        assert_ne!(copy_id, id);
        tap(
            &mut app,
            "POST",
            &format!("/lijst/{copy_id}/vink"),
            "k=b1&af=1",
        );
        assert!(tap(&mut app, "GET", "/archief", "").html.contains("1 van "));
        // Opslaan writes it back, without a second list.
        tap(&mut app, "POST", "/lijst/opslaan", "");
        let archief = tap(&mut app, "GET", "/archief", "").html;
        assert!(archief.contains("2 van ") && archief.matches("class=\"rij\"").count() == 1);
        // And the lists survive being stored and read again.
        let again = App::new(
            &serde_json::to_string(&source::read_files(std::path::Path::new("recepten")).unwrap())
                .unwrap(),
            &app.lists(),
        )
        .unwrap();
        assert_eq!(again.lists(), app.lists());
    }

    #[test]
    fn menu_adds_random_recipes_in_season() {
        let mut app = app();
        let list = tap(&mut app, "POST", "/menu", "diner=2&cocktails=1");
        assert_eq!(list.html.matches("aria-label=\"Ander recept\"").count(), 3);
        assert!(
            tap(&mut app, "GET", "/nergens", "")
                .html
                .contains("Niet gevonden")
        );
    }

    #[test]
    fn decodes_forms() {
        let f = fields("groep=dressings-dips&naam=pasta+pesto&x=%C3%A9");
        assert_eq!(f["naam"], "pasta pesto");
        assert_eq!(f["x"], "é");
        assert_eq!(decode("100%"), "100%");
    }
}
