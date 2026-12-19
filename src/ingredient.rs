//! One ingredient of a recipe, written on one line in the front matter:
//!
//! ```yaml
//! - {product: ui, hoeveelheid: 500 g, bereiding: gesnipperd, opmerking: optioneel}
//! ```
//!
//! `product` is one thing, always singular, so equal products add up on the
//! grocery list. `hoeveelheid` is a number with an optional unit; the
//! preparation comes after a comma and the comment in brackets:
//! "500 g uien, gesnipperd (optioneel)".

use anyhow::{Result, bail};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ingredient {
    pub product: String,
    #[serde(default, deserialize_with = "crate::source::text")]
    pub hoeveelheid: Option<String>,
    pub bereiding: Option<String>,
    pub opmerking: Option<String>,
}

/// An amount read from `hoeveelheid`: "1 1/2 kg" is 1.5 and "kg".
#[derive(Debug, Clone, PartialEq)]
pub struct Amount {
    pub value: f64,
    /// The number as written, e.g. "1/2" or "1.5".
    pub number: String,
    /// The unit as written, e.g. "teentjes"; empty for a count.
    pub unit: String,
}

/// Products that can be counted, with their plural. A product that is not
/// here is a mass, such as flour or milk, and stays singular. A name that
/// is not found whole is looked up by its last word, so "rode ui" uses "ui".
const PLURALS: &[(&str, &str)] = &[
    ("aardappel", "aardappelen"),
    ("aardbei", "aardbeien"),
    ("appel", "appels"),
    ("augurk", "augurken"),
    ("avocado", "avocado's"),
    ("banaan", "bananen"),
    ("bes", "bessen"),
    ("beschuit", "beschuiten"),
    ("bouillonblokje", "bouillonblokjes"),
    ("braam", "bramen"),
    ("cherrytomaat", "cherrytomaten"),
    ("ciabatta", "ciabatta's"),
    ("citroen", "citroenen"),
    ("cocktailkers", "cocktailkersen"),
    ("courgette", "courgettes"),
    ("ei", "eieren"),
    ("framboos", "frambozen"),
    ("ijsblokje", "ijsblokjes"),
    ("kalamata-olijf", "kalamata-olijven"),
    ("kaneelstokje", "kaneelstokjes"),
    ("kapucijner", "kapucijners"),
    ("kardemompeul", "kardemompeulen"),
    ("kidneyboon", "kidneybonen"),
    ("kikkererwt", "kikkererwten"),
    ("kipfilet", "kipfilets"),
    ("kiwi", "kiwi's"),
    ("koffieboon", "koffiebonen"),
    ("komkommer", "komkommers"),
    ("krent", "krenten"),
    ("kruidnagel", "kruidnagels"),
    ("limoen", "limoenen"),
    ("linze", "linzen"),
    ("mango", "mango's"),
    ("noot", "noten"),
    ("olijf", "olijven"),
    ("paprika", "paprika's"),
    ("peer", "peren"),
    ("peperkorrel", "peperkorrels"),
    ("pijnboompit", "pijnboompitten"),
    ("pistachenoot", "pistachenoten"),
    ("prei", "preien"),
    ("rode peper", "rode pepers"),
    ("rookworst", "rookworsten"),
    ("rozijn", "rozijnen"),
    ("runderlap", "runderlappen"),
    ("runderriblap", "runderriblappen"),
    ("sinaasappel", "sinaasappels"),
    ("sjalot", "sjalotten"),
    ("slavink", "slavinken"),
    ("spekblokje", "spekblokjes"),
    ("spekreepje", "spekreepjes"),
    ("spliterwt", "spliterwten"),
    ("suikerklontje", "suikerklontjes"),
    ("tomaat", "tomaten"),
    ("tomatenblokje", "tomatenblokjes"),
    ("ui", "uien"),
    ("vinger", "vingers"),
    ("wortel", "wortels"),
    ("zilveruitje", "zilveruitjes"),
    ("zonnebloempit", "zonnebloempitten"),
];

/// Units for a part of one product, such as "1 schijfje citroen": the
/// product stays singular after them. After any other unit a countable
/// product is plural: "1 kg aardappelen", "2 potten kapucijners".
const PART_UNITS: &[&str] = &[
    "blaadje", "blad", "bos", "bosje", "dash", "partje", "plak", "plakje", "reepje", "schijfje",
    "snee", "sneetje", "snufje", "stengel", "stronk", "stukje", "takje", "teentje", "zakje",
];

/// Units in the singular and plural, for adding up "1 teentje" and
/// "3 teentjes" and writing the total.
pub const UNIT_FORMS: &[(&str, &str)] = &[
    ("blaadje", "blaadjes"),
    ("blik", "blikken"),
    ("bos", "bossen"),
    ("bosje", "bosjes"),
    ("dash", "dashes"),
    ("partje", "partjes"),
    ("plak", "plakken"),
    ("plakje", "plakjes"),
    ("pot", "potten"),
    ("reepje", "reepjes"),
    ("schijfje", "schijfjes"),
    ("snee", "sneeën"),
    ("sneetje", "sneetjes"),
    ("snufje", "snufjes"),
    ("stengel", "stengels"),
    ("stronk", "stronken"),
    ("stukje", "stukjes"),
    ("takje", "takjes"),
    ("teentje", "teentjes"),
    ("zakje", "zakjes"),
];

/// A unit in the singular: "teentjes" -> "teentje".
pub fn singular_unit(unit: &str) -> &str {
    UNIT_FORMS
        .iter()
        .find(|(_, many)| *many == unit)
        .map_or(unit, |(one, _)| one)
}

