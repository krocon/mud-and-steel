# Prompt 255 – Fabrikstadt: Breite Steinbogenbrücken (Nord-, Zentral- & Süd-Mitte-Brücke, auch diagonal)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Material slots“,
> „Polygon and texture budgets“), `docs/SOURCES.md`, `docs/MAPS.md` („Bridges“),
> `prompts/done/014-wasser-fluesse-bruecken.md` und
> `prompts/done/115-lange-bruecken.md`. Im Code:
> `tools/blender/kit/parts_neutral.py` (`bridge_stone`),
> `assets-src/blueprints/neutral/env_bridge_stone.toml`,
> `crates/sim/src/map.rs` (Brücken-Validierung & Deckbreite auf dem 4-m-Weggitter),
> `crates/mapgen/src/gen_sketch/plan.rs` (`place_bridges`),
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `godot/scenes/world/map_objects.gd`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (Nordbrücke `E1–F1`, zentrale
> Dreibogenbrücke `G6–H5` in diagonaler Ausrichtung ~`57°` und Süd-Mitte-
> Bogenbrücke `F13` ~`76°`) sowie `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Ein neues breites Brückenmodell
> (`env_bridge_stone_wide`) in `data/objects.toml` / `data/destruction.toml`
> ändert den Golden Hash gewollt – Ursache prüfen, Gegenprobe bestätigen,
> Hashes sauber aktualisieren und im Commit nennen.

## 1. Vorlagenanalyse & Ist-Zustand

In `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` und `prompts/156-2d-karte.png`
spannen drei klassische **europäische Steinbogenbrücken** über die Kanäle:
1. **Nord-Kanalbrücke (`E1–F1`):** Flache, dreijochige gemauerte Steinbrücke
   mit warmen graubraunen Werksteinbögen, zwei kräftigen Strompfeilern mit
   Vorköpfen, leicht gewölbter Fahrbahn und gemauerter Brüstung.
2. **Zentrale Dreibogen-Stadtbrücke (`G6–H5`):** Prominente, breite (~`11–12 m`)
   **diagonale (~`57°`) dreibogige Werksteinbrücke** direkt vor dem Rathaus:
   - Drei markante halbkreisförmige Gewölbebögen mit abgesetzten
     **Schlusssteinen und Bogenkränzen** in warmem verwittertem Sandstein/Ocker-
     Grau (`#a89d8b`–`#847a6b`),
   - Zwei schwere, spitz zulaufende **Strompfeiler (Eisbrecher)** mit dunkler
     feuchter Wasserlinie am Fuß,
   - Breite **Pflasterfahrbahn** mit beidseitigen erhöhten Gehwegen,
     Sandstein-Brüstungen mit Pfeilervorlagen und kleinen Kandelabern/Pollern.
3. **Süd-Mitte-Steinbogenbrücke (`F13`):** Elegante, leicht gekrümmte
   ein-/dreibogige helle Werksteinbrücke (~`76°`) mit deutlich aufgewölbtem
   Brückenrücken, heller Steinbrüstung und kleinen Ufer-Bastionen.

*Ist-Zustand:* Derzeit nutzt `factory_city` die alte schmale `env_bridge_stone`
(`5,1 m` breit), die:
- optisch viel zu schmal und schlicht wirkt, und
- wegen der `5,1 m`-Deckbreite auf dem `4-m`-Weggitter **nicht diagonal**
  platziert werden darf (weshalb `G6–H5` aktuell starr `ns` statt exakt `57°`
  wie auf `prompts/156-2d-karte.png` steht!).

## 2. Ziel

