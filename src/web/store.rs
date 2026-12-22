//! The shopping lists: the current one and earlier ones, each with its
//! recipes, its shopping list and which items are ticked off. Kept in one
//! JSON file in the data folder, written again after every change, so
//! nothing is lost when the browser or the server closes.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct Menu {
    pub id: u64,
    /// When it was made, in seconds since 1970 (UTC).
    pub made: i64,
    pub recipes: Vec<Chosen>,
    /// The shopping list, made again when a recipe is added or removed.
    pub items: Vec<Item>,
    /// What is only used to taste, to check in the cupboard.
    pub cupboard: Vec<Item>,
    /// Goes up whenever the shopping list is made again, so a tick that
    /// was waiting on the phone for an older version is not applied to the
    /// wrong line.
    pub version: u32,
    /// Saved with Opslaan, and so shown in Archief. A list made with Menu
    /// or Recept is not, until then. A saved list is never the current
    /// list: opening it gives a copy, so Archief only changes on Opslaan.
    pub saved: bool,
    /// For a copy opened from Archief: the saved list it came from, which
    /// Opslaan writes back to.
    pub source: Option<u64>,
}

impl Menu {
    /// Whether the recipe in `file` is on this list.
    pub fn has(&self, file: &str) -> bool {
        self.recipes.iter().any(|c| c.file == file)
    }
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

/// The product of a shopping line: "Uien: 500 g + 1 (rood)" -> "Uien".
fn product(text: &str) -> &str {
    let end = text.find([':', '(']).unwrap_or(text.len());
    text[..end].trim()
}

/// Carries the ticks over to a new shopping list. An unchanged line keeps
/// its tick. After removing a recipe a ticked product stays ticked, as it
/// is already in the basket; after adding one, a line that changed is
/// unticked, because more may be needed.
pub fn carry_ticks(old: &[Item], new: Vec<Item>, removed: bool) -> Vec<Item> {
    new.into_iter()
        .map(|mut item| {
            item.done = old.iter().any(|o| {
                o.done
                    && (o.text == item.text || (removed && product(&o.text) == product(&item.text)))
            });
            item
        })
        .collect()
}

impl Menu {
    /// Replaces the shopping list, keeping ticks as `carry_ticks` says.
    pub fn relist(&mut self, items: Vec<Item>, cupboard: Vec<Item>, removed: bool) {
        self.items = carry_ticks(&self.items, items, removed);
        self.cupboard = carry_ticks(&self.cupboard, cupboard, removed);
        self.version += 1;
    }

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
    /// The list that recipes are added to; `None` before the first one.
    pub current: Option<u64>,
}

/// The file: the lists, the current one and the highest number given so
/// far.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    laatste: u64,
    huidig: Option<u64>,
    menus: Vec<Menu>,
}

impl Store {
    /// Opens the lists in `folder`, or starts with none.
    pub fn open(folder: &std::path::Path) -> Result<Store> {
        std::fs::create_dir_all(folder)
            .with_context(|| format!("making the data folder {}", folder.display()))?;
        let path = folder.join("lijsten.json");
        let saved: Saved = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .with_context(|| format!("reading {}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Saved::default(),
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        Ok(Store {
            path,
            menus: saved.menus,
            last: saved.laatste,
            current: saved.huidig,
        })
    }

    /// Writes the lists: first to a temporary file, then renamed, so a
    /// crash halfway never leaves a broken file.
    pub fn save(&self) -> Result<()> {
        let temporary = self.path.with_extension("json.tmp");
        let saved = serde_json::json!({
            "laatste": self.highest(),
            "huidig": self.current,
            "menus": self.menus,
        });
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
        if self.current.is_some_and(|c| self.get(c).is_none()) {
            self.current = None;
        }
    }

    /// "Alles verwijderen" in Archief: every saved list. A list that is not
    /// saved yet stays, as it is not in Archief.
    pub fn delete_saved(&mut self) {
        self.last = self.highest();
        self.menus.retain(|m| !m.saved);
        if self.current.is_some_and(|c| self.get(c).is_none()) {
            self.current = None;
        }
    }

    /// Opens saved list `id` to work on: a copy becomes the current list,
    /// so the saved one stays as it is until Opslaan. The list that was
    /// current goes, as it is not saved (or is an earlier copy).
    pub fn open_copy(&mut self, id: u64) -> Option<u64> {
        let mut copy = self.get(id)?.clone();
        if let Some(old) = self.current.filter(|&c| c != id) {
            self.delete(Some(old));
        }
        copy.id = self.next_id();
        copy.saved = false;
        copy.source = Some(id);
        let copy_id = copy.id;
        self.menus.push(copy);
        self.current = Some(copy_id);
        Some(copy_id)
    }

    /// "Opslaan": the current list goes into Archief. A copy writes its
    /// recipes, shopping list and ticks back to the saved list it came
    /// from, if that is still there; otherwise it is saved as a new one.
    pub fn save_current(&mut self) {
        let Some(id) = self.current.take() else {
            return;
        };
        let Some(list) = self.get(id).cloned() else {
            return;
        };
        if list.recipes.is_empty() {
            self.delete(Some(id));
            return;
        }
        if let Some(saved) = list.source.and_then(|s| self.get_mut(s)) {
            saved.recipes = list.recipes;
            saved.items = list.items;
            saved.cupboard = list.cupboard;
            saved.version += 1;
            self.delete(Some(id));
        } else if let Some(m) = self.get_mut(id) {
            m.saved = true;
            m.source = None;
        }
    }

    /// The current list.
    pub fn current_mut(&mut self) -> Option<&mut Menu> {
        let id = self.current?;
        self.get_mut(id)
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
            recipes: Vec::new(),
            items: vec![item("Uien: 2"), item("Melk: 1 l")],
            cupboard: vec![item("Zout")],
            version: 0,
            saved: false,
            source: None,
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
                recipes: Vec::new(),
                items: Vec::new(),
                cupboard: Vec::new(),
                version: 0,
                saved: false,
                source: None,
            });
        }
        store.delete(Some(3));
        store.delete(None);
        store.save().unwrap();
        assert_eq!(Store::open(&folder).unwrap().next_id(), 4);
        std::fs::remove_dir_all(folder).unwrap();
    }
}

#[cfg(test)]
mod ticks {
    use super::*;

    fn items(lines: &[(&str, bool)]) -> Vec<Item> {
        lines
            .iter()
            .map(|(t, d)| Item {
                text: t.to_string(),
                done: *d,
            })
            .collect()
    }

    #[test]
    fn adding_unticks_changed_lines() {
        let old = items(&[("Uien: 500 g", true), ("Melk: 1 l", true)]);
        let new = items(&[
            ("Uien: 500 g + 1", false),
            ("Melk: 1 l", false),
            ("Ei: 2", false),
        ]);
        let done: Vec<bool> = carry_ticks(&old, new, false)
            .iter()
            .map(|i| i.done)
            .collect();
        assert_eq!(done, [false, true, false]);
    }

    #[test]
    fn removing_keeps_ticked_products() {
        let old = items(&[("Uien: 500 g + 1", true), ("Rijst: 300 g", false)]);
        let new = items(&[("Uien: 500 g", false), ("Rijst: 300 g", false)]);
        let done: Vec<bool> = carry_ticks(&old, new, true)
            .iter()
            .map(|i| i.done)
            .collect();
        assert_eq!(done, [true, false]);
    }
}
