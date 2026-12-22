//! The web app, `serve`: the recipes on a phone. Four buttons on top:
//! Recept (look up a recipe and add it to the list), Menu (add random
//! dinners in season), Lijst (the recipes and the shopping list to tick
//! off) and Archief (lists saved with Opslaan). The recipes are read again on
//! every request, so edits show up at once; the lists are kept in the data
//! folder.

mod html;
mod store;

use crate::format::{capitalize, to_doc};
use crate::lang::DUTCH;
use crate::plan::{self, Random};
use crate::source::{self, Recipe};
use anyhow::{Context, Result};
use axum::body::Body;
use axum::extract::Request;
use axum::extract::{Form, Path as UrlPath, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Datelike, Local, TimeZone, Timelike};
use html::{esc, page, url};
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use store::{Chosen, Item, Menu, Store};
use tower::ServiceExt;

struct App {
    recipes: PathBuf,
    store: Mutex<Store>,
}

type Shared = State<Arc<App>>;

/// Starts the web app on `address`, e.g. `0.0.0.0:8080`.
pub fn serve(recipes: PathBuf, data: PathBuf, address: &str) -> Result<()> {
    source::load_dir(&recipes).context("reading the recipes")?;
    let app = Arc::new(App {
        recipes,
        store: Mutex::new(Store::open(&data)?),
    });
    let router = Router::new()
        .route("/", get(|| async { Redirect::to("/lijst") }))
        .route("/recept", get(recipe_list))
        .route("/recept/{file}", get(show_recipe))
        .route("/recept/{file}/toevoegen", post(add_recipe))
        .route("/recept/{file}/weghalen", post(take_off_recipe))
        .route("/menu", get(menu_form).post(add_random))
        .route("/lijst", get(show_list))
        .route("/lijst/opslaan", post(save_list))
        .route("/lijst/reset", post(reset_list))
        .route("/lijst/{id}", get(open_list))
        .route("/lijst/{id}/vink", post(tick))
        .route("/lijst/{id}/ander/{index}", post(swap_recipe))
        .route("/lijst/{id}/weg/{index}", post(remove_recipe))
        // Addresses of the earlier version, e.g. on a home screen.
        .route("/weekmenu", get(|| async { Redirect::to("/menu") }))
        .route(
            "/weekmenu/{id}",
            get(|UrlPath(id): UrlPath<u64>| async move { Redirect::to(&format!("/lijst/{id}")) }),
        )
        .route("/archief", get(history))
        .route("/archief/{id}/verwijder", post(delete_menu))
        .route("/archief/alles-verwijderen", post(delete_all))
        .route("/geschiedenis", get(|| async { Redirect::to("/archief") }))
        .route("/manifest.webmanifest", get(manifest))
        .route("/icoon.svg", get(icon_svg))
        .route("/icoon.png", get(icon_png))
        .route("/wakker.mp4", get(video))
        .with_state(app)
        .layer(middleware::from_fn(in_place));
    let _ = ROUTES.set(router.clone());
    tokio::runtime::Runtime::new()?.block_on(async {
        let listener = tokio::net::TcpListener::bind(address)
            .await
            .with_context(|| format!("listening on {address}"))?;
        println!("Kookboek draait op http://{address}");
        axum::serve(listener, router)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await?;
        Ok(())
    })
}

/// The routes, for `in_place` to load a page from inside a request.
static ROUTES: OnceLock<Router> = OnceLock::new();

/// The header the page's script sends: it wants the next page straight
/// away instead of a redirect, and swaps it in without reloading.
const IN_PLACE: &str = "x-kookboek";

