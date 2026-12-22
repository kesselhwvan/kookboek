# Bijdragen

Dit is een persoonlijk kookboek, maar suggesties zijn welkom. Open een issue om een recept voor te stellen of een fout te melden, of een pull request om zelf een recept toe te voegen of aan te passen.

## Een recept toevoegen

1. Kopieer `recepten/template/template.md` naar de map van het hoofdstuk, bijvoorbeeld `recepten/soepen/`. De map bepaalt het hoofdstuk.
2. Noem het bestand naar het recept, in kleine letters met streepjes, bijvoorbeeld `rodelinzensoep.md`. Elke bestandsnaam moet uniek zijn over alle hoofdstukken.
3. Vul de velden bovenaan en de secties eronder in, en haal weg wat je niet nodig hebt. De template legt elk veld uit, met alle mogelijke diëten en hoe je tijd en seizoen schrijft.
4. Zet `categorie:` op een tussenkopje binnen het hoofdstuk, zoals `pasta` in `diner`, of laat het weg.
5. Schrijf elk ingrediënt op één regel:

   ```yaml
   - {product: ui, hoeveelheid: 500 g, bereiding: gesnipperd, opmerking: optioneel}
   ```

   `product` is één ding in het enkelvoud (`ui`, niet `uien`), zodat gelijke producten optellen in het boodschappenlijstje van `plan`; het boek zet er waar nodig het meervoud van ("500 g uien"). Een soort hoort in `opmerking`, zoals `{product: aardappel, opmerking: kruimig}`. `hoeveelheid` is een getal met eventueel een eenheid (`2`, `1/2`, `1.5 l`, `2 teentjes`). `bereiding` komt na een komma, `opmerking` tussen haakjes, zoals `naar smaak` of `optioneel`. Alleen `product` is verplicht. Zet een waarde met een komma of dubbele punt tussen dubbele aanhalingstekens. Een nieuw telbaar product heeft zijn meervoud nodig in `PLURALS` in `src/ingredient.rs`; het bouwen van het boek waarschuwt als dat ontbreekt.
