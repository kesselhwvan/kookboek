//! Markdown recipes -> Recipe (data) -> Book (chapters of Doc, formatted text) -> PDF,
//! or Recipe -> schema.org JSON-LD. The recipes and the book are in Dutch.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod book;
mod commands;
mod format;
mod ingredient;
mod jsonld;
mod lang;
mod pdf;
mod plan;
mod source;
#[cfg(feature = "web")]
mod web;

/// Cookbook
#[derive(Parser)]
struct Cli {
    /// Folder with the Markdown recipes (searched recursively)
    #[arg(short, long, global = true, default_value = "recepten")]
    recipes: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Make the cookbook (kookboek.pdf)
    Make {
        /// Output folder
        #[arg(short, long, default_value = ".")]
        output: PathBuf,
    },
    /// Build a PDF of the draft recipes (recepten/concepten), to review them
    Draft {
        /// Output file
        #[arg(short, long, default_value = "concepten.pdf")]
        output: PathBuf,
    },
    /// Pick random recipes and make one grocery list, e.g. `plan diner 2`
    /// or `plan diner 3 ontbijt 2`
    Plan {
        /// Chapter and number of recipes, one pair or more
        #[arg(required = true, num_args = 2..)]
        wishes: Vec<String>,
        /// Use a fixed choice: the same seed gives the same recipes
        #[arg(long)]
        seed: Option<u64>,
        /// Also write the plan to this file (Markdown with checkboxes)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// List all recipes
    List,
    /// Show one recipe
    Show { name: String },
    /// Export every recipe as a schema.org JSON-LD file
    Jsonld {
        /// Output folder
        #[arg(short, long, default_value = "jsonld")]
        output: PathBuf,
    },
    /// Run the web app for the phone (needs `--features web`)
    #[cfg(feature = "web")]
    Serve {
        /// Address and port to listen on
        #[arg(long, default_value = "0.0.0.0:8080")]
        address: String,
        /// Folder for the saved shopping lists
        #[arg(long, default_value = "data")]
        data: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let dir = &cli.recipes;

    match cli.command {
        Command::Make { output } => commands::make(dir, &output),
        Command::Draft { output } => commands::draft(&dir.join(source::DRAFT_FOLDER), &output),
        Command::Plan {
            wishes,
            seed,
            output,
        } => commands::plan(dir, &wishes, seed, output.as_deref()),
        Command::List => commands::list_recipes(dir),
        Command::Show { name } => commands::show_recipe(dir, &name),
        Command::Jsonld { output } => commands::export_jsonld(dir, &output),
        #[cfg(feature = "web")]
        Command::Serve { address, data } => web::serve(dir.clone(), data, &address),
    }
}
