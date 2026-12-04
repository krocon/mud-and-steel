# Prompt 259 – Fabrikstadt: Südwerk-Fabriken, Kesselhäuser & schlanke Stahl-/Backstein-Fördertürme

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Empfohlen nach oder parallel zu Prompt 258 (Nordwerk).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md` sowie im Code:
> `tools/blender/kit/industrial.py`,
> `tools/blender/kit/landmarks.py` (`mine_headframe`, `water_tower`),
> `assets-src/blueprints/neutral/env_factory_hall.toml`,
> `assets-src/blueprints/neutral/env_mine_headframe.toml`,
> `assets-src/blueprints/neutral/env_water_tower.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (Süd-Fabrikkomplex `I11–N12`
> & `I13–L14`, Zwillings-Schornstein-Fabrik `I14–J14`, zentrale Südhalle `K13`,
> zerschossene Werkshallen `I12–J12` & `L11–M12`, sowie die markanten schlanken
> Backstein-/Stahlfachwerk-Türme in `D4`, `E2`, `G12`, `H14`, `N10`, `N14`) und
> `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Neue Katalogobjekte (`env_factory_boiler`,
> `env_industrial_tower`) erweitern `data/objects.toml` und `data/destruction.toml`
> gewollt (Hashes prüfen, Gegenprobe bestätigen, sauber dokumentiert aktualisieren).

## 1. Vorlagenanalyse & Ist-Zustand

Im südlichen und mittleren Teil von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
stechen zwei eigene Industriebautypen hervor, die sich klar vom großen Nordwerk
unterscheiden:

1. **Zwillings-Schornstein-Kesselhaus & Süd-Backsteinfabriken (`I14–J14`, `K13`, `L11–N11`):**
   - Kompakte, wuchtige **2- bis 3-geschossige rote Backstein-Fabrikgebäude**
     (`~36 × 22 × 14 m`) mit hohem gekröpftem **Attika-/Treppengesims**,
     schmalen, hohen Rundbogenfenstern in Gruppen, großem verglastem
     **Flach-/Satteldach mit Dachoberlicht**, und **direkt aus dem Dach
     aufragenden Zwillings- bzw. Einzelschornsteinen** (warmes Rost-Terrakotta
     `#8b4c34` mit rußiger Spitze und dunklem Eisenring)!
   - In `I11–J12` und `L11–M11` stehen **halb zerstörte Backsteinfabriken**,
     deren Giebel und Dachstühle aufgerissen sind, während ein eckiger
     Backstein-Treppenturm oder Kamin weiter aufragt und heller Ziegelschutt
     in den Hof fließt.
2. **Schlanke Backstein- und Stahlfachwerk-Türme (`D4`, `E2`, `G12`, `H14`, `N10`, `N14`):**
   - Über die gesamte Stadt verteilt setzt `fabrikstadt.webp` charakteristische
     **schlanke Vertikal-Akzente** (`~8 × 8 m` Grundfläche, `22–28 m` hoch):
     - **Gemauerte Industrie-/Signal-/Schlauch-Türme** (`D4`, `E2`, `H14`, `I12`):
       schmaler quadratischer Backstein-/Sandstein-Turm mit schmalen
       Bogenfenstern, vorkragender oberer Plattform/Brüstung und flachem
       Blechdach.
     - **Offene Stahlfachwerk-Förder-/Ladetürme** (`N10` am Stichkanal, `N14`
       westlich des gelben Lagers, `G12` am Südkanal): filigranes
       rostbraun-anthrazitfarbenes Stahlfachwerk-Gerüst mit oberer
       Seilscheiben-/Kranplattform und kleinem Maschinenhaus am Fuß!
   - *Ist-Zustand:* Derzeit stehen dort behelfsweise generische `env_water_tower`
     und `env_mine_headframe`, deren Silhouetten nur grob passen.

## 2. Ziel