/// A unit for `value` of it: "teentje" -> "teentjes" for more than one.
pub fn unit_for(unit: &str, value: f64) -> String {
    let one = singular_unit(unit);
    match UNIT_FORMS.iter().find(|(o, _)| *o == one) {
        Some((_, many)) if value > 1.0 => many.to_string(),
        _ => one.to_string(),
    }
}

/// The plural of a countable product, or `None` for a mass.
pub fn plural(product: &str) -> Option<String> {
    if let Some((_, p)) = PLURALS.iter().find(|(s, _)| *s == product) {
        return Some(p.to_string());
    }
    let (head, last) = match product.rsplit_once(' ') {
        Some((head, last)) => (format!("{head} "), last),
        None => (String::new(), product),
    };
    PLURALS
        .iter()
        .find(|(s, _)| *s == last)
        .map(|(_, p)| format!("{head}{p}"))
}

/// Whether a product reads in the plural with this amount.
pub fn reads_plural(amount: Option<&Amount>) -> bool {
    match amount {
        None => true,
        Some(a) if a.unit.is_empty() => a.value > 1.0,
        Some(a) => !PART_UNITS.contains(&singular_unit(&a.unit)),
    }
}

/// The product's name for this amount: "uien" for 2, "ui" for 1.
pub fn name_for(product: &str, amount: Option<&Amount>) -> String {
    match plural(product) {
        Some(p) if reads_plural(amount) => p,
        _ => product.to_string(),
    }
}

/// Reads "2", "1/2", "1 1/2", "1.5" or "1,5" and an optional unit.
pub fn parse_amount(text: &str) -> Option<Amount> {
    let number = |w: &str| -> Option<f64> {
        if let Some((a, b)) = w.split_once('/') {
            let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
            return (b != 0.0).then(|| a / b);
        }
        w.replace(',', ".").parse().ok()
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut value = number(words.first()?)?;
    let mut used = 1;
    if let Some(half) = words
        .get(1)
        .filter(|w| w.contains('/'))
        .and_then(|w| number(w))
    {
        value += half;
        used = 2;
    }
    Some(Amount {
        value,
        number: words[..used].join(" "),
        unit: words[used..].join(" "),
    })
}

impl Ingredient {
    /// The amount, if `hoeveelheid` is given.
    pub fn amount(&self) -> Option<Amount> {
        self.hoeveelheid.as_deref().and_then(parse_amount)
    }

    pub fn has(&self, word: &str) -> bool {
        self.opmerking.as_deref().is_some_and(|o| o.contains(word))
    }

    pub fn optional(&self) -> bool {
        self.has("optioneel")
    }

    /// Checks what serde cannot: a product name and an amount that starts
    /// with a number.
    pub fn check(&self) -> Result<()> {
        if self.product.trim().is_empty() {
            bail!("an ingredient has an empty 'product'");
        }
        if let Some(h) = &self.hoeveelheid
            && parse_amount(h).is_none()
        {
            bail!(
                "hoeveelheid '{h}' of '{}' does not start with a number such as 2, 1/2 or 1.5",
                self.product
            );
        }
        Ok(())
    }

    /// The line as it is printed: "500 g uien, gesnipperd (optioneel)".
    pub fn text(&self) -> String {
        let amount = self.amount();
        let mut out = String::new();
        if let Some(a) = &amount {
            out.push_str(&a.number.replace('.', ","));
            out.push(' ');
            if !a.unit.is_empty() {
                out.push_str(&a.unit);
                out.push(' ');
            }
        }
        out.push_str(&name_for(&self.product, amount.as_ref()));
        if let Some(b) = &self.bereiding {
            out.push_str(", ");
            out.push_str(b);
        }
        if let Some(o) = &self.opmerking {
            out.push_str(" (");
            out.push_str(o);
            out.push(')');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ing(product: &str, h: Option<&str>, b: Option<&str>, o: Option<&str>) -> Ingredient {
        Ingredient {
            product: product.into(),
            hoeveelheid: h.map(Into::into),
            bereiding: b.map(Into::into),
            opmerking: o.map(Into::into),
        }
    }

    #[test]
    fn writes_the_line() {
        let t = |p, h, b, o| ing(p, h, b, o).text();
        assert_eq!(
            t("ui", Some("500 g"), Some("gesnipperd"), None),
            "500 g uien, gesnipperd"
        );
        assert_eq!(t("ui", Some("1"), None, None), "1 ui");
        assert_eq!(t("rode ui", Some("1/2"), None, None), "1/2 rode ui");
        assert_eq!(
            t("ei", Some("3"), Some("gesplitst"), None),
            "3 eieren, gesplitst"
        );
        assert_eq!(
            t("knoflook", Some("2 teentjes"), None, None),
            "2 teentjes knoflook"
        );
        assert_eq!(
            t("citroen", Some("1 schijfje"), None, None),
            "1 schijfje citroen"
        );
        assert_eq!(t("water", Some("1.25 l"), None, None), "1,25 l water");
        assert_eq!(
            t("zout", None, None, Some("naar smaak")),
            "zout (naar smaak)"
        );
        assert_eq!(
            t("augurk", None, None, Some("om erbij te serveren")),
            "augurken (om erbij te serveren)"
        );
    }

    #[test]
    fn reads_amounts() {
        let a = parse_amount("1 1/2 kg").unwrap();
        assert_eq!((a.value, a.unit.as_str()), (1.5, "kg"));
        assert_eq!(parse_amount("1,5 l").unwrap().value, 1.5);
        assert_eq!(parse_amount("3 teentjes").unwrap().unit, "teentjes");
        assert!(parse_amount("een snufje").is_none());
    }
}
