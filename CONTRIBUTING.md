# Contributing

This is a personal cookbook, but suggestions are welcome. Open an issue to suggest a recipe or report a mistake, or open a pull request to add or change a recipe yourself.

## Adding a recipe

1. Copy `recepten/template/template.md` into the folder of the chapter where the recipe belongs, for example `recepten/soepen/`.
2. Name the file after the recipe, in lowercase with hyphens, for example `rodelinzensoep.md`. Every file name must be unique across all chapters.
3. Fill in the fields at the top and the sections below them. Remove the fields and lines you don't need. The field names follow [schema.org/Recipe](https://schema.org/Recipe), and the template explains each one.
4. Set `recipeCategory:` to the name of the chapter folder, or to a subheading within the chapter, such as `pasta` in the `diner` chapter. The folder itself decides the chapter.
5. Write each ingredient on one line, with these fields:

   ```yaml
   - {product: ui, hoeveelheid: 500 g, bereiding: gesnipperd, opmerking: optioneel}
   ```

   `product` is one thing in the singular (`ui`, not `uien`), so equal products add up in the grocery list of `plan`; the book writes the plural where needed ("500 g uien"). A kind of the product goes in `opmerking`, as in `{product: aardappel, opmerking: kruimig}`. `hoeveelheid` is a number with an optional unit (`2`, `1/2`, `1.5 l`, `2 teentjes`). `bereiding` is how to cut or prepare it and is printed after a comma. `opmerking` is printed in brackets, for example `naar smaak` or `optioneel`. Only `product` is required. Put a value with a comma or colon in double quotes. A new countable product needs its plural in `PLURALS` in `src/ingredient.rs`; building the book warns when one is missing.
6. Write the recipe in Dutch. The field names stay in English, because they come from schema.org, except the ingredient fields; the sections are Beschrijving, Bereiding, Tips and Variaties. Leave out special characters such as accents in recipe names (`pina colada`, not `piña colada`).
7. Build the book locally and check that the recipe looks right (see [Building the book locally](#building-the-book-locally)).
8. Open a pull request.

Recipes are sorted automatically by category and title, so their order in the book does not depend on the file name.

## Reviewing draft recipes

`recepten/concepten/` holds recipes that are written but not yet reviewed, in the same chapter folders as the book, for example `recepten/concepten/soepen/`. They are left out of the book. To accept one, check it, fill in `author:`, and move the file to the same chapter folder in `recepten/`.

To see all draft recipes as a PDF of their own:

```bash
cargo run -- draft  # build concepten.pdf
```

## Development

The cookbook is built by a small Rust program that reads the Dutch Markdown recipes in `recepten/` and turns them into one PDF, `kookboek.pdf`, with clickable tables of contents.

### Setup

Install Rust with [rustup](https://rustup.rs). The code uses the 2024 edition, so Rust 1.85 or newer is needed.

Clone the repository and go into it:

```bash
git clone https://github.com/kesselhwvan/cookbook.git
cd cookbook
```

### Building the book locally

```bash
cargo run -- make                 # make kookboek.pdf in this folder
cargo run -- make -o ~/Desktop    # make it somewhere else
cargo run -- draft                # build concepten.pdf from recepten/concepten/
cargo run -- list                 # list all recipes
cargo run -- show rodelinzensoep  # show one recipe, by file name
cargo run -- jsonld               # write one schema.org JSON-LD file per recipe to jsonld/
cargo run -- plan diner 2         # pick 2 random dinners and print one grocery list
cargo run -- plan diner 3 ontbijt 2 -o weekmenu.md  # several chapters, saved to a file
cargo run -- plan diner 2 --seed 7                  # the same menu again
cargo run -- plan cocktails 4                       # a subheading instead of a chapter
```

`plan` adds up ingredients with the same `product`: equal units into one total (grams and millilitres become kilograms and litres from 1000 up), other units after a plus, as in "Uien: 500 g + 1". Ingredients that are only used to taste, such as salt, are listed apart, to check in the cupboard. Instead of a chapter (a folder name in `recepten/`) you can give a subheading (a `recipeCategory`), as in `plan cocktails 4` or `plan pasta 1`.

The first build takes a while; later builds are fast.

### Checking the code

```bash
cargo clippy  # check the code for warnings before opening a pull request
```

### Releasing

Releases use [cargo-release](https://github.com/crate-ci/cargo-release). Install it once:

```bash
cargo install cargo-release
```

Release from an up-to-date `main` branch. Each command below is a dry run that only shows what would happen; add `--execute` to really release.

```bash
cargo release        # release the current version, if not yet released
cargo release patch  # 0.1.0 -> 0.1.1, small fixes
cargo release minor  # 0.1.0 -> 0.2.0, new recipes or features
cargo release major  # 0.1.0 -> 1.0.0, big changes
```

Each release commits and tags the new version. A GitHub workflow then builds the PDF and the JSON-LD files and publishes them as a release with generated release notes.

### Project layout

- `recepten/`: one folder per chapter with the Dutch recipes. `recepten/template/` holds the template and `recepten/concepten/` the recipes still to review; both are left out of the book.
- `src/lang.rs`: the fixed Dutch wording of the book, such as chapter titles and labels.
- `src/main.rs`: the command-line interface.
- `src/commands.rs`: the `make`, `draft`, `plan`, `list`, `show` and `jsonld` commands.
- `src/ingredient.rs`: one ingredient line: its fields, the amount, plurals and the printed text.
- `src/plan.rs`: picks random recipes for `plan` and adds up their ingredients into one grocery list.
- `src/source.rs`: reads and parses the recipe files.
- `src/format.rs`: turns a recipe into formatted text.
- `src/jsonld.rs`: turns a recipe into schema.org JSON-LD.
- `src/book.rs`: groups the recipes into chapters, in a fixed chapter order.
- `src/pdf/`: renders the PDF, including the front page, tables of contents, links and file size reduction. `sky.rs` draws the front page and `scenes/` the landscapes on the chapter pages (one file per landscape, shared parts in `parts.rs`), with the tools in `draw.rs`.
- `fonts/`: the Inter font, under the SIL Open Font License.
- `release.toml`: settings for cargo-release.