/// For a button pressed in the app, answers with the page the button leads
/// to instead of a redirect, so it takes one round trip over the network
/// instead of two. `x-locatie` says which page it is.
async fn in_place(request: Request, next: Next) -> Response {
    let wanted = request.headers().contains_key(IN_PLACE);
    let response = next.run(request).await;
    if !wanted || !response.status().is_redirection() {
        return response;
    }
    let (Some(to), Some(routes)) = (
        response
            .headers()
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(String::from),
        ROUTES.get(),
    ) else {
        return response;
    };
    let Ok(get) = Request::builder()
        .uri(&to)
        .header(IN_PLACE, "1")
        .body(Body::empty())
    else {
        return response;
    };
    match routes.clone().oneshot(get).await {
        Ok(mut page) => {
            if let Ok(value) = HeaderValue::from_str(&to) {
                page.headers_mut().insert("x-locatie", value);
            }
            page
        }
        Err(never) => match never {},
    }
}

/// An error page, so a problem shows on the phone instead of a blank page.
struct Problem(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for Problem {
    fn from(e: E) -> Self {
        Problem(e.into())
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let body = format!(
            "<h1>Er ging iets mis</h1><div class=\"fout\">{}</div>",
            esc(&format!("{:#}", self.0))
        );
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Html(page("Fout", "", &body)),
        )
            .into_response()
    }
}

type Page = Result<Response, Problem>;

fn not_found(what: &str) -> Response {
    let body = format!("<h1>Niet gevonden</h1><p>{}</p>", esc(what));
    (
        StatusCode::NOT_FOUND,
        Html(page("Niet gevonden", "", &body)),
    )
        .into_response()
}

fn this_month() -> u32 {
    Local::now().month()
}

/// "zondag 20 december, 14:05"
fn when(seconds: i64) -> String {
    const DAYS: [&str; 7] = [
        "maandag",
        "dinsdag",
        "woensdag",
        "donderdag",
        "vrijdag",
        "zaterdag",
        "zondag",
    ];
    match Local.timestamp_opt(seconds, 0).single() {
        Some(t) => format!(
            "{} {} {}, {:02}:{:02}",
            DAYS[t.weekday().num_days_from_monday() as usize],
            t.day(),
            DUTCH.months[t.month0() as usize],
            t.hour(),
            t.minute()
        ),
        None => String::new(),
    }
}

impl App {
    fn recipes(&self) -> Result<Vec<Recipe>> {
        source::load_dir(&self.recipes)
    }

    fn store(&self) -> std::sync::MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }
}

// ---- Recept ----

#[derive(Deserialize)]
struct RecipeQuery {
    /// The chapter or subheading whose list the recipe was opened from.
    groep: Option<String>,
    /// Set when the recipe was opened from the list, for "Terug".
    lijst: Option<u8>,
}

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

/// All recipes, a chapter or a subheading, as a list to pick from. All
/// recipes are split by chapter, a chapter by its subheadings.
async fn recipe_list(State(app): Shared, Query(q): Query<RecipeQuery>) -> Page {
    let recipes = app.recipes()?;
    let (chapters, subheadings) = plan::groups(&recipes);
    let month = this_month();
    let group = q.groep.as_deref().filter(|g| !g.is_empty());
    fn in_chapter<'a>(recipes: &'a [Recipe], c: &'a str) -> impl Iterator<Item = &'a Recipe> {
        recipes.iter().filter(move |r| r.chapter == c)
    }
    let sections: Vec<(Option<String>, Vec<html::Choice>)> = match group {
        None => chapters
            .iter()
            .map(|c| {
                let list: Vec<&Recipe> = in_chapter(&recipes, c).collect();
                (Some(DUTCH.chapter_title(c)), choices(&list, month))
            })
            .collect(),
        Some(g) if chapters.iter().any(|c| c == g) => {
            let mut out = Vec::new();
            let plain: Vec<&Recipe> = in_chapter(&recipes, g)
                .filter(|r| r.recipe_category.as_deref().is_none_or(|c| c == g))
                .collect();
            if !plain.is_empty() {
                out.push((None, choices(&plain, month)));
            }
            for sub in &subheadings {
                let list: Vec<&Recipe> = in_chapter(&recipes, g)
                    .filter(|r| r.recipe_category.as_deref() == Some(sub))
                    .collect();
                if !list.is_empty() {
                    out.push((Some(capitalize(sub)), choices(&list, month)));
                }
            }
            out
        }
        Some(g) => vec![(None, choices(&plan::in_group(&recipes, g), month))],
    };
    if sections.iter().all(|(_, c)| c.is_empty()) {
        return Ok(not_found("Geen recepten in deze groep."));
    }
    let query = group.map_or(String::new(), |g| format!("?groep={}", url(g)));
    let body = format!(
        "{}{}",
        html::group_select(&chapters, &subheadings, group),
        html::recipe_list(&sections, &query)
    );
    Ok(Html(page("Recepten", "Recept", &body)).into_response())
}

