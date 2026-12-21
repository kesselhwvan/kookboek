//! The web app, `serve`: the recipes on a phone. Three buttons on top:
//! Recept (a random recipe in season), Weekmenu (pick recipes and get one
//! shopping list to tick off) and Geschiedenis (earlier weekmenus). The
//! recipes are read again on every request, so edits show up at once; the
//! weekmenus are kept in the data folder.

mod html;
mod store;

use crate::format::{capitalize, to_doc};
use crate::lang::DUTCH;
use crate::plan::{self, Random};
use crate::source::{self, Recipe};
use anyhow::{Context, Result};
use axum::extract::{Form, Path as UrlPath, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Datelike, Local, TimeZone, Timelike};
use html::{esc, page, url};
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use store::{Chosen, Item, Menu, Store};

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
        .route("/", get(|| async { Redirect::to("/weekmenu") }))
        .route("/recept", get(recipe_list))
        .route("/recept/{file}", get(show_recipe))
        .route("/weekmenu", get(menu_form).post(make_menu))
        .route("/weekmenu/{id}", get(show_menu))
        .route("/weekmenu/{id}/vink", post(tick))
        .route("/weekmenu/{id}/opnieuw", post(redo_menu))
        .route("/weekmenu/{id}/ander/{index}", post(swap_recipe))
        .route("/geschiedenis", get(history))
        .route("/geschiedenis/{id}/verwijder", post(delete_menu))
        .route("/geschiedenis/alles-verwijderen", post(delete_all))
        .route("/manifest.webmanifest", get(manifest))
        .route("/icoon.svg", get(icon_svg))
        .route("/icoon.png", get(icon_png))
        .route("/wakker.mp4", get(video))
        .with_state(app);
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
    /// The weekmenu the recipe was opened from, for the "Terug" button.
    weekmenu: Option<u64>,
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

/// One recipe, with a "Terug" button to the list or weekmenu it came from.
async fn show_recipe(
    State(app): Shared,
    UrlPath(file): UrlPath<String>,
    Query(q): Query<RecipeQuery>,
) -> Page {
    let recipes = app.recipes()?;
    let Some(r) = recipes.iter().find(|r| r.file == file) else {
        return Ok(not_found("Dit recept bestaat niet (meer)."));
    };
    let back = match (q.weekmenu, q.groep.as_deref().filter(|g| !g.is_empty())) {
        (Some(id), _) => format!("/weekmenu/{id}"),
        (None, Some(g)) => format!("/recept?groep={}", url(g)),
        (None, None) => "/recept".to_string(),
    };
    let body = format!(
        "<div class=\"knoppen\"><a class=\"knop vol\" href=\"{}\">← Terug</a></div>{}",
        esc(&back),
        html::recipe(&to_doc(r, &DUTCH)),
    );
    Ok(Html(page(&capitalize(&r.name), "Recept", &body)).into_response())
}

// ---- Weekmenu ----

