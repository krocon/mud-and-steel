# Prompt 257 – Fabrikstadt: Bäume & Stadtbewuchs (Gold-Oliv-Laubbäume, Ufer-Nadelbäume, Ruinenbüsche)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Empfohlen nach oder parallel zu Prompt 250 (`forest_factory.tres`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Vegetation“),
> `docs/SOURCES.md`, `prompts/done/086-baeume-im-wind.md`,
> `prompts/done/218-bocage-landschaft-felder-hecken-und-atmosphaere.md` und
> `prompts/done/223-herbstlandschaft-baeume-felder-und-stimmung.md`. Im Code:
> `tools/blender/kit/vegetation.py`,
> `assets-src/blueprints/neutral/env_tree_deciduous.toml`,
> `assets-src/blueprints/neutral/env_tree_conifer.toml`,
> `godot/assets/shaders/env_foliage.gdshader`,
> `godot/assets/shaders/env_look.gd`,
> `godot/assets/biomes/forest_factory.tres`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (alle Baumgruppen entlang der
> Kanäle `E2–G5`, `F11–H15`, in den 4 Eckwäldern `A1`, `K1–P3`, `A16–C16`,
> `N15–P16`, auf dem Bahndamm `C9–E10` und zwischen den Ruinen) und
> `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Reine Shader-/Look-Verbesserungen und bessere
> Baumkronen an bestehenden Varianten halten den Golden Hash **unverändert**.
> Neue Baum- oder Busch-IDs (`env_tree_urban`, `env_bush_rubble`) erweitern
> `data/objects.toml` gewollt (dann Golden Hash sauber dokumentiert aktualisieren).

## 1. Vorlagenanalyse & Ist-Zustand

Ein entscheidender Teil des Charmes von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
kommt von den **knubbeligen, sonnendurchfluteten Bäumen**, die überall wie
lebendige Farbtupfer zwischen grauem Pflaster, Rostziegeln und blaugrünem Wasser
aufleuchten:

1. **Starker Hell-Dunkel-Kontrast in jeder Baumkrone:**
   - Die sonnenbeschienenen oberen Kronenballen leuchten in einem satten, warmen
     **Spätsommer-Goldoliv / Gelbgrün** (sRGB `#9ca62c`–`#b4b838`), während die
     Schattenseiten und Kronenkerne steil ins **tiefe, satte Wald-/Moosgrün**
     (`#1f3011`–`#2e4118`) abfallen!
   - Genau dieser Kontrast verleiht den Bäumen der Vorlage ihren plastischen,
     handgemalten Miniatur-Charme – ganz anders als blass-graugrüne oder flach
     beleuchtete Laubkegel.
2. **Drei charakteristische Wuchsformen auf `factory_city`:**
   - **Große, rundlich-knubbelige Park- und Eckbäume** (`14–20 m` hoch, breite
     mehrballige Linden-/Eichenkronen) in den 4 äußeren Ecken (`A1`, `J1–P3`,
     `A15–C16`, `L14–P16`) und auf dem Westpark (`A4`).
   - **Mittelgroße, kompakte Stadt- und Ufer-Laubbäume** (`8–13 m` hoch, runde
     bis ovale Kronen auf kurzem dunklem Stamm) in Reihen entlang der
     Kaimauern (`E2–F3`, `G5`, `H6–J6`, `F11–G14`), entlang des Bahndamms
     (`C9–E10`) und einzeln in Ruinenhöfen.
   - **Schlanke, aufrechte Kegel-/Pappel- und Nadelbäume** (`10–16 m` hoch,
     schmale Silhouette) als markante vertikale Akzente zwischen den runden
     Laubkronen an Kanalböschungen (`F4`, `G5`, `F12`, `G14`) und am Nordwerk.
   - **Niedrige Ruinen- und Böschungsbüsche** (`1,5–3,5 m` hoch, knubbelig
     olivgrün) direkt am Fuß von Ruinenmauern, Gleisböschungen und Kaimauern.
3. *Ist-Zustand:* Die aktuellen `env_tree_deciduous`-Kronen wirken aus
   Schrägsicht etwas zu hell-pastell/durchscheinend und zu gleichförmig rund,
   und es fehlen niedrige Ruinen-Büsche am Fuß der zerschossenen Blöcke.

## 2. Ziel

