---
# Kopieer dit bestand naar de map van het hoofdstuk, bijvoorbeeld
# recepten/diner/. De map bepaalt het hoofdstuk. Haal velden en regels weg
# die je niet nodig hebt; alleen naam is verplicht.

naam: naam van het recept  # in kleine letters en zonder accenten
categorie: pasta  # tussenkopje in het hoofdstuk; weglaten of gelijk aan de map: geen kopje
keuken: italiaans
aangemaakt: JJJJ-MM-DD
gewijzigd: JJJJ-MM-DD

# De maanden waarin je het recept kunt maken, voluit geschreven. Mag over de
# jaarwisseling heen: {van: oktober, tot: maart}. Leeg: het hele jaar.
# plan kiest alleen recepten die in de huidige maand in het seizoen zijn.
seizoen:

benodigdheden:  # het gewone woord, geen verkleinwoord: steelpan, niet steelpannetje
  - grote pan
  - vergiet

tijd: 1 uur 30 minuten  # in minuten, uren of dagen: 35 minuten, 2 uur, 1 dag
opbrengst: 4 porties  # bijvoorbeeld 1 portie, 1 brood, 4 porties (250 ml)

# Alleen deze diëten: caloriearm, diabetisch, glutenvrij, halal,
# hindoeïstisch, koosjer, lactosearm, veganistisch, vegetarisch, vetarm,
# zoutarm. Haal de lijst weg als er geen van toepassing is.
dieet:
  - glutenvrij
  - vegetarisch

# Eén ingrediënt per regel. product: één ding, altijd enkelvoud (ui, niet
# uien), zodat gelijke producten in het boodschappenlijstje optellen.
# hoeveelheid: een getal met eventueel een eenheid (2, 1/2, 1.5 l, 500 g,
# 2 teentjes). bereiding: hoe je het snijdt of klaarmaakt; komt na een komma.
# opmerking: komt tussen haakjes, zoals kruimig, naar smaak of optioneel.
# Alleen product is verplicht. Zet een tekst met een komma of dubbele punt
# tussen aanhalingstekens.
ingredienten:
  - {product: aardappel, hoeveelheid: 1 kg, bereiding: geschild, opmerking: kruimig}
  - {product: ui, hoeveelheid: 1, bereiding: gesnipperd}
  - {product: knoflook, hoeveelheid: 2 teentjes}
  - {product: peterselie, hoeveelheid: 1 el, opmerking: "vers, optioneel"}
  - {product: zout, opmerking: naar smaak}
---

# Naam van het recept

## Beschrijving

Eén zin die het gerecht en de belangrijkste ingrediënten beschrijft.

## Bereiding

1. Eerste stap.
2. Tweede stap.
3. Derde stap.

## Tips

- Tip waardoor het recept lukt.
- Tip over dikte, bewaren of serveren.

## Variaties

- Een ander ingrediënt.
- Een lichtere of rijkere versie.
