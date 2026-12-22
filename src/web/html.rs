//! The HTML of the web app: plain pages in black and white for a phone,
//! with a row of buttons at the top and little JavaScript.

use crate::format::{Doc, capitalize};
use crate::source::Block;
use std::fmt::Write;

/// Escapes text for HTML.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Escapes text for a URL query or path part.
pub fn url(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => {
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

const STYLE: &str = r#"
*{box-sizing:border-box;-webkit-tap-highlight-color:transparent}
/* Our own pressed state instead of the browser's grey tap box, and a focus
   ring only for a keyboard, never after a tap. */
:focus{outline:none}
:focus-visible{outline:2px solid #000;outline-offset:2px}
/* No zoom on a fast double tap, e.g. on + and -; pinching to zoom still works. */
html,button,a,input,select,li{touch-action:manipulation}
body{margin:0;font:15px/1.3 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;color:#000;background:#fff;-webkit-text-size-adjust:100%}
nav{position:sticky;top:0;z-index:1;display:flex;background:#fff;border-bottom:1px solid #000}
nav a{flex:1 1 auto;text-align:center;padding:9px 6px;color:#000;text-decoration:none;font-weight:600}
nav a.on{background:#000;color:#fff}
main{max-width:40rem;margin:0 auto;padding:10px 14px 48px}
h1{font-size:1.3rem;line-height:1.2;margin:4px 0 2px}
h2{font-size:1.05rem;margin:14px 0 2px}
p{margin:6px 0}
.meta{color:#555;font-size:.9rem;margin:2px 0 8px}
.fout{border:1px solid #000;padding:8px 10px;margin:8px 0}
.knoppen{display:flex;flex-wrap:wrap;gap:6px;margin:8px 0}
.knop{display:inline-block;border:1px solid #000;border-radius:6px;background:#fff;color:#000;padding:6px 12px;font:inherit;text-decoration:none;cursor:pointer}
.knop:active,.knop.op-lijst:active{background:#000;color:#fff}
nav a:not(.on):active{background:#eee}
ul.lijst li:active,ul.receptlijst a:active,.geschiedenis a:active{background:#f2f2f2}
.knop.klein{padding:3px 9px;font-size:.9rem}
form.rij{display:inline}
ul.lijst{list-style:none;padding:0;margin:0;display:flex;flex-direction:column}
ul.lijst li{display:flex;gap:12px;align-items:center;min-height:44px;padding:8px 2px;border-bottom:1px solid #ddd;cursor:pointer;-webkit-user-select:none;user-select:none}
ul.lijst li .vak{flex:none;width:22px;height:22px;border:1.5px solid #000;border-radius:4px}
ul.lijst li.af{color:#999;text-decoration:line-through}
ul.lijst li.af .vak{background:#000}
ul.recepten{padding-left:0;list-style:none;margin:0}
ul.recepten li{display:flex;justify-content:space-between;align-items:center;gap:8px;padding:3px 0;border-bottom:1px solid #ddd}
ul.recepten a{color:#000}
ul.recept,ol.recept{margin:0;padding-left:22px}
ul.recept li,ol.recept li{margin:2px 0}
table.aantal{border-collapse:collapse;width:100%}
table.aantal td{padding:4px 0;border-bottom:1px solid #ddd;font-size:1.15rem;vertical-align:middle}
table.aantal td.getal{width:1%}
table.aantal .stapper{display:flex;gap:6px;align-items:center;justify-content:flex-end}
table.aantal .stapper>*{flex:none;box-sizing:border-box;width:42px;height:42px;margin:0;padding:0;border:1px solid #000;border-radius:6px;font:inherit;font-size:1.2rem;line-height:40px;text-align:center;-moz-appearance:textfield;appearance:textfield}
table.aantal input::-webkit-inner-spin-button,table.aantal input::-webkit-outer-spin-button{-webkit-appearance:none;margin:0}
.knoppen.helft{flex-wrap:nowrap}
.knoppen.helft>*{flex:1 1 0;min-width:0;padding-left:0;padding-right:0;text-align:center}
.knoppen.helft form .knop,.knoppen.helft div .knop{width:100%}
.knoppen.helft select{width:100%;height:35px;padding:0 30px 0 10px}
.knoppen.helft .knop{height:35px;display:flex;align-items:center;justify-content:center;white-space:nowrap;overflow:hidden}
/* A longer word for a moment, such as Gekopieerd, a little smaller so it fits. */
.knoppen.helft .knop.kort{font-size:.88rem;letter-spacing:-.01em}
.lijstknoppen{margin:8px 0 4px}
#menu-form{padding-top:6px}
.knop.op-lijst{background:#9fe09f}
p.leeg{margin:16px 0}
h2 #teller{font-weight:400;font-size:.9rem;margin-left:6px}
.lijstknoppen + ul.recepten{margin-top:12px}
.knop.icoon{width:42px;padding:0}
.knop.icoon svg,.prullenbak svg{width:28px;height:28px;stroke-width:1}
ul.receptlijst{list-style:none;margin:0;padding:0}
.zoek{display:block;box-sizing:border-box;width:100%;height:35px;margin:8px 0 4px;padding:0 10px;font:inherit;font-size:16px;border:1px solid #000;border-radius:6px;background:#fff;color:#000;-webkit-appearance:none;appearance:none}
.zoek:focus{outline:none;box-shadow:0 0 0 1px #000}
#treffers{margin-top:6px}
ul.receptlijst a{display:block;padding:10px 0;border-bottom:1px solid #ddd;color:#000;text-decoration:none}
table.aantal td:first-child{padding-left:8px}
ul.recepten .acties{display:flex;gap:6px;flex:none}
ul.recepten .acties .knop{height:42px;display:inline-flex;align-items:center;justify-content:center}
.knop.klein.prullenbak{width:42px;padding:0}

table.aantal td:last-child{padding-right:8px}
select{font:inherit;font-size:16px;height:46px;border:1px solid #000;border-radius:6px;padding:0 30px 0 10px;color:#000;flex:1;-webkit-appearance:none;appearance:none;background:#fff url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='8' viewBox='0 0 12 8'%3E%3Cpath d='M1 1.5 6 6.5 11 1.5' fill='none' stroke='%23000' stroke-width='1.5'/%3E%3C/svg%3E") no-repeat right 10px center}
.geschiedenis .rij{display:flex;align-items:center;gap:10px;border-bottom:1px solid #ddd}
/* A line only between two items: never under the last one. */
ul.lijst li:last-child,ul.recepten li:last-child,table.aantal tr:last-child td,ul.receptlijst li:last-child a,.geschiedenis .rij:last-child{border-bottom:0}
/* Menu: the buttons under the counters, within reach of a thumb. */
.menuknoppen{margin:14px 0 4px}
.geschiedenis a{flex:1;display:block;color:#000;text-decoration:none;padding:9px 0}
.prullenbak{width:42px;height:42px;padding:0;display:flex;align-items:center;justify-content:center}
table.aantal input.gekozen{background:#9fe09f}
"#;

/// A whole page with the button row on top; `tab` marks the active button.
pub fn page(title: &str, tab: &str, body: &str) -> String {
    let mut nav = String::new();
    for (href, name) in [
        ("/recept", "Recept"),
        ("/menu", "Menu"),
        ("/lijst", "Lijst"),
        ("/geschiedenis", "Geschiedenis"),
    ] {
        let on = if name == tab { " class=\"on\"" } else { "" };
        let _ = write!(nav, "<a href=\"{href}\"{on}>{name}</a>");
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"nl\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<meta name=\"theme-color\" content=\"#ffffff\">\
<link rel=\"manifest\" href=\"/manifest.webmanifest\">\
<link rel=\"icon\" href=\"/icoon.svg\">\
<link rel=\"apple-touch-icon\" href=\"/icoon.png\">\
<title>{} · Kookboek</title><style>{STYLE}</style></head>\
<body><nav>{nav}</nav><main>{body}</main><script>{FAST}</script></body></html>",
        esc(title)
    )
}

/// A recipe: a row with "Terug" to `back` and a button posting to
/// `toggle`: white "Toevoegen", or green "Op de lijst" when the recipe is on
/// the list, which takes it off again. Each takes half the width. Then the
/// title, the grey line and the sections.
pub fn recipe(doc: &Doc, back: &str, toggle: &str, on_list: bool) -> String {
    let (class, label) = if on_list {
        ("knop op-lijst", "✓ Op de lijst")
    } else {
        ("knop", "Toevoegen")
    };
    let add = format!(
        "<form class=\"rij\" method=\"post\" action=\"{}\"><button class=\"{class}\">{label}</button></form>",
        esc(toggle)
    );
    let mut out = format!(
        "<div class=\"knoppen helft\"><a class=\"knop\" href=\"{}\">← Terug</a>{add}</div><h1>{}</h1>",
        esc(back),
        esc(&doc.title)
    );
    for line in &doc.meta {
        let _ = write!(out, "<div class=\"meta\">{}</div>", esc(line));
    }
    for section in &doc.sections {
        if !section.heading.is_empty() {
            let _ = write!(out, "<h2>{}</h2>", esc(&section.heading));
        }
        for block in &section.blocks {
            match block {
                Block::Paragraph(p) => {
                    let _ = write!(out, "<p>{}</p>", esc(p));
                }
                Block::Numbered(items) | Block::Bullets(items) => {
                    let tag = if matches!(block, Block::Numbered(_)) {
                        "ol"
                    } else {
                        "ul"
                    };
                    let _ = write!(out, "<{tag} class=\"recept\">");
                    for item in items {
                        let _ = write!(out, "<li>{}</li>", esc(item));
                    }
                    let _ = write!(out, "</{tag}>");
                }
            }
        }
    }
    out
}

/// The name of a chapter or subheading, e.g. "Dressings en dips".
pub fn group_name(group: &str, chapters: &[String]) -> String {
    if chapters.iter().any(|c| c == group) {
        crate::lang::DUTCH.chapter_title(group)
    } else {
        capitalize(group)
    }
}

/// A recipe in a list: file name, name, and whether it is in season now.
pub struct Choice {
    pub file: String,
    pub name: String,
    pub in_season: bool,
}

/// The choice of all recipes, a chapter or a subheading on the left half;
/// choosing one shows its recipes at once. Reset on the right half goes
/// back to all recipes.
pub fn group_select(chapters: &[String], subheadings: &[String], current: Option<&str>) -> String {
    let mut out = String::from(
        "<div class=\"knoppen helft lijstknoppen\"><form method=\"get\" action=\"/recept\"><select name=\"groep\" onchange=\"this.form.requestSubmit()\"><option value=\"\">Alle recepten</option>",
    );
    for (label, list) in [("Hoofdstukken", chapters), ("Tussenkopjes", subheadings)] {
        let _ = write!(out, "<optgroup label=\"{label}\">");
        for g in list {
            let on = if current == Some(g.as_str()) {
                " selected"
            } else {
                ""
            };
            let _ = write!(
                out,
                "<option value=\"{}\"{on}>{}</option>",
                esc(g),
                esc(&group_name(g, chapters))
            );
        }
        out.push_str("</optgroup>");
    }
    // Reset: back to all recipes.
    out.push_str("</select></form><a class=\"knop\" href=\"/recept\">Reset</a></div>");
    out
}

/// Recipes as links, in sections with an optional heading. `query` is added
/// to each link, so "Terug" on the recipe returns to this list.
pub fn recipe_list(sections: &[(Option<String>, Vec<Choice>)], query: &str) -> String {
    // The search field; while it holds text, the hits replace the sections.
    let mut out = String::from(
        "<input type=\"search\" id=\"zoek\" class=\"zoek\" placeholder=\"Zoeken\" aria-label=\"Recepten zoeken\" autocomplete=\"off\" autocorrect=\"off\" autocapitalize=\"off\" spellcheck=\"false\" enterkeyhint=\"search\">\
<ul class=\"receptlijst\" id=\"treffers\" hidden></ul><p class=\"leeg\" id=\"niets\" hidden>Geen recepten gevonden.</p><div id=\"alles\">",
    );
    for (heading, choices) in sections {
        if let Some(h) = heading {
            let _ = write!(out, "<h2>{}</h2>", esc(h));
        }
        out.push_str("<ul class=\"receptlijst\">");
        for c in choices {
            let season = if c.in_season {
                ""
            } else {
                " <span class=\"meta\">buiten het seizoen</span>"
            };
            let _ = write!(
                out,
                "<li><a href=\"/recept/{}{query}\" data-naam=\"{}\">{}{season}</a></li>",
                url(&c.file),
                esc(&c.name),
                esc(&c.name)
            );
        }
        out.push_str("</ul>");
    }
    out.push_str("</div>");
    out.push_str(SEARCH);
    out
}

/// Fuzzy search on Recept, in the phone, over the recipes on the page.
/// Accents and capitals do not matter. Names that start with the text come
/// first, then names with a word that starts with it, then (from two
/// letters on) the text anywhere. From three letters on, the letters may also be spread out
/// within one word that starts with the first letter ("hspt" finds
/// Hutspot), and from four letters on one typo is forgiven ("hustpot").
/// Several words must each match. The text is kept while the tab is open,
/// so it is still there after Terug; Reset empties it.
const SEARCH: &str = r#"<script>
(function(){
  const input = document.getElementById('zoek');
  if (!input) return;
  const hits = document.getElementById('treffers');
  const none = document.getElementById('niets');
  const all = document.getElementById('alles');
  const KEY = 'recept-zoek';
  const plain = function(t){ return t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase(); };
  const seen = new Set();
  const recipes = [];
  all.querySelectorAll('a[data-naam]').forEach(function(a){
    if (seen.has(a.getAttribute('href'))) return;
    seen.add(a.getAttribute('href'));
    recipes.push({a: a, name: plain(a.dataset.naam)});
  });
  // Edit distance with swaps of two letters, to forgive one typo.
  function distance(a, b) {
    const d = [];
    for (let i = 0; i <= a.length; i++) { d[i] = [i]; }
    for (let j = 0; j <= b.length; j++) { d[0][j] = j; }
    for (let i = 1; i <= a.length; i++) for (let j = 1; j <= b.length; j++) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1;
      d[i][j] = Math.min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + cost);
      if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) d[i][j] = Math.min(d[i][j], d[i - 2][j - 2] + 1);
    }
    return d[a.length][b.length];
  }
  // Lower is better; -1 is no match.
  function score(word, name) {
    if (name.startsWith(word)) return 0;
    const words = name.split(/[^a-z0-9]+/);
    if (words.some(function(w){ return w.startsWith(word); })) return 1;
    if (word.length >= 2 && name.includes(word)) return 2;
    // Letters spread out: from three letters on, within one word that
    // starts with the first letter, with few letters skipped.
    if (word.length >= 3) {
      for (const w of words) {
        if (w[0] !== word[0]) continue;
        let at = 0, spread = 0;
        for (const ch of word.slice(1)) {
          const next = w.indexOf(ch, at + 1);
          if (next < 0) { at = -1; break; }
          spread += next - at - 1;
          at = next;
        }
        if (at >= 0 && spread <= 3) return 3 + spread / 10;
      }
    }
    if (word.length >= 4) {
      const best = Math.min.apply(null, words.map(function(w){
        return Math.min(distance(word, w.slice(0, word.length)), distance(word, w));
      }));
      if (best <= 1) return 5;
    }
    return -1;
  }
  function show() {
    const text = plain(input.value.trim());
    sessionStorage.setItem(KEY, input.value);
    if (!text) { hits.hidden = true; none.hidden = true; all.hidden = false; hits.replaceChildren(); return; }
    const words = text.split(/\s+/);
    const found = [];
    recipes.forEach(function(r){
      let total = 0;
      for (const w of words) { const s = score(w, r.name); if (s < 0) return; total += s; }
      found.push({r: r, total: total});
    });
    found.sort(function(x, y){ return x.total - y.total || x.r.name.localeCompare(y.r.name); });
    hits.replaceChildren.apply(hits, found.map(function(f){
      const li = document.createElement('li');
      li.appendChild(f.r.a.cloneNode(true));
      return li;
    }));
    all.hidden = true;
    hits.hidden = found.length === 0;
    none.hidden = found.length > 0;
  }
  input.addEventListener('input', show);
  input.addEventListener('keydown', function(e){ if (e.key === 'Enter') input.blur(); });
  // Reset also empties the search.
  document.querySelectorAll('a.knop[href="/recept"]').forEach(function(a){
    a.addEventListener('pointerdown', function(){ sessionStorage.removeItem(KEY); });
    a.addEventListener('click', function(){ sessionStorage.removeItem(KEY); input.value = ''; show(); });
  });
  // A page kept in memory may still hold an earlier search: start clean.
  input.value = sessionStorage.getItem(KEY) || '';
  show();
})();
</script>"#;

/// Makes the app feel faster over a slow connection, without changing what
/// any page does:
/// - the four tabs are loaded in the background when the app opens and kept
///   in memory, so a tab shows at once, without the network; Lijst and
///   Geschiedenis are fetched again in the background after every change;
/// - pages already seen, such as recipes, are kept too, also for "back";
/// - a tab or a black button reacts as soon as a finger touches it, not
///   when it lets go; a link in a list starts loading on touch and opens on
///   release, so scrolling over a list still works;
/// - a button that changes something (Toevoegen, the bin, reroll, Menu)
///   gets the new page in one round trip and swaps it in without reloading.
///
/// If anything fails, the browser simply loads the page the normal way.
const FAST: &str = r#"
(function(){
  if (window.kookboekSnel) return;
  window.kookboekSnel = true;
  const TABS = ['/recept', '/menu', '/lijst', '/geschiedenis'];
  const LIVE = ['/lijst', '/geschiedenis'];
  const kept = new Map(), loading = new Map();
  let touched = 0;
  function key(url) { const u = new URL(url, location.href); return u.pathname + u.search; }
  function fetchPage(url, options) {
    const o = options || {};
    o.headers = Object.assign({'x-kookboek': '1'}, o.headers || {});
    o.credentials = 'same-origin';
    return fetch(url, o).then(function(r){
      if (!r.ok && r.status !== 404) throw new Error(r.status);
      return r.text().then(function(html){ return {html: html, to: r.headers.get('x-locatie') || r.url}; });
    });
  }
  function keep(url, page) {
    kept.set(key(url), page);
    kept.set(key(page.to), page);
    return page;
  }
  // Loads a page into memory; one request at a time per page.
  function load(url) {
    const k = key(url);
    if (!loading.has(k)) {
      loading.set(k, fetchPage(url).then(function(p){ return keep(url, p); })
        .finally(function(){ loading.delete(k); }));
    }
    return loading.get(k);
  }
  function quietly(urls) { urls.forEach(function(u){ load(u).catch(function(){}); }); }
  let soon = 0;
  function refreshLive() {
    clearTimeout(soon);
    soon = setTimeout(function(){ quietly(LIVE.filter(function(u){ return u !== location.pathname; })); }, 600);
  }
  function swap(page, push, fromForm) {
    const doc = new DOMParser().parseFromString(page.html, 'text/html');
    const main = doc.querySelector('main'), nav = doc.querySelector('nav');
    if (!main || !nav) throw new Error('geen pagina');
    // Keep the page we leave as it is now, ticks included; not after a
    // form, whose buttons are disabled while it is sent.
    if (!fromForm) keep(location.href, {html: '<!DOCTYPE html>' + document.documentElement.outerHTML, to: location.href});
    const to = new URL(page.to, location.href);
    const samePage = to.pathname === location.pathname;
    document.title = doc.title;
    document.querySelector('nav').replaceWith(nav);
    document.querySelector('main').replaceWith(main);
    main.querySelectorAll('script').forEach(function(old){
      const s = document.createElement('script');
      s.textContent = old.textContent;
      old.replaceWith(s);
    });
    const here = to.pathname + to.search;
    if (push && !samePage) history.pushState({}, '', here); else history.replaceState({}, '', here);
    if (!samePage) window.scrollTo(0, 0);
    quietly(TABS.filter(function(t){ return !kept.has(t); }));
  }
  // Shows a page: from memory at once if it is there, else from the network.
  // Lijst and Geschiedenis from memory are checked again, and replaced only
  // if they changed and nothing was touched in the meantime.
  function go(url, push) {
    const k = key(url), page = kept.get(k);
    if (page) {
      try { swap(page, push); } catch (e) { location.href = url; return; }
      const path = new URL(url, location.href).pathname;
      if (LIVE.indexOf(path) >= 0) {
        const shown = Date.now();
        fetchPage(url).then(function(fresh){
          keep(url, fresh);
          if (fresh.html !== page.html && key(location.href) === k && touched < shown) swap(fresh, false);
        }).catch(function(){});
      }
      return;
    }
    load(url).then(function(p){ swap(p, push); }).catch(function(){ location.href = url; });
  }
  function inApp(a) {
    return a && a.origin === location.origin && !a.target && a.getAttribute('href').charAt(0) === '/';
  }
  // iPhones only show :active (a button turning black) with a touch listener.
  document.addEventListener('touchstart', function(){}, {passive: true});
  document.addEventListener('pointerdown', function(e){
    touched = Date.now();
    if (e.button !== 0) return;
    const a = e.target.closest('a');
    if (!inApp(a)) return;
    if (a.closest('nav') || a.classList.contains('vol')) {
      a.dataset.al = '1';
      go(a.href, true);
    } else if (!kept.has(key(a.href))) {
      load(a.href).catch(function(){});
    }
  });
  document.addEventListener('click', function(e){
    const a = e.target.closest('a');
    if (!inApp(a) || e.defaultPrevented || e.metaKey || e.ctrlKey) return;
    e.preventDefault();
    if (a.dataset.al) { delete a.dataset.al; return; }
    go(a.href, true);
  });
  // Forms: one round trip, no reload. A form that asks first (confirm)
  // and is cancelled is left alone.
  document.addEventListener('submit', function(e){
    const form = e.target;
    if (e.defaultPrevented) return;
    e.preventDefault();
    const data = new URLSearchParams(new FormData(form));
    if ((form.getAttribute('method') || 'get').toLowerCase() === 'post') {
      // Only the button that sends, not + and - on the Menu page.
      form.querySelectorAll('button:not([type=button])').forEach(function(b){ b.disabled = true; });
      // The list changes: what is kept of it is out of date.
      LIVE.forEach(function(u){ kept.delete(u); });
      // Kept recipes may say Toevoegen or Op de lijst wrongly now.
      Array.from(kept.keys()).forEach(function(k){ if (k.indexOf('/recept/') === 0) kept.delete(k); });
      kept.delete(key(location.href));
      fetchPage(form.action, {method: 'POST', body: data})
        .then(function(page){ keep(page.to, page); swap(page, true, true); refreshLive(); })
        .catch(function(){ form.submit(); });
    } else {
      go(form.action + '?' + data.toString(), true);
    }
  });
  window.addEventListener('popstate', function(){ go(location.href, false); });
  // A tick on the list was saved: refresh the kept Geschiedenis.
  window.addEventListener('kookboek-wijziging', refreshLive);
  // Load the other tabs once the page is there.
  setTimeout(function(){ quietly(TABS.filter(function(t){ return t !== location.pathname; })); }, 300);
})();
"#;

/// "Kopiëren" on Lijst: copies the recipes and the shopping list as text,
/// ready to paste into WhatsApp, in the order of the app, with ticked items
/// struck through (`~...~`) and headings in bold (`*...*`). The clipboard
/// API only works over HTTPS, so over plain HTTP a hidden text field is
/// selected and copied instead, which phones still allow.
pub const SHARE: &str = r#"<script>
(function(){
  const button = document.getElementById('kopieren');
  if (!button) return;
  function text() {
    const lines = ['*Boodschappenlijst*', '', '*Recepten*'];
    document.querySelectorAll('ul.recepten a').forEach(function(a){ lines.push('- ' + a.textContent.trim()); });
    function section(title, prefix) {
      const rows = document.querySelectorAll('li[data-k^="' + prefix + '"]');
      if (!rows.length) return;
      lines.push('', '*' + title + '*');
      rows.forEach(function(li){
        const t = li.textContent.trim();
        lines.push('- ' + (li.classList.contains('af') ? '~' + t + '~' : t));
      });
    }
    section('Boodschappen', 'b');
    section('Naar smaak', 'v');
    return lines.join('\n');
  }
  function copyOld(t) {
    const area = document.createElement('textarea');
    area.value = t;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.top = '0';
    area.style.opacity = '0';
    area.style.fontSize = '16px';
    document.body.appendChild(area);
    area.focus();
    area.setSelectionRange(0, t.length);
    let ok = false;
    try { ok = document.execCommand('copy'); } catch (e) {}
    area.remove();
    return ok;
  }
  function done(ok) {
    button.textContent = ok ? 'Gekopieerd ✓' : 'Lukt niet';
    button.classList.add('kort');
    setTimeout(function(){ button.textContent = 'Kopiëren'; button.classList.remove('kort'); }, 2000);
  }
  button.addEventListener('click', function(){
    const t = text();
    if (navigator.clipboard && window.isSecureContext) {
      navigator.clipboard.writeText(t).then(function(){ done(true); }, function(){ done(copyOld(t)); });
    } else {
      done(copyOld(t));
    }
  });
})();
</script>"#;

/// Keeps the screen on while a page is open: the Wake Lock API where the
/// browser allows it (only over HTTPS), otherwise a tiny silent video that
/// plays in a loop, which also keeps phones awake.
pub const STAY_AWAKE: &str = r#"<video id="wakker" src="/wakker.mp4" muted playsinline loop
style="position:fixed;bottom:0;left:0;width:1px;height:1px;opacity:.01;pointer-events:none"></video>
<script>
(function(){
  const video = document.getElementById('wakker');
  async function awake() {
    if ('wakeLock' in navigator && window.isSecureContext) {
      try { await navigator.wakeLock.request('screen'); return; } catch (e) {}
    }
    video.play().catch(function(){});
  }
  awake();
  document.addEventListener('click', awake, {once: true});
  document.onvisibilitychange = function(){
    if (document.visibilityState === 'visible') awake();
  };
})();
</script>"#;

/// Ticking off items: the change shows at once, is kept on the phone, and
/// is sent to the server; what could not be sent yet is sent again later,
/// for when the connection drops in the supermarket.
pub fn tick_script(id: u64, version: u32) -> String {
    format!(
        r#"<script>
(function(){{
  const id = {id}, version = {version}, key = 'vinkjes-' + id + '-' + version;
  let waiting = JSON.parse(localStorage.getItem(key) || '{{}}');
  const rows = document.querySelectorAll('li[data-k]');
  const counter = document.getElementById('teller');
  function keep() {{ localStorage.setItem(key, JSON.stringify(waiting)); }}
  function count() {{
    const done = document.querySelectorAll('li[data-k].af').length;
    if (counter) counter.textContent = done + ' van ' + rows.length + ' afgevinkt';
  }}
  async function send() {{
    for (const [k, done] of Object.entries(waiting)) {{
      try {{
        const r = await fetch('/lijst/' + id + '/vink', {{
          method: 'POST',
          headers: {{'Content-Type': 'application/json'}},
          body: JSON.stringify({{k: k, af: done, v: version}})
        }});
        if ((r.ok || r.status === 404 || r.status === 409) && waiting[k] === done) {{ delete waiting[k]; keep(); }}
        if (r.ok) window.dispatchEvent(new Event('kookboek-wijziging'));
      }} catch (e) {{ return; }}
    }}
  }}
  rows.forEach(function(li){{
    if (li.dataset.k in waiting) li.classList.toggle('af', waiting[li.dataset.k]);
    li.addEventListener('click', function(){{
      const done = !li.classList.contains('af');
      li.classList.toggle('af', done);
      waiting[li.dataset.k] = done;
      keep(); count(); send();
    }});
  }});
  count(); send();
  // Pages are swapped in without reloading: replace, not add, the timers.
  window.ononline = send;
  clearInterval(window.vinkTimer);
  window.vinkTimer = setInterval(send, 15000);
}})();
</script>"#
    )
}

/// The + and - buttons next to the numbers on the Menu form; a number
/// above 0 turns its box green.
pub const STEPPERS: &str = r#"<script>
(function(){
  // The numbers are kept on the phone while you look around in other
  // tabs, and cleared once they are used with "Toevoegen aan lijst".
  const KEY = 'menu-aantallen';
  let saved = {};
  try { saved = JSON.parse(localStorage.getItem(KEY) || '{}'); } catch (e) {}
  const inputs = document.querySelectorAll('table.aantal input');
  function mark(input) {
    input.classList.toggle('gekozen', (parseInt(input.value) || 0) > 0);
  }
  function save() {
    const now = {};
    inputs.forEach(function(i){ const n = parseInt(i.value) || 0; if (n > 0) now[i.name] = n; });
    localStorage.setItem(KEY, JSON.stringify(now));
  }
  inputs.forEach(function(input){
    if (saved[input.name]) input.value = saved[input.name];
    mark(input);
    input.addEventListener('input', function(){ mark(input); save(); });
  });
  document.querySelectorAll('button[data-stap]').forEach(function(b){
    b.addEventListener('click', function(){
      const input = document.getElementById(b.dataset.veld);
      input.value = Math.max(0, Math.min(99, (parseInt(input.value) || 0) + parseInt(b.dataset.stap)));
      mark(input);
      save();
    });
  });
  const form = inputs.length ? inputs[0].form : null;
  if (form) form.addEventListener('submit', function(){ localStorage.removeItem(KEY); });
  // Reset: all numbers back to 0.
  const reset = document.getElementById('menu-reset');
  if (reset) reset.addEventListener('click', function(){
    inputs.forEach(function(i){ i.value = 0; mark(i); });
    localStorage.removeItem(KEY);
  });
})();
</script>"#;

/// A die showing three: another random recipe in its place.
pub const REROLL: &str = r##"<svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><rect x="3.5" y="3.5" width="17" height="17" rx="3.5"/><circle cx="8.5" cy="8.5" r="1.4" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.4" fill="currentColor" stroke="none"/><circle cx="15.5" cy="15.5" r="1.4" fill="currentColor" stroke="none"/></svg>"##;

/// A bin, for deleting from the history.
pub const BIN: &str = r##"<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14M10 11v6M14 11v6"/></svg>"##;