6. Alles is in het Nederlands, ook de veldnamen. De secties zijn Beschrijving, Bereiding, Tips en Variaties. Laat accenten weg in receptnamen (`pina colada`, niet `piña colada`) en gebruik geen verkleinwoorden in de benodigdheden (`steelpan`, niet `steelpannetje`).
7. Bouw het boek en kijk of het recept er goed uitziet (zie [Het boek bouwen](#het-boek-bouwen)).
8. Open een pull request.

Recepten worden vanzelf gesorteerd op categorie en titel; de bestandsnaam doet er niet toe.

## Conceptrecepten nakijken

`recepten/concepten/` bevat recepten die nog niet zijn nagekeken, in dezelfde hoofdstukmappen als het boek, bijvoorbeeld `recepten/concepten/soepen/`. Ze staan niet in het boek. Keur je er een goed, verplaats het bestand dan naar dezelfde hoofdstukmap in `recepten/`.

Alle conceptrecepten in een eigen PDF:

```bash
cargo run -- draft  # maakt concepten.pdf
```

## Ontwikkeling

Een klein Rust-programma leest de recepten in `recepten/` en maakt er één PDF van, `kookboek.pdf`, met klikbare inhoudsopgaven. Het zet de Nederlandse velden ook om naar schema.org JSON-LD.

### Installatie

Installeer Rust met [rustup](https://rustup.rs). De code gebruikt editie 2024, dus Rust 1.85 of nieuwer.

```bash
git clone https://github.com/kesselhwvan/kookboek.git
cd kookboek
```

### Het boek bouwen

```bash
cargo run -- make                 # maak kookboek.pdf in deze map
cargo run -- make -o ~/Desktop    # of ergens anders
cargo run -- draft                # maak concepten.pdf van recepten/concepten/
cargo run -- list                 # toon alle recepten
cargo run -- show rodelinzensoep  # toon één recept, op bestandsnaam
cargo run -- jsonld               # schrijf per recept een schema.org JSON-LD-bestand naar jsonld/
cargo run -- plan diner 2         # kies 2 willekeurige diners en maak één boodschappenlijst
cargo run -- plan diner 3 ontbijt 2 -o weekmenu.md  # meerdere hoofdstukken, opgeslagen in een bestand
cargo run -- plan diner 2 --seed 7                  # hetzelfde menu nog eens
cargo run -- plan cocktails 4                       # een tussenkopje in plaats van een hoofdstuk
```

`plan` kiest alleen recepten die in de huidige maand in het seizoen zijn (veld `seizoen`). Het telt ingrediënten met hetzelfde `product` op: gelijke eenheden tot één totaal (grammen en milliliters worden vanaf 1000 kilo's en liters), andere eenheden met een plus, zoals "Uien: 500 g + 1". Wat alleen naar smaak is, zoals zout, staat apart om in de voorraadkast te controleren. In plaats van een hoofdstuk (een mapnaam in `recepten/`) kun je een tussenkopje (`categorie`) geven, zoals `plan cocktails 4` of `plan pasta 1`.

De eerste build duurt even; daarna gaat het snel.

### De code controleren

```bash
cargo clippy  # controleer de code op waarschuwingen voor je een pull request opent
cargo clippy --lib --target wasm32-unknown-unknown --no-default-features --features app  # ook de app
```

### De app

De app toont de recepten op je telefoon, met vier tabbladen. Recept: zoek een recept op en zet het met Toevoegen op je lijst. Menu: zet willekeurige diners van het seizoen op je lijst. Lijst: de recepten op je lijst, elk te wisselen of weg te halen, en één boodschappenlijst om af te vinken; Opslaan zet de lijst in Archief en begint een nieuwe, Verwijderen gooit de lijst weg. Op Menu staan Reset (alle aantallen op 0) en Toevoegen onder de aantallen. Op Recept zet Reset de keuze terug op alle recepten en maakt het zoekveld leeg; het zoekveld vult aan vanaf het begin van een woord in de naam ("hu" vindt Hugo en Hutspot, "pesto" vindt Pasta pesto), binnen de gekozen groep. Archief: alleen lijsten die met Opslaan zijn bewaard, om weer te openen of te verwijderen; een lijst van Menu of Recept staat er pas in na Opslaan. Een lijst uit Archief openen geeft een kopie op Lijst: wijzigingen komen pas in Archief na Opslaan, en opnieuw openen geeft de opgeslagen versie terug.

De app draait helemaal in de browser, ook zonder internet. Elke release zet hem op GitHub Pages. Open hem één keer en zet hem op je beginscherm: op een iPhone in Safari met Delen, "Zet op beginscherm", op Android in Chrome met "App installeren". Daarna werkt hij offline, en haalt hij een nieuwe versie zelf op zodra hij met internet opent; die verschijnt de volgende keer dat je naar de app terugkeert. De lijsten staan alleen op dat apparaat, in de opslag van de browser: elk apparaat heeft zijn eigen lijsten en Archief, en een update laat ze staan. Haal je een recept van de lijst, dan blijven vinkjes staan; voeg je er een toe, dan gaat het vinkje weg bij regels die veranderen, omdat je misschien meer nodig hebt. Op de lijst blijft het scherm aan.

De app is dezelfde Rust-code als de rest (`src/app/`), gebouwd als WebAssembly. `cookbook site` schrijft de overige bestanden: de beginpagina, het script, de service worker voor offline gebruik, het manifest en de iconen voor het beginscherm, en alle recepten als één JSON-bestand. Probeer hem zo op je eigen computer (eenmalig `rustup target add wasm32-unknown-unknown` en `cargo install wasm-bindgen-cli` in dezelfde versie als in `Cargo.lock`):

```bash
cargo run --release -- site -o site
cargo rustc --lib --profile app --target wasm32-unknown-unknown --no-default-features --features app --crate-type cdylib
wasm-bindgen --target web --no-typescript --out-dir site --out-name kookboek target/wasm32-unknown-unknown/app/cookbook.wasm
python3 -m http.server -d site 8000  # open http://localhost:8000
```

GitHub Pages moet eenmalig aan: zet bij Settings, Pages de bron op "GitHub Actions", en voeg bij Settings, Environments, `github-pages` onder "Deployment branches and tags" de tag-regel `v*` toe, zodat een release mag publiceren.

### Een release maken

Releases gaan met [cargo-release](https://github.com/crate-ci/cargo-release). Installeer het eenmalig:

```bash
cargo install cargo-release
```

Maak een release vanaf een bijgewerkte `main`. Elk commando hieronder is een proefrun die alleen laat zien wat er zou gebeuren; voeg `--execute` toe om echt te releasen.

```bash
cargo release        # de huidige versie, als die nog niet is uitgebracht
cargo release patch  # 0.1.0 -> 0.1.1, kleine fixes
cargo release minor  # 0.1.0 -> 0.2.0, nieuwe recepten of functies
cargo release major  # 0.1.0 -> 1.0.0, grote veranderingen
```

Elke release maakt een commit en tag voor de nieuwe versie. Een GitHub-workflow bouwt dan de PDF en de JSON-LD-bestanden en publiceert ze als release, met gegenereerde release notes, en zet de nieuwe app op GitHub Pages.

### Indeling van het project

- `recepten/`: één map per hoofdstuk. `recepten/template/` bevat de template en `recepten/concepten/` de recepten die nog nagekeken moeten worden; beide staan niet in het boek.
- `src/lang.rs`: de vaste Nederlandse teksten van het boek, zoals hoofdstuktitels, diëten en maanden.
- `src/main.rs`: de opdrachtregel; `src/lib.rs` de gedeelde code, die ook voor de app bouwt.
- `src/commands.rs`: de commando's `make`, `draft`, `plan`, `list`, `show`, `jsonld` en `site`.
- `src/source.rs`: leest de receptbestanden: velden, tijd, diëten en seizoen.
- `src/ingredient.rs`: één ingrediëntregel: de velden, de hoeveelheid, meervouden en de gedrukte tekst.
- `src/plan.rs`: kiest recepten voor `plan`, op seizoen, en telt de ingrediënten op tot één boodschappenlijst.
- `src/app/`: de app: de pagina's, de lijsten, de koppeling met de browser (`wasm.rs`) en in `static/` het script, de service worker, het manifest en de iconen.
- `src/format.rs`: zet een recept om in opgemaakte tekst.
- `src/jsonld.rs`: zet een recept om in schema.org JSON-LD, met de Engelse veldnamen.
- `src/book.rs`: deelt de recepten in hoofdstukken in, in een vaste volgorde.
- `src/pdf/`: maakt de PDF, met voorpagina, inhoudsopgaven, links en verkleining van het bestand. `sky.rs` tekent de voorpagina en `scenes/` de landschappen op de hoofdstukpagina's (één bestand per landschap, gedeelde onderdelen in `parts.rs`), met het gereedschap in `draw.rs`.
- `fonts/`: het lettertype Inter, onder de SIL Open Font License.
- `release.toml`: instellingen voor cargo-release.
