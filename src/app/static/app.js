// Starts the app: the Rust code (WebAssembly) gets the recipes and the
// lists from the phone's storage. Every tap goes to it, and the page it
// gives back is shown. The address of a page comes after the #, e.g.
// #/recept/hutspot, so the app works offline and from any folder.
import init, { Kookboek } from './kookboek.js';

const KEY = 'kookboek-lijsten';
let app;

// A tap: the lists are stored again when they changed.
function tap(method, target, form) {
  const answer = app.tik(method, target, form || '');
  if (answer.gewijzigd) localStorage.setItem(KEY, app.lijsten());
  return answer;
}

function here() {
  return location.hash.slice(1) || '/recept';
}

// Shows an answer; where it says to go somewhere else, that page instead.
function show(answer, target, push) {
  for (let i = 0; answer.naar && i < 5; i++) {
    target = answer.naar;
    answer = tap('GET', target);
  }
  const before = here().split('?')[0];
  const page = document.createElement('template');
  page.innerHTML = answer.html;
  document.title = answer.titel ? answer.titel + ' · Kookboek' : 'Kookboek';
  document.querySelector('nav').replaceWith(page.content.querySelector('nav'));
  document.querySelector('main').replaceWith(page.content.querySelector('main'));
  // The page's own scripts, e.g. for ticking off, run now.
  document.querySelectorAll('main script').forEach(function(old){
    const script = document.createElement('script');
    script.textContent = old.textContent;
    old.replaceWith(script);
  });
  const samePage = target.split('?')[0] === before;
  if (push && !samePage) history.pushState(null, '', '#' + target);
  else history.replaceState(null, '', '#' + target);
  if (!samePage) window.scrollTo(0, 0);
}

function open(target, push) {
  show(tap('GET', target), target, push);
}

document.addEventListener('click', function(e){
  const a = e.target.closest('a');
  if (!a || e.defaultPrevented || e.metaKey || e.ctrlKey || a.target) return;
  const href = a.getAttribute('href') || '';
  if (href.charAt(0) !== '/') return;
  e.preventDefault();
  open(href, true);
});

// A form that asks first (confirm) and is cancelled is left alone.
document.addEventListener('submit', function(e){
  if (e.defaultPrevented) return;
  e.preventDefault();
  const form = e.target;
  const data = new URLSearchParams(new FormData(form)).toString();
  const action = form.getAttribute('action') || here();
  if ((form.getAttribute('method') || 'get').toLowerCase() === 'post') {
    show(tap('POST', action, data), action, true);
  } else {
    open(action + (data ? '?' + data : ''), true);
  }
});

window.addEventListener('popstate', function(){ open(here(), false); });

// For the ticks on Lijst (see html::tick_script).
window.kookboek = {
  vink: function(id, key, done){
    tap('POST', '/lijst/' + id + '/vink', 'k=' + encodeURIComponent(key) + '&af=' + (done ? 1 : 0));
  },
};

async function start() {
  try {
    await init();
    const recipes = await (await fetch('recepten.json')).text();
    try {
      app = new Kookboek(recipes, localStorage.getItem(KEY) || '');
    } catch (e) {
      // Lists that cannot be read are kept aside, and the app starts
      // without them.
      localStorage.setItem(KEY + '-onleesbaar', localStorage.getItem(KEY) || '');
      localStorage.removeItem(KEY);
      app = new Kookboek(recipes, '');
    }
  } catch (e) {
    document.querySelector('main').innerHTML = '<h1>Er ging iets mis</h1><div class="fout"></div>';
    document.querySelector('.fout').textContent = String(e);
    return;
  }
  open(here(), false);
}

start();

// Ask the phone not to clear the lists when it runs out of space.
if (navigator.storage && navigator.storage.persist) navigator.storage.persist().catch(function(){});

// Offline and updates: the service worker keeps the app on the phone. When
// a new version has arrived, the app loads it the next time it comes back
// on screen; until then it looks for one each time it does.
if ('serviceWorker' in navigator) {
  // The first service worker taking over is no update; a later one is.
  let worker = navigator.serviceWorker.controller;
  let fresh = false;
  navigator.serviceWorker.addEventListener('controllerchange', function(){
    if (worker) fresh = true;
    worker = navigator.serviceWorker.controller;
  });
  navigator.serviceWorker.register('sw.js').then(function(registration){
    document.addEventListener('visibilitychange', function(){
      if (document.visibilityState !== 'visible') return;
      if (fresh) location.reload();
      else registration.update().catch(function(){});
    });
  }).catch(function(){});
}