async fn menu_form(State(app): Shared) -> Page {
    let recipes = app.recipes()?;
    let (chapters, subheadings) = plan::groups(&recipes);
    let mut body = String::new();
    body.push_str("<h1>Nieuw weekmenu</h1><form method=\"post\" action=\"/weekmenu\"><table class=\"aantal\">");
    // Each subheading under its chapter, indented.
    let parent = |sub: &str| {
        recipes
            .iter()
            .find(|r| r.recipe_category.as_deref() == Some(sub))
            .map(|r| r.chapter.clone())
    };
    // A chapter and its subheadings form a block; every second block is grey.
    let mut rows: Vec<(&String, bool, bool)> = Vec::new();
    for (block, c) in chapters.iter().enumerate() {
        let grey = block % 2 == 1;
        rows.push((c, false, grey));
        for sub in subheadings.iter().filter(|s| parent(s).as_ref() == Some(c)) {
            rows.push((sub, true, grey));
        }
    }
    for (i, (g, sub, grey)) in rows.into_iter().enumerate() {
        let class = if sub { " class=\"sub\"" } else { "" };
        let row = if grey { " class=\"grijs\"" } else { "" };
        let _ = write!(
            body,
            "<tr{row}><td{class}>{name}</td><td class=\"getal\"><div class=\"stapper\">\
<button type=\"button\" class=\"knop\" data-stap=\"-1\" data-veld=\"g{i}\">−</button>\
<input id=\"g{i}\" name=\"{field}\" type=\"number\" inputmode=\"numeric\" min=\"0\" max=\"9\" value=\"0\">\
<button type=\"button\" class=\"knop\" data-stap=\"1\" data-veld=\"g{i}\">+</button></div></td></tr>",
            name = esc(&html::group_name(g, &chapters)),
            field = esc(g),
        );
    }
    body.push_str("</table><div class=\"onder\"><button class=\"knop vol\">Maak weekmenu</button></div></form>");
    body.push_str(html::STEPPERS);
    Ok(Html(page("Weekmenu", "Weekmenu", &body)).into_response())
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

fn chosen(picks: &[plan::Pick]) -> Vec<Chosen> {
    picks
        .iter()
        .map(|p| Chosen {
            file: p.recipe.file.clone(),
            name: capitalize(&p.recipe.name),
            place: plan::place(p.recipe),
            group: p.group.clone(),
        })
        .collect()
}

/// Picks recipes for `wishes` and stores them as menu `id`.
fn new_menu(recipes: &[Recipe], wishes: Vec<(String, usize)>, id: u64) -> Result<Menu> {
    let (picks, _) = plan::pick(
        recipes,
        &wishes,
        &[],
        this_month(),
        &mut Random::from_clock(),
    )?;
    let recipes_chosen = chosen(&picks);
    let (items, cupboard) = shopping(recipes, &recipes_chosen);
    Ok(Menu {
        id,
        made: Local::now().timestamp(),
        wishes,
        recipes: recipes_chosen,
        items,
        cupboard,
    })
}

async fn make_menu(State(app): Shared, Form(form): Form<HashMap<String, String>>) -> Page {
    let recipes = app.recipes()?;
    let (chapters, subheadings) = plan::groups(&recipes);
    let wishes: Vec<(String, usize)> = chapters
        .iter()
        .chain(&subheadings)
        .filter_map(|g| {
            let n: usize = form.get(g)?.trim().parse().ok()?;
            (n > 0).then(|| (g.clone(), n.min(9)))
        })
        .collect();
    if wishes.is_empty() {
        return Ok(Redirect::to("/weekmenu").into_response());
    }
    let mut store = app.store();
    let menu = new_menu(&recipes, wishes, store.next_id())?;
    let id = menu.id;
    store.menus.push(menu);
    store.save()?;
    Ok(Redirect::to(&format!("/weekmenu/{id}")).into_response())
}

async fn show_menu(State(app): Shared, UrlPath(id): UrlPath<u64>) -> Page {
    let Some(m) = app.store().get(id).cloned() else {
        return Ok(not_found("Dit weekmenu bestaat niet."));
    };
    let fixed = m.ticked() > 0;
    let mut body = String::new();
    if !fixed {
        let _ = write!(
            body,
            "<div class=\"knoppen\"><form class=\"rij\" method=\"post\" action=\"/weekmenu/{id}/opnieuw\"><button class=\"knop vol klein\">Opnieuw</button></form></div>"
        );
    }
    body.push_str("<h2 style=\"margin-top:4px\">Recepten</h2><ul class=\"recepten\">");
    for (i, c) in m.recipes.iter().enumerate() {
        let swap = if fixed {
            String::new()
        } else {
            format!(
                "<form class=\"rij\" method=\"post\" action=\"/weekmenu/{id}/ander/{i}\"><button class=\"knop klein\">Ander</button></form>"
            )
        };
        let _ = write!(
            body,
            "<li><span><a href=\"/recept/{}?weekmenu={id}\">{}</a> <span class=\"meta\">{}</span></span>{swap}</li>",
            url(&c.file),
            esc(&c.name),
            esc(&c.place)
        );
    }
    body.push_str("</ul>");
    let _ = write!(
        body,
        "<h2>Boodschappen</h2><div class=\"meta\" id=\"teller\">{} van {} afgevinkt</div>",
        m.ticked(),
        m.total()
    );
    let list = |key: &str, items: &[Item]| {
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
    body.push_str(&list("b", &m.items));
    if !m.cupboard.is_empty() {
        body.push_str("<h2>Naar smaak, uit de voorraad</h2>");
        body.push_str(&list("v", &m.cupboard));
    }
    body.push_str(&html::tick_script(id));
    body.push_str(html::STAY_AWAKE);
    Ok(Html(page("Weekmenu", "Weekmenu", &body)).into_response())
}

#[derive(Deserialize)]
struct Tick {
    k: String,
    af: bool,
}

async fn tick(State(app): Shared, UrlPath(id): UrlPath<u64>, Json(t): Json<Tick>) -> Response {
    let mut store = app.store();
    let Some(item) = store.get_mut(id).and_then(|m| m.item_mut(&t.k)) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    item.done = t.af;
    match store.save() {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// A new choice with the same wishes. Before anything is ticked off it
/// replaces the menu; after that the old one stays in the history.
async fn redo_menu(State(app): Shared, UrlPath(id): UrlPath<u64>) -> Page {
    let recipes = app.recipes()?;
    let mut store = app.store();
    let Some(old) = store.get(id).cloned() else {
        return Ok(not_found("Dit weekmenu bestaat niet."));
    };
    let new_id = if old.ticked() == 0 {
        id
    } else {
        store.next_id()
    };
    let menu = new_menu(&recipes, old.wishes, new_id)?;
    if new_id == id {
        *store.get_mut(id).expect("found above") = menu;
    } else {
        store.menus.push(menu);
    }
    store.save()?;
    Ok(Redirect::to(&format!("/weekmenu/{new_id}")).into_response())
}

/// Swaps one recipe for another from the same group, while nothing is
/// ticked off yet, and makes the shopping list again.
async fn swap_recipe(State(app): Shared, UrlPath((id, index)): UrlPath<(u64, usize)>) -> Page {
    let recipes = app.recipes()?;
    let mut store = app.store();
    let Some(menu) = store.get_mut(id) else {
        return Ok(not_found("Dit weekmenu bestaat niet."));
    };
    if menu.ticked() > 0 || index >= menu.recipes.len() {
        return Ok(Redirect::to(&format!("/weekmenu/{id}")).into_response());
    }
    let avoid: Vec<&Recipe> = recipes
        .iter()
        .filter(|r| menu.recipes.iter().any(|c| c.file == r.file))
        .collect();
    let wish = [(menu.recipes[index].group.clone(), 1)];
    if let Ok((picks, _)) = plan::pick(
        &recipes,
        &wish,
        &avoid,
        this_month(),
        &mut Random::from_clock(),
    ) && let Some(new) = chosen(&picks).pop()
    {
        menu.recipes[index] = new;
        let (items, cupboard) = shopping(&recipes, &menu.recipes);
        menu.items = items;
        menu.cupboard = cupboard;
        store.save()?;
    }
    Ok(Redirect::to(&format!("/weekmenu/{id}")).into_response())
}

// ---- Geschiedenis ----

async fn history(State(app): Shared) -> Page {
    let store = app.store();
    let mut body = String::from("<div class=\"kopregel\"><h1>Geschiedenis</h1>");
    if !store.menus.is_empty() {
        body.push_str(
            "<form method=\"post\" action=\"/geschiedenis/alles-verwijderen\" \
onsubmit=\"return confirm('Wil je echt alle weekmenu\\'s verwijderen?')\">\
<button class=\"knop\">Alles verwijderen</button></form>",
        );
    }
    body.push_str("</div>");
    if store.menus.is_empty() {
        body.push_str("<p>Nog geen weekmenu's.</p>");
    }
    body.push_str("<div class=\"geschiedenis\">");
    for m in store.menus.iter().rev() {
        let names: Vec<&str> = m.recipes.iter().map(|c| c.name.as_str()).collect();
        let _ = write!(
            body,
            "<div class=\"rij\"><a href=\"/weekmenu/{id}\"><b>{}</b><div>{}</div><div class=\"meta\">{} van {} afgevinkt</div></a>\
<form method=\"post\" action=\"/geschiedenis/{id}/verwijder\" onsubmit=\"return confirm('Wil je dit weekmenu echt verwijderen?')\">\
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
    Ok(Html(page("Geschiedenis", "Geschiedenis", &body)).into_response())
}

async fn delete_menu(State(app): Shared, UrlPath(id): UrlPath<u64>) -> Page {
    let mut store = app.store();
    store.delete(Some(id));
    store.save()?;
    Ok(Redirect::to("/geschiedenis").into_response())
}

async fn delete_all(State(app): Shared) -> Page {
    let mut store = app.store();
    store.delete(None);
    store.save()?;
    Ok(Redirect::to("/geschiedenis").into_response())
}

// ---- Files for the home screen ----

async fn manifest() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/manifest+json")],
        r##"{"name":"Kookboek","short_name":"Kookboek","start_url":"/weekmenu","display":"standalone","background_color":"#ffffff","theme_color":"#ffffff","icons":[{"src":"/icoon.svg","sizes":"any","type":"image/svg+xml"},{"src":"/icoon.png","sizes":"180x180","type":"image/png"}]}"##,
    )
}

async fn icon_svg() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/svg+xml")],
        include_str!("icoon.svg"),
    )
}

async fn icon_png() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/png")],
        include_bytes!("icoon.png").as_slice(),
    )
}

async fn video() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "video/mp4")],
        include_bytes!("wakker.mp4").as_slice(),
    )
}
