//! The subcommands: make, draft, plan, list, show and jsonld.

use crate::source::{self, recipe_files};
use crate::{book, jsonld, lang, pdf};
use anyhow::{Result, bail};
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