1. **Neues Kesselhaus / Zwillings-Schornstein-Werk `env_factory_boiler` (`38,0 × 24,0 × 28,0 m` inkl. Zwillingsschloten):**
   - 2-geschossige rote Backsteinfabrik (`[surface] brick = "red", roof = "slate"`)
     mit markanter Pilastergliederung, Rundbogenfenstern, dunklem Satteldach
     mit Oberlichtband und **zwei runden, rußgekrönten Backsteinschornsteinen**
     (Variante `Twin` / `Intact` für `I14–J14`), sowie Einzel-Schornstein-Variante
     `Single` (für `K13` und `M11`), plus `Damaged` (aufgerissenes Dach, ein
     Schornstein gekappt) und `Ruin` (ausgebrannte Backstein-Hülle mit
     Schuttberg). Budget `≤ 3 000 Tris`.
2. **Neuer kompakter Industrie-/Förderturm `env_industrial_tower` (`9,0 × 9,0 × 26,0 m`):**
   - Zwei architektonisch getrennte `Intact`-Stile (plus je `Damaged` & `Ruin`,
     Fallregel in `tall_tower.gd` optional oder Standard-Ruin):
     - `Brick` (`Intact`): schlanker quadratischer Backstein-Wasserturm /
       Werksturm mit Ecklisenen, Bogenfenstern, vorkragender Brüstung und
       kleinem Walmdach (`D4`, `E2`, `H14`, `F3`, `G3`).
     - `Gantry`: offener, dunkelrostiger Stahlfachwerk-Turm (4 schräge
       Eckstiele, diagonale Fachwerk-Kreuze, obere Wartungsbühne mit Geländer,
       Treppenleiter, `N10`, `N14`, `G12`).
   - Budget `≤ 1 800 Tris` je Variante.
3. **Einsatz auf `factory_city` (`build/factory_city/design.py`):**
   - Alle Südwerk-Standorte (`I14–J14`, `K13`, `I12–J12`, `L11–N11`) mit
     `env_factory_boiler` (`Intact` / `Single` / `Damaged`) und alle 7
     Turmpunkte (`D4`, `E2`, `F3`, `G3`, `G12`, `H14`, `N10`, `N14`) mit
     `env_industrial_tower` (`Brick` / `Gantry`) exakt nach `156-2d-karte.png`
     und `fabrikstadt.webp` bestücken.

## 3. Prüfen und zeigen

- `just env env_factory_boiler env_industrial_tower && just validate-env env_factory_boiler env_industrial_tower`
- `just building-preview env_factory_boiler --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
- `just building-preview env_industrial_tower --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
- `just import && just thumbnails --only=env_factory_boiler,env_industrial_tower && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots south_works_after` (`south`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes sauber dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Nordwerk-Hauptkomplex (Prompt 258), Betonsilos & Großtanks (Prompt 266).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/259-fabrikstadt-suedwerk-und-foerdertuerme.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Zwei neue Industrie-Typen in `tools/blender/kit/industrial.py`, Blueprints & Katalog/Regeldateien (`data/catalog/neutral.toml`, `data/objects.toml`, `data/destruction.toml`, `data/fire.toml`, `data/vision.toml`, `godot/scenes/world/map_objects.gd`):
  - `env_factory_boiler` (`38 × 24 × 28 m`, 1 432/3 000 Tris, `Intact` Zwillings-Schornstein, `Single` Einzel-Schornstein, `Damaged`, `Ruin`) — 2-geschossige rote Backstein-Kesselhäuser mit Schiefer-Oberlichtdach & integrierten rußgekrönten Schloten;
  - `env_industrial_tower` (`9 × 9 × 26 m`, 572/2 200 Tris, `Intact` schlanker Backstein-Signalturm mit Gesims-Galerie & Walmdach, `Gantry` offener rostiger Stahlfachwerk-Förderturm mit Seilscheiben & Maschinenhaus, `Damaged`, `Ruin`).
- Alle Südwerk-Standorte (`I14–J14`, `K13`, `I12–J12`, `L11–N11`) und 8 Turmstandorte (`D4`, `E2`, `F3`, `G3`, `G12`, `H14`, `N10`, `N14`) auf `factory_city` bestückt; `validate-env`, `just check` und `just selftest` grün.
