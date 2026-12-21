//! The history of weekmenus: every menu with its recipes, its shopping list
//! and which items are ticked off. Kept in one JSON file in the data folder,
//! written again after every change, so nothing is lost when the browser
//! or the server closes.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct Menu {
    pub id: u64,
    /// When it was made, in seconds since 1970 (UTC).
    pub made: i64,
    /// The chapters or subheadings and how many recipes from each.
    pub wishes: Vec<(String, usize)>,
    pub recipes: Vec<Chosen>,
    /// The shopping list as it was when the menu was made, so later edits
    /// to a recipe do not change a list that is being ticked off.
    pub items: Vec<Item>,
    /// What is only used to taste, to check in the cupboard.
    pub cupboard: Vec<Item>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Chosen {
    /// File name without `.md`, e.g. `hutspot`.
    pub file: String,
    pub name: String,
    /// "dranken, cocktails"
    pub place: String,
    /// The chapter or subheading it was chosen from.
    pub group: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub text: String,
    pub done: bool,
}

impl Menu {
    pub fn ticked(&self) -> usize {
        self.items
            .iter()
            .chain(&self.cupboard)
            .filter(|i| i.done)
            .count()
    }

    pub fn total(&self) -> usize {
        self.items.len() + self.cupboard.len()
    }

    /// An item by its key: `b3` is the fourth item to buy, `v0` the first
    /// in the cupboard.
    pub fn item_mut(&mut self, key: &str) -> Option<&mut Item> {
        let (list, index) = key.split_at_checked(1)?;
        let index: usize = index.parse().ok()?;
        match list {
            "b" => self.items.get_mut(index),
            "v" => self.cupboard.get_mut(index),
            _ => None,
        }
    }
}

pub struct Store {
    path: PathBuf,
    pub menus: Vec<Menu>,
    /// The highest number ever given to a menu, also of deleted ones, so a
    /// number is never used twice.
    last: u64,
}

/// The file: the menus and the highest number given so far. Older files
/// hold only the list of menus.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Saved {
    Current { laatste: u64, menus: Vec<Menu> },
    Old(Vec<Menu>),
}

impl Store {
    /// Opens the history in `folder`, or starts an empty one.
    pub fn open(folder: &std::path::Path) -> Result<Store> {
        std::fs::create_dir_all(folder)
            .with_context(|| format!("making the data folder {}", folder.display()))?;
        let path = folder.join("weekmenus.json");
        let saved = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .with_context(|| format!("reading {}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Saved::Old(Vec::new()),
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        let (last, menus) = match saved {
            Saved::Current { laatste, menus } => (laatste, menus),
            Saved::Old(menus) => (0, menus),
        };
        Ok(Store { path, menus, last })
    }

    /// Writes the history: first to a temporary file, then renamed, so a
    /// crash halfway never leaves a broken file.
    pub fn save(&self) -> Result<()> {
        let temporary = self.path.with_extension("json.tmp");
        let saved = serde_json::json!({ "laatste": self.highest(), "menus": self.menus });
        std::fs::write(&temporary, serde_json::to_string_pretty(&saved)?)?;
        std::fs::rename(&temporary, &self.path)?;
        Ok(())
    }

    fn highest(&self) -> u64 {
        self.menus.iter().map(|m| m.id).fold(self.last, u64::max)
    }

    pub fn next_id(&self) -> u64 {
        self.highest() + 1
    }

    /// Deletes one menu, or all of them with `None`.
    pub fn delete(&mut self, id: Option<u64>) {
        self.last = self.highest();
        self.menus.retain(|m| id.is_some_and(|id| m.id != id));
    }

    pub fn get(&self, id: u64) -> Option<&Menu> {
        self.menus.iter().find(|m| m.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Menu> {
        self.menus.iter_mut().find(|m| m.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_items_by_key() {
        let item = |t: &str| Item {
            text: t.into(),
            done: false,
        };
        let mut m = Menu {
            id: 1,
            made: 0,
            wishes: Vec::new(),
            recipes: Vec::new(),
            items: vec![item("Uien: 2"), item("Melk: 1 l")],
            cupboard: vec![item("Zout")],
        };
        m.item_mut("b1").unwrap().done = true;
        m.item_mut("v0").unwrap().done = true;
        assert!(m.item_mut("b2").is_none() && m.item_mut("x0").is_none());
        assert_eq!((m.ticked(), m.total()), (2, 3));
    }
}

#[cfg(test)]
mod numbering {
    use super::*;

    #[test]
    fn never_reuses_a_number() {
        let folder = std::env::temp_dir().join(format!("kookboek-test-{}", std::process::id()));
        let mut store = Store::open(&folder).unwrap();
        for _ in 0..3 {
            let id = store.next_id();
            store.menus.push(Menu {
                id,
                made: 0,
                wishes: Vec::new(),
                recipes: Vec::new(),
                items: Vec::new(),
                cupboard: Vec::new(),
            });
        }
        store.delete(Some(3));
        store.delete(None);
        store.save().unwrap();
        assert_eq!(Store::open(&folder).unwrap().next_id(), 4);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
