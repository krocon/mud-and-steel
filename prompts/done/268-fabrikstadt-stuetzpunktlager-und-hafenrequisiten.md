# Prompt 268 – Fabrikstadt: Stützpunktlager (Fahnen, Baracken, LKW) & Hafen-/Platz-Requisiten

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md` sowie im Code:
> `tools/blender/kit/field_props.py` (`truck_parked`),
> `tools/blender/kit/parts_dumps.py` (`dump_ammo`, `dump_fuel`),
> `tools/blender/kit/buildings.py` (`barracks`),
> `tools/blender/kit/industrial.py`,
> `assets-src/blueprints/neutral/env_truck_parked.toml`,
> `assets-src/blueprints/neutral/env_barracks.toml`,
> `assets-src/blueprints/neutral/env_dump_ammo.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `godot/scenes/world/map_objects.gd`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (die 4 farbigen Eck-Stützpunkte
> `B2` Rot, `O2` Blau, `B14` Grün, `O14` Gelb mit Fahnenmasten, Planen-LKW,
> Tank-LKW, Rundbogen-Baracken/Nissenhütten; außerdem Stückgut-Stapel, Kisten,
> Fässer, Handkarren und kleine LKW/Lieferwagen auf dem Rathausplatz `H8` und
> den Hafenkais `K6–O10`) und `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Neue Requisiten-IDs (`env_flag_camp`,
> `env_quonset_hut`, `env_harbor_cargo`) erweitern `data/objects.toml` gewollt
> (Hashes sauber prüfen, Gegenprobe bestätigen und dokumentiert aktualisieren).

## 1. Vorlagenanalyse & Ist-Zustand

Die kleinen erzählerischen Details machen den lebendigen Miniatur-Charme von
`docs/.vorlagen/fabrikstadt/fabrikstadt.webp` erst richtig rund:

1. **Vier Eck-Stützpunktlager (`B2` Rot, `O2` Blau, `B14` Grün, `O14` Gelb):**
   - Auf jedem der vier warm-sandfarbenen Eckplätze steht zentral ein hoher
     **Stahl-Fahnenmast auf rundem Betonsockel** mit wehender einfarbiger
     Stützpunkt-Fahne (Rot NW, Blau NE, Grün SW, Gelb SE – reine Demo-Kulisse,
     entspricht den vier bunten Kreisen auf `prompts/156-2d-karte.png`!).
   - Im Kreis um jeden Fahnenmast stehen:
     - 1–2 **Wellblech-Rundbogenbaracken / Nissenhütten** (`~14 × 6 × 4 m`,
       olivgraues/verzinktes Wellblech-Tonnengewölbe mit Stirntür),
     - 4–5 **geparkte Militär-/Versorgungs-LKW** (Planen-LKW, geschlossener
       Koffer-/Tank-LKW in warmem Oliv-Khaki mit dunklen Reifen und
       Fahrerhaus),
     - Kleine **Kisten- und Benzinfass-Stapel** mit Abdeckplanen.
2. **Hafenkai-Ladegut & Rathausplatz-Leben (`K6–O10`, `H8`):**
   - Entlang beider Hafenkais (`ref_ne.png`, `ref_se.png`) liegen zwischen den
     Kränen und dem Frachter **dichte Stückgut-Inseln**: Holzkisten-Stapel,
     liegende & stehende Ölfässer, abgespannte Planen-Güter, kleine
     **Stahl-Gleiswagen / Kai-Karren**, Kabeltrommeln und vereinzelte
     geparkte Hafen-LKW!
   - Auf dem **Rathausplatz (`H8`, `ref_nw.png`)** stehen 2–3 zivile/graue
     **Lieferwagen/LKW** und kleine Kisten-/Sandsack-Gruppen rund um das
     Platz-Zentrum.
- *Ist-Zustand:* Derzeit fehlen die vier markanten Lager-Fahnenmasten, die
  Nissenhütten-Form und die detailreichen Hafenkai-Stückgutgruppen; auf den
  Kais liegen nur vereinzelte kleine `env_dump_ammo`.

## 2. Ziel

1. **Neues Stützpunkt-Fahnenmast-Requisit `env_flag_camp` (`1,8 × 1,8 × 18,0 m`, `blocks = "none"`):**
   - Runder Werkstein-/Betonsockel, hoher dunkler Stahlmast mit Kugelspitze
     und leicht gewellter Fahne in 4 Varianten (`Red`, `Blue`, `Green`, `Yellow`
     – umgesetzt über passende Materialslots / Vertex-Farben oder kleine
     Flaggen-Shader-Tönung, Budget `≤ 350 Tris`).
   - Optional in `env_flag_camp` oder `map_objects.gd` dezentes Fahnenflattern
     über bestehende Wind-Uniforms.
2. **Neue Rundbogen-Lagerbaracke / Nissenhütte `env_quonset_hut` (`14,0 × 6,4 × 4,0 m`):**
   - Authentische 1940er-Wellblech-Nissenhütte (`Intact`, `Damaged`, `Ruin`,
     geripptes halbrundes Wellblechdach, Stirnwände mit Tür + 2 Fenstern,
     kleiner Ofenrohr-Kamin; `blocks = "all"`, Budget `≤ 1 200 Tris`).
3. **Neues Hafen-Stückgut-Cluster `env_harbor_cargo` (`8,0 × 5,0 × 2,6 m`, `blocks = "large"`):**
   - Drei abwechslungsreiche, dicht arrangierte Kai-Requisiten-Inseln:
     - `Crates`: gestapelte Holzkisten verschiedener Größen, Seilrollen & Palette,
     - `Barrels`: Batterie aus stehenden & liegenden Metall-Ölfässern + Plane,
     - `Timber`: aufgebockte Holzstämme, Stahlträger und ein kleiner Kai-Karren.
   - Budget `≤ 1 200 Tris` je Variante (MultiMesh-instanziert, `range = 700 m`).
4. **Detaillierte Ausstattung auf `factory_city` (`build/factory_city/design.py`):**
   - Die 4 Ecklager (`B2` `Red`, `O2` `Blue`, `B14` `Green`, `O14` `Yellow`)
     mit `env_flag_camp` (knapp neben dem Startpunkt oder exakt im Zentrum der
     Demo-Lager), `env_quonset_hut`, geparkten `env_truck_parked` (`Tilt`,
     `Loaded`, `Bows`) und `env_harbor_cargo` exakt nach `fabrikstadt.webp`
     ausstatten.
   - Nordkai (`J6–P8`), Südkai (`L9–O10`) und Rathausplatz (`H8`) großzügig
     und realistisch mit `env_harbor_cargo`-Clustern und geparkten LKW beleben.

## 3. Prüfen und zeigen

- `just env env_flag_camp env_quonset_hut env_harbor_cargo && just validate-env env_flag_camp env_quonset_hut env_harbor_cargo`
- `just building-preview` für jedes der 3 Modelle neben
  `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`.
- `just import && just thumbnails --only=env_flag_camp,env_quonset_hut,env_harbor_cargo && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots props_after` (`harbor`, `town_hall`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes sauber dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Spielwirksame Eroberungsfahnen (die 4 Lagerfahnen sind reine Demo-Kulisse;
  Spielbarkeit folgt später).
- Hafenkräne (Prompt 264) und Frachter (Prompt 265).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/268-fabrikstadt-stuetzpunktlager-und-hafenrequisiten.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Drei neue Lager- & Hafenrequisiten in `tools/blender/kit/industrial.py`, Blueprints & Katalog/Regeldateien (`data/catalog/neutral.toml`, `data/objects.toml`, `data/destruction.toml`, `data/vision.toml`, `godot/scenes/world/map_objects.gd`):
  - `env_flag_camp` (`10,5 × 2,6 × 24 m`, 168/800 Tris, `blocks = "none"`, Varianten `Red`, `Blue`, `Green`, `Yellow` über saubere `Canvas`-UV-Farbcodes `UV.x = 200..203` in `env_body.gdshaderinc` ohne Seiteneffekte auf bestehende Objekte),
  - `env_quonset_hut` (`14,0 × 6,4 × 4,0 m`, 600/1 200 Tris, `Intact`/`Damaged`/`Ruin`): authentische 1940er-Wellblech-Nissenhütte mit Rippen, Stirntür, Fenstern & Ofenrohr,
  - `env_harbor_cargo` (`8,0 × 5,0 × 2,6 m`, 492/1 200 Tris, `blocks = "large"`, `Crates`/`Barrels`/`Timber`): Kistenstapel mit Kabeltrommel, Ölfass-Batterie mit Plane sowie Rundholz/Stahlträger mit Kai-Karren.
- Alle 4 Ecklager (`B2` Rot, `O2` Blau, `B14` Grün, `O14` Gelb) mit zentraler Lagerfahne und äußerem Ring aus Nissenhütten, LKW und Stückgut (außerhalb des 55 m-Start-Freiradius) sowie Nord-/Südkai und Rathausplatz auf `factory_city` ausgestattet. `validate-env`, `glb_check`, `just check` und `just selftest` grün; Golden Hashes in `determinism.rs` (`0x0a9e_2c68_02b3_d888`) und `economy.rs` (`0x12c9_8fee_e547_e926`) dokumentiert aktualisiert.