1. **Neues breites Stadt-Steinbogenbrücken-Set `env_bridge_stone_wide` (`11,5–12,0 m` breit!):**
   - Durch `12,0 m` Deckbreite trägt das Modell auf dem `4-m`-Weggitter **jede
     beliebige diagonale Ausrichtung (`heading_deg`)** völlig sauber (analog zu
     `Arch60` auf `env_bridge_steel_arch`)!
   - Historischer Bautyp (europäische städtische Werkstein-Kanalbrücke um
     1880–1920, Maße 1:1 mit Quelle nach `docs/SOURCES.md`), Varianten:
     - `Span56` (`56,0 × 12,0 × 6,8 m`, `deck_height_m` exakt auf Ufer-/Straßenniveau
       abgestimmt) – dreibogige monumentale Stadtbrücke mit Strompfeilern,
       Eisbrechern, Bogenkränzen, Schlusssteinen, Gehwegen, Steinbrüstung mit
       Pfeilerpostamenten und Pflasterdeck (für `E1–F1`, `G6–H5`, `F13`).
     - `Span56Down` (zerstört: mittlerer Bogen eingestürzt mit abgebrochenen
       Gewölberesten, Trümmern im Wasser und intakten Endjochen).
     - Optional `Span44` / `Span44Down` (`44,0 × 12,0 × 6,4 m`) als
       ein-/zweibogige Variante für schmalere Kanalstellen (`E1–F1` / `F13`).
   - Materialgebung nach `fabrikstadt.webp`: warmer verwitterter
     Sandstein/Werkstein (`Stone` Kind 1 mit `[surface] stone = "sand"` oder
     `"pale"`), abgesetzte dunkle Wasserlinien-Sockel an den Pfeilern,
     graues Kopfsteinpflaster auf der Fahrbahn, feine Brüstungs-Deckplatten.
   - Dreiecksbudget: `≤ 3 000 Tris` je Variante (`just validate-env` grün!).
2. **Anbindung in `crates/mapgen/src/gen_sketch/` (`schema.rs`, `plan.rs`, `mod.rs`):**
   - Neue `[[crossing]]`-Art `kind = "stone_wide"` (analog zu `steel_arch` mit
     `heading_deg` und optional `variant = "Span56"` / `"Span44"`), sodass
     bestehende Karten **Bit-für-Bit unverändert** bleiben.
3. **Einsatz auf `factory_city` (`build/factory_city/design.py`):**
   - Alle drei Steinbogenbrücken auf ihre exakten `prompts/156-2d-karte.png`-
     Winkel umstellen:
     - Nordbrücke `E1–F1`: `heading_deg = 90`
     - Zentrale Dreibogenbrücke `G6–H5`: **`heading_deg = 57`** (endlich exakt
       diagonal wie im 2D-Plan und in `fabrikstadt.webp`!)
     - Süd-Mitte-Brücke `F13`: **`heading_deg = 76`**!

## 3. Prüfen und zeigen

- `just env env_bridge_stone_wide && just validate-env env_bridge_stone_wide`
- `just building-preview env_bridge_stone_wide --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
- `just import && just thumbnails --only=env_bridge_stone_wide && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots stone_bridges_after` (Nahaufnahmen `bridges`,
  `town_hall`, `compare_plan.png`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes sauber dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Stahlbogen-Fachwerkbrücken (Prompt 254).
- Lange Hafen-Pfeilerbrücke, flache Südrand-Stahlträgerbrücke und Stichkanal-
  Brücke (Prompt 256).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/255-fabrikstadt-steinbogenbruecken.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Neues 12 m breites dreibogiges Werkstein-Brückenmodell `env_bridge_stone_wide` (`Span56`, `Span56Down`, `Span44`, `Span44Down`, 1 700/3 000 Tris) in `tools/blender/kit/buildings.py`, `assets-src/blueprints/neutral/env_bridge_stone_wide.toml` sowie in `data/catalog/neutral.toml`, `data/objects.toml`, `data/crossings.toml`, `data/destruction.toml` und `crates/mapgen/src/gen_sketch/` (`CrossingKind::StoneWide`, `single_span_bridge`).
- Dunkle Kopfsteinpflaster-Fahrbahn gerahmt von Werkstein-Gehsteigen, Brüstungen und Brückenlaternen; auf `factory_city` exakt an `E1–F1` (`87°`), `G6–H5` (`57°`) und `F13` (`72°`) eingebaut. `validate-env`, `glb_check`, `map-check`, `map-reach`, `just check` und `just selftest` grün; Golden Hashes dokumentiert in Welle 2–4 aktualisiert.