1. **Volumetrisches Gold-Oliv-Kronen-Shading für den Factory-Look (`env_foliage.gdshader`, `env_look.gd`):**
   - Prüfen und schärfen des volumetrischen Kronen-Shadings (Höhenanteil
     `COLOR.g` + Normalen-`y` + Sonnenrichtung): im `factory`-Look (`env_biome = "factory"`)
     warme sonnige Gelbgrün-/Goldoliv-Spitzen direkt über satten, dunklen
     Moosgrün-Schattenkernen herausarbeiten, ohne die anderen Biome (`forest`,
     `bocage`, `autumn`, `desert`, `winter`) zu verändern!
   - Baum-Stämme (`slot == 10` Rinde) warm-dunkelbraun absetzen, damit sie
     unter den hellen Kronen klar lesbar sind.
2. **Kompakte Stadtbaum- & Ruinenbusch-Geometrie (`tools/blender/kit/vegetation.py`):**
   - Prüfen, ob bestehende `env_tree_deciduous` (`Oak`, `Beech`, `OakYoung`) +
     `env_tree_conifer` (`Spruce`, `SpruceYoung`) + `env_tree_cypress` /
     `env_bush` ausreichen oder ob ein eigenes kompaktes **`env_tree_urban`**
     (Varianten `Linden` 14 m, `Courtyard` 9 m, `Poplar` 14 m schlank aufrecht,
     je mit `_Far`-Mesh, ≤ 1 500 Tris) und **`env_bush_urban`** (knubbeliger
     Ruinen-/Uferbusch `2,4 m`, ≤ 400 Tris) den Look der Vorlage deutlich
     treffsicherer einfangen.
   - Alle Baum-Varianten behalten Wind-Animation (`EnvLook.BEND`), Schadensstufe
     `Bare` (bzw. `env_bare`) und sauberes `_Far`-LOD (`≤ 200 Tris`).
3. **1:1-Baumbestand nach `prompts/156-2d-karte.png` (`build/factory_city/design.py`):**
   - Jede grüne Baumsignatur auf `prompts/156-2d-karte.png` gezielt mit der
     passenden Größenklasse (groß in den Ecken/Parks, mittel an Ufern/Bahndamm,
     klein & Büsche an Ruinenhöfen, schlanke aufrechte Bäume als Akzente)
     bestücken; keine Bäume auf Straßen, Gleisen oder im Wasser.

## 3. Prüfen und zeigen

- Falls neue/geänderte Modelle: `just env ... && just validate-env ...`,
  `just building-preview` neben `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`,
  `just import`, `just thumbnails --only=...`, `just units-web-sync`,
  `just catalog-doc`.
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots trees_after` (`compare_oblique.png`, `compare_plan.png`,
  `bridges`, `south`, `works`): Vergleich der Baumfarben, Kronenplastizität und
  Kontraste direkt neben `fabrikstadt.webp`.
- Performance-Check (`just objects-bench` bzw. FPS-Messung auf `factory_city`)
  und Wind-Check (alle Bäume wiegen sich sauber im Wind).
- `just check`, `just selftest` (und Golden Hashes nur falls neue Katalog-IDs
  hinzukamen).

## 4. Nicht Teil dieses Prompts

- Boden-Gras-Shader selbst (Prompt 251) und Gebäude (Prompts 258–268).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/257-fabrikstadt-baeume-und-stadtbewuchs.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Neue urbane Baum- und Buschfamilie in `tools/blender/kit/vegetation.py` (`tree_urban`: `Linden`, `Courtyard`, `Poplar`, `Bare` + `_Far`, 823/2 000 Tris; `bush_urban`: `Intact`, `Wide`), Blueprints `env_tree_urban.toml` & `env_bush_urban.toml`, Registrierung in `data/catalog/neutral.toml`, `data/objects.toml`, `data/destruction.toml`, `data/fire.toml`, `data/vision.toml` und `godot/scenes/world/map_objects.gd`.
- Opt-in-Shader-Parameter `env_urban_foliage` (`1.0` nur für `look = "factory"`, `0.0` auf allen anderen Biomen) in `godot/project.godot`, `env_common.gdshaderinc`, `env_look.gd` und `env_foliage.gdshader` für satte gold-olivgrüne Kronen mit warmem Sonnenlicht-Kontrast. Alle Grün-Cluster, Kanalufer, Bahnböschungen und Ruinenhöfe auf `factory_city` damit bestückt.