/// One recipe, with "Terug" to where it was opened from and "Toevoegen" to
/// put it on the shopping list.
async fn show_recipe(
    State(app): Shared,
    UrlPath(file): UrlPath<String>,
    Query(q): Query<RecipeQuery>,
) -> Page {
    let recipes = app.recipes()?;
    let Some(r) = recipes.iter().find(|r| r.file == file) else {
        return Ok(not_found("Dit recept bestaat niet (meer)."));
    };
    let group = q.groep.as_deref().filter(|g| !g.is_empty());
    let back = match (q.lijst, group) {
        (Some(_), _) => "/lijst".to_string(),
        (None, Some(g)) => format!("/recept?groep={}", url(g)),
        (None, None) => "/recept".to_string(),
    };
    let on_list = app.store().current_mut().is_some_and(|m| m.has(&r.file));
    let mut toggle = format!(
        "/recept/{}/{}",
        url(&r.file),
        if on_list { "weghalen" } else { "toevoegen" }
    );
    if let Some(g) = group {
        let _ = write!(toggle, "?groep={}", url(g));
    }
    let body = html::recipe(&to_doc(r, &DUTCH), &back, &toggle, on_list);
    Ok(Html(page(&capitalize(&r.name), "Recept", &body)).into_response())
}

// ---- Lijst ----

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

/// A recipe as it is kept on a list; `group` is where "Ander" picks from.
fn chosen(r: &Recipe, group: String) -> Chosen {
    Chosen {
        file: r.file.clone(),
        name: capitalize(&r.name),
        place: plan::place(r),
        group,
    }
}

/// Adds recipes to the current list, or to a new one if there is none, and
/// makes the shopping list again.
fn add_to_list(store: &mut Store, recipes: &[Recipe], new: Vec<Chosen>) -> Result<()> {
    if store.current_mut().is_none() {
        let id = store.next_id();
        store.menus.push(Menu {
            id,
            made: Local::now().timestamp(),
            recipes: Vec::new(),
            items: Vec::new(),
            cupboard: Vec::new(),
            version: 0,
            saved: false,
        });
        store.current = Some(id);
    }
    let list = store.current_mut().expect("made above");
    for c in new {
        if !list.recipes.iter().any(|o| o.file == c.file) {
            list.recipes.push(c);
        }
    }
    let (items, cupboard) = shopping(recipes, &list.recipes);
    list.relist(items, cupboard, false);
    store.save()
}

/// "Toevoegen" on a recipe: back to the recipe, which now says it is on
/// the list.
async fn add_recipe(
    State(app): Shared,
    UrlPath(file): UrlPath<String>,
    Query(q): Query<RecipeQuery>,
) -> Page {
    let recipes = app.recipes()?;
    let Some(r) = recipes.iter().find(|r| r.file == file) else {
        return Ok(not_found("Dit recept bestaat niet (meer)."));
    };
    add_to_list(&mut app.store(), &recipes, vec![chosen(r, reroll_group(r))])?;
    let mut back = format!("/recept/{}", url(&file));
    if let Some(g) = q.groep.as_deref().filter(|g| !g.is_empty()) {
        let _ = write!(back, "?groep={}", url(g));
    }
    Ok(Redirect::to(&back).into_response())
}

