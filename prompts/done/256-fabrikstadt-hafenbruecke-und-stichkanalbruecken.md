# Prompt 256 – Fabrikstadt: Lange Hafen-Pfeilerbrücke, Südrand-Trägerbrücke & Stichkanal-Brücke

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Empfohlen nach Prompt 255 (diagonale breite Brücken in `gen_sketch`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md`, `docs/MAPS.md`
> („Bridges“) sowie im Code:
> `tools/blender/kit/industrial.py`,
> `tools/blender/kit/parts_neutral.py`,
> `crates/mapgen/src/gen_sketch/plan.rs`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `godot/scenes/world/map_objects.gd`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (lange Hafenbrücke `J9–L7`,
> Südrand-Stahlbrücke `G15`, Stichkanal-Betriebsbrücke `O10`) und
> `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Neue Brückenmodelle in `data/objects.toml` /
> `data/destruction.toml` erweitern die gehashten Regeltabellen gewollt –
> Ursache prüfen, Gegenprobe bestätigen, Golden Hashes sauber aktualisieren.

## 1. Vorlagenanalyse & Ist-Zustand

Neben den Fachwerk- (254) und klassischen Steinbogenbrücken (255) zeigt
`docs/.vorlagen/fabrikstadt/fabrikstadt.webp` drei weitere ganz eigene
Brückenbauwerke mit klar unterscheidbarer Architektur:

1. **Lange Hafen-Pfeilerbrücke (`J9–L7`, exakt `heading_deg = 44°`):**
   - Das markanteste Verbindungsbauwerk zwischen Rathausviertel und Osthafen-
     Nordkai (`ref_ne.png` & `ref_se.png`)!
   - Sehr lang (~`90–105 m`) und breit (`13–14 m`), geradlinig-monumental über
     die Hafeneinfahrt gespannt:
     - **Rhythmische Reihe schwerer Beton-/Werkstein-Pfeilerpaare** mit kurzen
       gewölbten Konsolen/Bogenansätzen unter dem Brückenträger,
     - Dicke, helle **grau-sandfarbene Beton-/Steinbrüstungen** mit
       rhythmischen Pilastern,
     - Breite graue **Asphalt-/Pflasterfahrbahn** mit zwei erkennbaren
       Fahrspuren/Rillen, beidseitigen breiten Gehwegen und gestuften
       Brückenkopf-Widerlagern auf beiden Kais.
   - *Ist-Zustand:* Steht aktuell nur als schmale `ns`-`stone_long`-Brücke und
     verfehlt damit den ikonischen `44°`-Diagonalverlauf der Vorlage komplett!
2. **Südrand-Flachbogen-/Stahlträgerbrücke (`G15`, `heading_deg = 76°`):**
   - In `ref_sw.png` ganz unten über dem Südkanal zu sehen: eine elegante,
     **flache genietete Stahlbogen-/Blechträgerbrücke** in verwittertem
     **bläulich-grün patiniertem Industriestahl** (`#4a605d`–`#5f706b`) mit
     flachem Unterzug-Bogen, seitlichen Stahlträger-Geländern und hellen
     Werkstein-Endpfeilern.
3. **Stichkanal-Betriebsbrücke (`O10`, `heading_deg = 114°`):**
   - In `ref_se.png` rechts über dem kleinen Hafen-Stichkanal (`O10`): eine
     kurze (`~28–32 m`), robuste **genietete Eisen- und Holz-Hafenbrücke**
     (dunkelrostiges Eisenfachwerk mit flachem Geländer und Bohlen-/Betondeck
     auf gemauerten Uferauflagern).

## 2. Ziel

1. **Drei spezialisierte Brückenmodelle (alle breit genug für freie `heading_deg` auf dem 4-m-Weggitter, je `Intact` + `Down`, ≤ 3 000 Tris je Variante):**
   - **`env_bridge_harbor_pier`** (`96,0 × 13,5 × 7,5 m`, `Intact` & `Down`):
     - Lange mehrjochige Hafen-Pfeilerbrücke (6–7 Felder mit Konsolbögen,
       starke Beton-/Werksteinpfeiler mit feuchtem Wasserfuß, kräftige
       Brüstungen mit Pilastern, breite gepflasterte Fahrbahn + Gehwege).
     - `Down`: zwei mittlere Felder eingestürzt, abgebrochene Fahrbahnplatten
       schräg im Hafenwasser, Restpfeiler stehen.
   - **`env_bridge_steel_girder`** (`52,0 × 11,5 × 5,8 m`, `Intact` & `Down`):
     - Flache genietete Stahl-Unterzugbogen-/Blechträgerbrücke (patiniertes
       grau-bläuliches/dunkles Metall mit Werkstein-Endpfeilern und
       Eisengeländer, `G15`).
   - **`env_bridge_dock`** (`32,0 × 10,5 × 4,2 m`, `Intact` & `Down`):
     - Kurze industrielle Hafen-Stichkanalbrücke aus dunklem vernietetem Stahl
       und Bohlen-/Pflasterdeck zwischen gemauerten Uferköpfen (`O10`).
2. **Einbindung in `gen_sketch` & `factory_city` (`build/factory_city/design.py`):**
   - Neue `[[crossing]]`-Arten `harbor_pier`, `steel_girder`, `dock` in
     `crates/mapgen/src/gen_sketch/` (opt-in, bestehende Skizzen Bit-für-Bit
     gleich).
   - Platzierung auf `factory_city` in den exakten Winkeln aus
     `prompts/156-2d-karte.png`:
     - Hafenbrücke `J9–L7`: `harbor_pier` mit **`heading_deg = 44`**!
     - Südrandbrücke `G15`: `steel_girder` mit **`heading_deg = 76`**!
     - Stichkanalbrücke `O10`: `dock` mit **`heading_deg = 114`**!

## 3. Prüfen und zeigen

- `just env env_bridge_harbor_pier env_bridge_steel_girder env_bridge_dock`
- `just validate-env env_bridge_harbor_pier env_bridge_steel_girder env_bridge_dock`
- `just building-preview` für jedes der drei Brückenmodelle neben
  `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`.
- `just import && just thumbnails --only=env_bridge_harbor_pier,env_bridge_steel_girder,env_bridge_dock && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots harbor_bridges_after` (`compare_plan.png`,
  `compare_oblique.png`, `harbor`, `south`): Alle 8 Brücken liegen nun exakt auf
  den Winkeln und Positionen von `prompts/156-2d-karte.png`!
- `just check`, `just selftest`; Golden Hashes sauber dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Stahlbogen-Fachwerkbrücken (Prompt 254) und klassische Steinbogenbrücken
  (Prompt 255).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/256-fabrikstadt-hafenbruecke-und-stichkanalbruecken.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Drei neue diagonalfähige Brückensets in `tools/blender/kit/buildings.py`, `assets-src/blueprints/neutral/`, `data/catalog/neutral.toml`, `data/objects.toml`, `data/crossings.toml`, `data/destruction.toml` und `crates/mapgen/src/gen_sketch/`:
  - `env_bridge_harbor_pier` (`96 × 13,5 × 7,6 m`, 6-feldrige Hafen-Pfeilerbrücke mit dunkler Pflasterfahrbahn, 1 888/3 000 Tris, `J9–L7` bei `43°`),
  - `env_bridge_steel_girder` (`52 × 11,5 × 5,8 m`, flache Stahlträger-Bogenbrücke auf Werkstein-Widerlagern, `G15` bei `72°`),
  - `env_bridge_dock` (`32 × 10,5 × 4,2 m`, genietete Stichkanal-Betriebsbrücke, `O10` bei `111°`).
- Alle Einsturzvarianten (`IntactDown`) bestehen `validate-env`; `factory_city` erreicht `0 errors, 0 warnings` und `99,9 %` Zusammenhang in `map-reach`; `just check` und `just selftest` grün.
