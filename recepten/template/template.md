---
# De veldnamen volgen https://schema.org/Recipe. Het hoofdstuk is de map
# waarin dit bestand staat, bijvoorbeeld recepten/diner/.
name: naam van het recept
author: Hugo van Kessel
recipeCategory: diner  # gelijk aan de map: geen kopje; anders bijvoorbeeld pasta
recipeCuisine: italiaans
dateCreated: JJJJ-MM-DD
dateModified: JJJJ-MM-DD
image:

tool:
  - eerste keukengerei
  - tweede keukengerei

totalTime: PT30M  # ISO 8601-duur: PT10M = 10 minuten, PT1H30M = 1,5 uur
recipeYield: 4 porties  # bijvoorbeeld 1 portie, 4 porties (250 ml)

# Alleen deze schema.org-diëten: GlutenFreeDiet, LowLactoseDiet, VeganDiet,
# VegetarianDiet, HalalDiet, KosherDiet, HinduDiet, LowSaltDiet, LowFatDiet,
# LowCalorieDiet, DiabeticDiet. Haal de lijst weg als er geen van toepassing is.
suitableForDiet:
  - VegetarianDiet

# Eén ingrediënt per regel. product: één ding, altijd enkelvoud (ui, niet
# uien), zodat gelijke producten in het boodschappenlijstje optellen.
# hoeveelheid: een getal met eventueel een eenheid (2, 1/2, 1.5 l, 500 g,
# 2 teentjes). bereiding: hoe je het snijdt of klaarmaakt; komt na een komma.
# opmerking: komt tussen haakjes, zoals kruimig, naar smaak of optioneel.
# Alleen product is verplicht. Zet een tekst met een komma of dubbele punt
# tussen aanhalingstekens.
recipeIngredient:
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
