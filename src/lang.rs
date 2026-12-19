//! The fixed wording of the book, in Dutch: titles, labels, chapter names,
//! diet labels and month names. Recipe text comes from the recipe files.

pub struct Lang {
    /// ISO 639-1 code, for JSON-LD `inLanguage`.
    pub code: &'static str,
    /// Book title on the front page.
    pub title: &'static str,
    /// File name of the PDF.
    pub file: &'static str,
    pub contents: &'static str,
    pub recipes: &'static str,
    pub chapter: &'static str,
    pub ingredients: &'static str,
    pub equipment: &'static str,
    /// Singular and plural.
    pub minute: (&'static str, &'static str),
    pub hour: (&'static str, &'static str),
    /// Markdown headings that hold the description and the steps.
    pub description: &'static str,
    pub instructions: &'static str,
    pub months: [&'static str; 12],
    /// Chapter titles by folder name. Other chapters use the folder name.
    pub chapters: &'static [(&'static str, &'static str)],
    /// Labels for the schema.org diets.
    pub diets: &'static [(&'static str, &'static str)],
}

impl Lang {
    /// Title of the chapter in folder `slug`, e.g. `diner` -> "Diner".
    pub fn chapter_title(&self, slug: &str) -> String {
        self.chapters
            .iter()
            .find(|(s, _)| *s == slug)
            .map(|(_, t)| t.to_string())
            .unwrap_or_else(|| crate::format::capitalize(&slug.replace(['-', '_'], " ")))
    }

    pub fn diet(&self, name: &str) -> Option<&'static str> {
        self.diets
            .iter()
            .find(|(d, _)| *d == name)
            .map(|(_, label)| *label)
    }
}

pub const DUTCH: Lang = Lang {
    code: "nl",
    title: "Kookboek",
    file: "kookboek.pdf",
    contents: "Inhoud",
    recipes: "Recepten",
    chapter: "Hoofdstuk",
    ingredients: "Ingrediënten",
    equipment: "Benodigdheden",
    minute: ("minuut", "minuten"),
    hour: ("uur", "uur"),
    description: "Beschrijving",
    instructions: "Bereiding",
    months: [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
    chapters: &[("sauzen-dressings-dips", "Sauzen, dressings en dips")],
    diets: &[
        ("DiabeticDiet", "Diabetisch"),
        ("GlutenFreeDiet", "Glutenvrij"),
        ("HalalDiet", "Halal"),
        ("HinduDiet", "Hindoeïstisch"),
        ("KosherDiet", "Koosjer"),
        ("LowCalorieDiet", "Caloriearm"),
        ("LowFatDiet", "Vetarm"),
        ("LowLactoseDiet", "Lactosearm"),
        ("LowSaltDiet", "Zoutarm"),
        ("VeganDiet", "Veganistisch"),
        ("VegetarianDiet", "Vegetarisch"),
    ],
};
