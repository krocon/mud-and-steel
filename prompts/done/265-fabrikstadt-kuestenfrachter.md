# Prompt 265 – Fabrikstadt: Küstenfrachter im Osthafenbecken (`L8–N8`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md` sowie im Code:
> `tools/blender/kit/industrial.py` (`freighter`),
> `assets-src/blueprints/neutral/env_freighter.toml`,
> `godot/scenes/world/map_objects.gd` (`FLOATING_KINDS`, `_float_on_water`),
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (der große Küstenfrachter im
> Osthafenbecken, Planquadrate `L8–N8`, Nahansichten `ref_ne.png` & `ref_se.png`)
> und `prompts/156-2d-karte.png`.
> **Wichtig:** Bei Beibehaltung der Katalogmaße (`108 × 16,5 × 24 m`) und der
> vorhandenen Varianten (`Intact`, `Damaged`, `Ruin`) bleiben `crates/sim` und
> die Golden Hashes **unverändert**!

## 1. Vorlagenanalyse & Ist-Zustand

Der **Küstenfrachter (`env_freighter`, `L8–N8`)** ist das zentrale Blickfang-
Highlight des gesamten Osthafenbeckens in `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`:
- **Schnittiger 1930er/1940er-Stahl-Stückgutfrachter (Tramp-Steamer):**
  - **Dunkel-anthrazitblauer / schmiedeschwarzer Stahlrumpf** (`#262c32`) mit
    scharfem Bugsteven, ausladendem Schanzkleid (weißlich-graue Innenseite),
    deutlich sichtbarem **rostrot-oxidrotem Unterwasser-Wasserpass** (`#7a3126`)
    knapp über der Wasserlinie, weißem Ankerausschnitt und feinen Bullaugen
    am Rumpf!
  - **Erhöhte Back (Vorschiff) & Poop (Achterschiff)** mit Ankerspill, Pollern
    und Reling, dazwischen das tiefere **Well-Deck** mit warmen
    **holzbeplankten / persenningsgedeckten Ladeluken** (zwei große Ladeluken
    vor dem Brückenhaus, eine achtern, mit dunklen Lukensüllen und auf Deck
    gestapelten Kisten/Frachtgut),
  - **Detailliertes Mittschiffs-Brückenhaus (cremefarben/warmes Ocker-Weiß
    `#d2c6ad`, nicht steril reinweiß!):** zwei bis drei abgestufte Decks mit
    Brückennocks, schmaler dunkler Fensterreihe am Ruderhaus, zwei weißen
    **Rettungsbooten in Davits** seitlich an Deck, Peildeck mit Kompass/Funkmast,
  - **Markanter leicht geneigter Schornstein** (dunkelgrau/schwarz mit
    warm-rotem oder ockerfarbenem Reederei-Band) und zwei **hohe abgespannte
    Lademasten** mit je zwei schräg ausgeschwenkten **Ladebäumen (Derricks)**
    und sichtbarem stehendem Gut!
- *Ist-Zustand:* Der aktuelle Prototyp `env_freighter` wirkt noch zu blockig
  (einfache weiße Schachteln als Brückenhaus, kantige graue Kästen auf Vor- und
  Achterdeck, sehr dünne Stifte als Ladebäume, fehlende Relings, Rettungsboote,
  Brückenfenster und Lukensülle).

## 2. Ziel

1. **Hochdetaillierte Überarbeitung von `env_freighter` (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_freighter.toml`):**
   - **Rumpf:** Elegante, geschwungene Schiffslinien mit scharfem Bug,
     gerundetem Kreuzerheck, sauberem Schanzkleid-Rand (erhöht an Back und
     Poop, dazwischen Schanzkleid mit Speigatten), deutlich abgesetztem
     rostrot-braunem Wasserpassband (`Stone` Kind 3 / `Metal` `RUST`) und
     dunklem Stahlrumpf (`DARK_METAL`), tief genug unter `z = 0` bzw.
     passend für `_float_on_water`, sodass der Rumpf satt im Petrol-Wasser liegt.
   - **Decks & Ladung:** Holz-/Stahldeck, 3 plastische **Ladeluken** mit
     erhöhten Lukensüllen, Persenning-Segmenten und kleinen Frachtkisten-Stapeln
     neben den Luken; Ankerwinde auf der Back; niedrige weiße/graue Reling-
     Streifen entlang der Aufbauten.
   - **Brückenhaus & Aufbauten:** 3 abgestufte creme-ockerfarbene Decks
     (`[surface] plaster = "cream"`), dunkles Brücken-Fensterband, seitliche
     Brückennocks, **2 Rettungsboote in gekrümmten Davits**, leicht nach achtern
     geneigter **Dampfer-Schornstein** mit Kontrastband, Peildeck mit Lüftern.
   - **Takelage & Ladebäume:** 2 kräftige, leicht verjüngte Lademasten mit
     Salingen, je 2 schräg ausgeschwenkte Ladebäume (einer davon leicht zum
     Nordkai ausgeschwenkt wie beim Löschen der Ladung!) und feine
     Stag-/Wanten-Streben.
   - **Schadensstufen (`Intact`, `Damaged`, `Ruin`):**
     - `Damaged`: Leichte Schlagseite (`~6°`), geschwärztes aufgerissenes
       Brückenhaus, verbogener Schornstein und geknickter vorderer Ladebaum.
     - `Ruin`: Tief im Wasser liegendes, stark geneigtes (`~14°`) ausgebranntes
       Wrack mit aufgerissenen Luken, eingestürzter Brücke und gebrochenen Masten.
   - Dreiecksbudget: `≤ 4 500 Tris` (`just validate-env env_freighter` grün!).

## 3. Prüfen und zeigen

- `just env env_freighter && just validate-env env_freighter`
- `just building-preview env_freighter --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
  (Steuerbord, Backbord, Draufsicht, `Damaged`, `Ruin` neben `ref_ne.png` &
  `ref_se.png`).
- `just import && just thumbnails --only=env_freighter && just units-web-sync`
- `just factory-city-shots freighter_after` (`harbor`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes unverändert.

## 4. Nicht Teil dieses Prompts

- Fahrende Schiffe oder bewegtes Kielwasser (Prompt 119).
- Hafenkräne (Prompt 264) und Kaimauern (Prompt 252).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/265-fabrikstadt-kuestenfrachter.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- `env_freighter` in `tools/blender/kit/industrial.py` & `assets-src/blueprints/neutral/env_freighter.toml` (`108 × 16,5 × 22 m`, 1 154/4 500 Tris, `plaster = "cream"`) umfassend verfeinert: 10-Stationen-Stahlrumpf mit scharfem Bug, Kreuzerheck, rotem Wasserpass, Schanzkleid & Ankerklüsen, erhöhte Back mit Ankerwinde & Poop, 3 gerippte Ladeluken mit Deckskisten, 3-stufiges cremefarbenes Brückenhaus mit dunklem Fensterband, 2 weißen Rettungsbooten in Davits, leicht geneigtem Schornstein mit rotem Reedereiband sowie 2 Lademasten mit 4 abgespannten Ladebäumen (vorderer Steuerbord-Baum leicht zum Nordkai ausgeschwenkt); `Damaged` (~5° Schlagseite) und `Ruin` (~10° ausgebranntes Wrack).
- Visuell im Osthafenbecken (`L8–N8`) geprüft (`build/factory_city/wave4_final/survey_factory_city_harbor_00.5.png`).
