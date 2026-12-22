//! The app in the browser: `app.js` makes a `Kookboek` with the recipes
//! and the stored lists, sends it every tap, shows the page it gives back
//! and stores the lists again when they changed.

use super::{App, Clock, LocalTime, Reply};
use wasm_bindgen::prelude::*;

/// The browser's clock and dice.
struct Browser;

impl Clock for Browser {
    fn now(&self) -> i64 {
        (js_sys::Date::now() / 1000.0) as i64
    }

    fn local(&self, seconds: i64) -> LocalTime {
        let t = js_sys::Date::new(&JsValue::from_f64(seconds as f64 * 1000.0));
        LocalTime {
            // getDay() counts from Sunday.
            weekday: (t.get_day() as usize + 6) % 7,
            day: t.get_date(),
            month: t.get_month() + 1,
            hour: t.get_hours(),
            minute: t.get_minutes(),
        }
    }

    fn random(&self) -> u64 {
        let part = || (js_sys::Math::random() * 4_294_967_296.0) as u64;
        part() << 32 | part()
    }
}

#[wasm_bindgen]
pub struct Kookboek(App);

/// The answer to a tap, for `app.js`.
#[wasm_bindgen(getter_with_clone)]
pub struct Antwoord {
    pub titel: String,
    pub html: String,
    /// Where to go instead, or empty.
    pub naar: String,
    /// The lists changed: store `lijsten()` again.
    pub gewijzigd: bool,
}

#[wasm_bindgen]
impl Kookboek {
    /// `recepten` is `recepten.json`, `lijsten` what `lijsten()` gave last
    /// time, or empty.
    #[wasm_bindgen(constructor)]
    pub fn new(recepten: &str, lijsten: &str) -> Result<Kookboek, JsError> {
        App::new(recepten, lijsten)
            .map(Kookboek)
            .map_err(|e| JsError::new(&format!("{e:#}")))
    }

    /// A tap: `methode` GET or POST, `doel` e.g. `/recept/hutspot`, the
    /// form's fields in `formulier`.
    pub fn tik(&mut self, methode: &str, doel: &str, formulier: &str) -> Antwoord {
        let Reply {
            title,
            html,
            location,
            changed,
        } = self.0.handle(methode, doel, formulier, &Browser);
        Antwoord {
            titel: title,
            html,
            naar: location.unwrap_or_default(),
            gewijzigd: changed,
        }
    }

    /// The lists as JSON, to store.
    pub fn lijsten(&self) -> String {
        self.0.lists()
    }
}
