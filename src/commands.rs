//! The subcommands: make, draft, plan, list, show, jsonld and site.

use crate::source::{self, recipe_files};
use crate::{app, book, jsonld, lang, pdf};
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;

pub fn list_recipes(dir: &Path) -> Result<()> {
    for path in recipe_files(dir)? {
        let rel = path.strip_prefix(dir).unwrap_or(&path).with_extension("");
        println!("{}", rel.display());
    }
    Ok(())
}

/// Shows a recipe by file name, e.g. `tzatziki`, in any chapter folder.
pub fn show_recipe(dir: &Path, name: &str) -> Result<()> {
    let found = recipe_files(dir)?
        .into_iter()
        .find(|p| p.file_stem().is_some_and(|s| s == name));
    let Some(path) = found else {
        bail!("recipe not found: {name}");
    };
    println!("{}", fs::read_to_string(&path)?);
    Ok(())
}

/// Makes the cookbook, `kookboek.pdf`, in `output`.
pub fn make(dir: &Path, output: &Path) -> Result<()> {
    fs::create_dir_all(output)?;
    let recipes = source::load_dir(dir)?;
    pdf::render(
        &book::build(&recipes, &lang::DUTCH),
        &output.join(lang::DUTCH.file),
    )?;
    println!("Done");
    Ok(())
}

/// Builds a PDF of the draft recipes.
pub fn draft(dir: &Path, output: &Path) -> Result<()> {
    let recipes = source::load_dir(dir)?;
    pdf::render(&book::build(&recipes, &lang::DUTCH), output)?;
    println!("Done");
    Ok(())
}

/// Writes one schema.org JSON-LD file per recipe to the folder `output`,
/// named after the recipe file, e.g. `tzatziki.jsonld`.
pub fn export_jsonld(dir: &Path, output: &Path) -> Result<()> {
    let recipes = source::load_dir(dir)?;
    fs::create_dir_all(output)?;
    for r in &recipes {
        let path = output.join(format!("{}.jsonld", r.file));
        fs::write(
            &path,
            serde_json::to_string_pretty(&jsonld::to_jsonld(r, &lang::DUTCH))? + "\n",
        )?;
    }
    println!(
        "Wrote {} JSON-LD file(s) to {}",
        recipes.len(),
        output.display()
    );
    Ok(())
}

/// Picks random recipes from the chosen chapters and prints the plan with
/// one combined grocery list; with `output`, also writes it to that file.
pub fn plan(dir: &Path, wishes: &[String], seed: Option<u64>, output: Option<&Path>) -> Result<()> {
    let recipes = source::load_dir(dir)?;
    let text = crate::plan::plan(&recipes, wishes, seed)?;
    print!("{text}");
    if let Some(path) = output {
        fs::write(path, &text)?;
        println!("\nWrote {}", path.display());
    }
    Ok(())
}

/// Writes the app's files to `output`, for GitHub Pages: the start page,
/// its script, the service worker that keeps the app offline, the manifest
/// and icons for the home screen, and the recipes as one JSON file. The
/// WebAssembly (`kookboek.js`, `kookboek_bg.wasm`) is built next to them;
/// see `.github/workflows/release.yml`.
pub fn site(dir: &Path, output: &Path) -> Result<()> {
    let files = source::read_files(dir)?;
    // A recipe the app cannot read stops here, not on the phone.
    source::parse_all(&files)?;
    fs::create_dir_all(output)?;
    let write = |name: &str, bytes: &[u8]| {
        fs::write(output.join(name), bytes).with_context(|| format!("writing {name}"))
    };
    write("index.html", app::html::shell().as_bytes())?;
    write("recepten.json", serde_json::to_string(&files)?.as_bytes())?;
    write("app.js", include_bytes!("app/static/app.js"))?;
    // A new version gives a new service worker, which makes the phones
    // fetch the app again.
    let worker = include_str!("app/static/sw.js").replace("{versie}", env!("CARGO_PKG_VERSION"));
    write("sw.js", worker.as_bytes())?;
    write(
        "manifest.webmanifest",
        include_bytes!("app/static/manifest.webmanifest"),
    )?;
    write("icoon.svg", include_bytes!("app/static/icoon.svg"))?;
    write("icoon-180.png", include_bytes!("app/static/icoon-180.png"))?;
    write("icoon-192.png", include_bytes!("app/static/icoon-192.png"))?;
    write("icoon-512.png", include_bytes!("app/static/icoon-512.png"))?;
    println!("Done");
    Ok(())
}