/// "Op de lijst" tapped again: the recipe comes off the current list, and
/// what is already ticked stays ticked.
async fn take_off_recipe(
    State(app): Shared,
    UrlPath(file): UrlPath<String>,
    Query(q): Query<RecipeQuery>,
) -> Page {
    let recipes = app.recipes()?;
    let mut store = app.store();
    if let Some(list) = store.current_mut()
        && let Some(index) = list.recipes.iter().position(|c| c.file == file)
    {
        list.recipes.remove(index);
        let (items, cupboard) = shopping(&recipes, &list.recipes);
        list.relist(items, cupboard, true);
        store.save()?;
    }
    let mut back = format!("/recept/{}", url(&file));
    if let Some(g) = q.groep.as_deref().filter(|g| !g.is_empty()) {
        let _ = write!(back, "?groep={}", url(g));
    }
    Ok(Redirect::to(&back).into_response())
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

/// Menu: a number of random recipes in season per group, added to the list.
async fn menu_form() -> Page {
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
    Ok(Html(page("Menu", "Menu", &body)).into_response())
}

/// Adds the asked number of random recipes per group, skipping recipes
/// already on the list. A group with nothing in season is skipped.
async fn add_random(State(app): Shared, Form(form): Form<HashMap<String, String>>) -> Page {
    let wishes: Vec<(String, usize)> = MENU_GROUPS
        .iter()
        .filter_map(|g| {
            let n: usize = form.get(*g)?.trim().parse().ok()?;
            (n > 0).then(|| (g.to_string(), n.min(99)))
        })
        .collect();
    if wishes.is_empty() {
        return Ok(Redirect::to("/menu").into_response());
    }
    let recipes = app.recipes()?;
    let mut store = app.store();
    let mut avoid: Vec<&Recipe> = store
        .current_mut()
        .map(|m| listed(&recipes, m))
        .unwrap_or_default();
    let mut new = Vec::new();
    let mut rng = Random::from_clock();
    for wish in wishes {
        if let Ok((picks, _)) = plan::pick(&recipes, &[wish], &avoid, this_month(), &mut rng) {
            for p in picks {
                avoid.push(p.recipe);
                new.push(chosen(p.recipe, p.group.clone()));
            }
        }
    }
    add_to_list(&mut store, &recipes, new)?;
    Ok(Redirect::to("/lijst").into_response())
}

/// Lijst: the recipes on the current list and the shopping list.
async fn show_list(State(app): Shared) -> Page {
    let list = app.store().current_mut().cloned();
    // An empty list shows only a short text, at the same height as on an
    // empty Archief.
    let Some(m) = list.filter(|m| !m.recipes.is_empty()) else {
        let body = "<p class=\"leeg\">De lijst is leeg. Voeg recepten toe via Recept of Menu.</p>";
        return Ok(Html(page("Lijst", "Lijst", body)).into_response());
    };
    let mut body = format!(
        "<div class=\"knoppen helft lijstknoppen\">\
<form method=\"post\" action=\"/lijst/reset\" onsubmit=\"return confirm('{ask}')\">\
<button class=\"knop\">Verwijderen</button></form>\
<div><button type=\"button\" class=\"knop\" id=\"kopieren\">Kopiëren</button></div>\
<form method=\"post\" action=\"/lijst/opslaan\"><button class=\"knop\">Opslaan</button></form></div>",
        ask = if m.saved {
            "Deze lijst verwijderen? Hij staat daarna ook niet meer in Archief."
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
    // How far along, right after the heading; kept up to date by the ticks.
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
    body.push_str(&html::tick_script(id, m.version));
    body.push_str(html::SHARE);
    body.push_str(html::STAY_AWAKE);
    Ok(Html(page("Lijst", "Lijst", &body)).into_response())
}

/// "Opslaan": the list goes into Archief, to open again later, and the
/// next recipe starts a new list.
async fn save_list(State(app): Shared) -> Page {
    let mut store = app.store();
    // An empty list is not worth keeping.
    if let Some(id) = store
        .current
        .filter(|&c| store.get(c).is_some_and(|m| m.recipes.is_empty()))
    {
        store.delete(Some(id));
    }
    if let Some(m) = store.current_mut() {
        m.saved = true;
    }
    store.current = None;
    store.save()?;
    Ok(Redirect::to("/lijst").into_response())
}

/// "Verwijderen": the current list is deleted, also from Archief.
async fn reset_list(State(app): Shared) -> Page {
    let mut store = app.store();
    if let Some(id) = store.current {
        store.delete(Some(id));
    }
    store.current = None;
    store.save()?;
    Ok(Redirect::to("/lijst").into_response())
}

/// Opens an earlier list from the history as the current list.
async fn open_list(State(app): Shared, UrlPath(id): UrlPath<u64>) -> Page {
    let mut store = app.store();
    if store.get(id).is_none() {
        return Ok(not_found("Deze lijst bestaat niet (meer)."));
    }
    // A list that was not saved is not in Archief, so it could never be
    // opened again: it goes (Archief asks first).
    if let Some(old) = store.unsaved().filter(|&c| c != id) {
        store.delete(Some(old));
    }
    store.current = Some(id);
    store.save()?;
    Ok(Redirect::to("/lijst").into_response())
}

#[derive(Deserialize)]
struct Tick {
    k: String,
    af: bool,
    /// The list version the phone ticked on.
    v: u32,
}

async fn tick(State(app): Shared, UrlPath(id): UrlPath<u64>, Json(t): Json<Tick>) -> Response {
    let mut store = app.store();
    let Some(list) = store.get_mut(id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if list.version != t.v {
        // The list changed since; the phone drops this tick.
        return StatusCode::CONFLICT.into_response();
    }
    let Some(item) = list.item_mut(&t.k) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    item.done = t.af;
    match store.save() {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// Swaps one recipe for another in season from the same group.
async fn swap_recipe(State(app): Shared, UrlPath((id, index)): UrlPath<(u64, usize)>) -> Page {
    let recipes = app.recipes()?;
    let mut store = app.store();
    let Some(list) = store.get_mut(id) else {
        return Ok(not_found("Deze lijst bestaat niet (meer)."));
    };
    if index >= list.recipes.len() {
        return Ok(Redirect::to("/lijst").into_response());
    }
    let avoid = listed(&recipes, list);
    // Worked out again, so lists saved with a subheading also roll widely.
    let group = recipes
        .iter()
        .find(|r| r.file == list.recipes[index].file)
        .map_or_else(|| list.recipes[index].group.clone(), reroll_group);
    let wish = [(group, 1)];
    if let Ok((picks, _)) = plan::pick(
        &recipes,
        &wish,
        &avoid,
        this_month(),
        &mut Random::from_clock(),
    ) && let Some(p) = picks.first()
    {
        list.recipes[index] = chosen(p.recipe, p.group.clone());
        let (items, cupboard) = shopping(&recipes, &list.recipes);
        list.relist(items, cupboard, false);
        store.save()?;
    }
    Ok(Redirect::to("/lijst").into_response())
}

/// Takes one recipe off the list; what is already ticked stays ticked.
async fn remove_recipe(State(app): Shared, UrlPath((id, index)): UrlPath<(u64, usize)>) -> Page {
    let recipes = app.recipes()?;
    let mut store = app.store();
    let Some(list) = store.get_mut(id) else {
        return Ok(not_found("Deze lijst bestaat niet (meer)."));
    };
    if index < list.recipes.len() {
        list.recipes.remove(index);
        let (items, cupboard) = shopping(&recipes, &list.recipes);
        list.relist(items, cupboard, true);
        store.save()?;
    }
    Ok(Redirect::to("/lijst").into_response())
}

// ---- Archief ----

async fn history(State(app): Shared) -> Page {
    let store = app.store();
    // Only saved lists; one whose recipes were all taken off is not shown.
    let lists: Vec<&Menu> = store
        .menus
        .iter()
        .rev()
        .filter(|m| m.saved && !m.recipes.is_empty())
        .collect();
    if lists.is_empty() {
        let body = "<p class=\"leeg\">Het archief is leeg. Lijsten komen hier met Opslaan.</p>";
        return Ok(Html(page("Archief", "Archief", body)).into_response());
    }
    // Opening a saved list throws away a list that is not saved yet: ask.
    let open = if store
        .unsaved()
        .and_then(|c| store.get(c))
        .is_some_and(|m| !m.recipes.is_empty())
    {
        " onclick=\"return confirm('Je huidige lijst is nog niet opgeslagen en gaat verloren. Deze lijst openen?')\""
    } else {
        ""
    };
    let mut body = String::from(
        "<div class=\"knoppen helft lijstknoppen\"><span></span><form method=\"post\" action=\"/archief/alles-verwijderen\" \
onsubmit=\"return confirm('Wil je echt alle opgeslagen lijsten verwijderen?')\">\
<button class=\"knop\">Alles verwijderen</button></form></div>",
    );
    body.push_str("<div class=\"archief\">");
    for m in lists {
        let names: Vec<&str> = m.recipes.iter().map(|c| c.name.as_str()).collect();
        let now = if store.current == Some(m.id) {
            " · huidige lijst"
        } else {
            ""
        };
        let _ = write!(
            body,
            "<div class=\"rij\"><a href=\"/lijst/{id}\"{open}><b>{}</b><div>{}</div><div class=\"meta\">{} van {} afgevinkt{now}</div></a>\
<form method=\"post\" action=\"/archief/{id}/verwijder\" onsubmit=\"return confirm('Wil je deze lijst echt verwijderen?')\">\
<button class=\"knop prullenbak\" aria-label=\"Verwijderen\">{}</button></form></div>",
            esc(&when(m.made)),
            esc(&names.join(", ")),
            m.ticked(),
            m.total(),
            html::BIN,
            id = m.id,
        );
    }
    body.push_str("</div>");
    Ok(Html(page("Archief", "Archief", &body)).into_response())
}

async fn delete_menu(State(app): Shared, UrlPath(id): UrlPath<u64>) -> Page {
    let mut store = app.store();
    store.delete(Some(id));
    store.save()?;
    Ok(Redirect::to("/archief").into_response())
}

async fn delete_all(State(app): Shared) -> Page {
    let mut store = app.store();
    store.delete_saved();
    store.save()?;
    Ok(Redirect::to("/archief").into_response())
}

// ---- Files for the home screen ----

/// These files only change with a new release: the phone may keep them a
/// week instead of asking for them on every page.
const KEEP: &str = "public, max-age=604800";

async fn manifest() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/manifest+json"),
            (header::CACHE_CONTROL, KEEP),
        ],
        r##"{"name":"Kookboek","short_name":"Kookboek","start_url":"/lijst","display":"standalone","background_color":"#ffffff","theme_color":"#ffffff","icons":[{"src":"/icoon.svg","sizes":"any","type":"image/svg+xml"},{"src":"/icoon.png","sizes":"180x180","type":"image/png"}]}"##,
    )
}

async fn icon_svg() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, KEEP),
        ],
        include_str!("icoon.svg"),
    )
}

async fn icon_png() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, KEEP),
        ],
        include_bytes!("icoon.png").as_slice(),
    )
}

async fn video() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "video/mp4"),
            (header::CACHE_CONTROL, KEEP),
        ],
        include_bytes!("wakker.mp4").as_slice(),
    )
}
