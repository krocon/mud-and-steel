# Prompt 251 – Fabrikstadt: Boden- und Straßenbeläge (Kurvige Straßen, Gehsteige, Höfe, Kais, Sandplätze)

> In einer frischen Session im Repo-Ordner ausführen. Empfohlen nach oder parallel zu
> Prompt 250 (`forest_factory.tres`).
> Lies zuerst `CLAUDE.md`, `docs/ARCHITECTURE.md` („Splatting shader“, „Meadow“),
> `docs/MAPS.md`, `prompts/done/071-bodentextur-gleitet-bei-kamerabewegung.md`,
> `prompts/done/218-bocage-landschaft-felder-hecken-und-atmosphaere.md` und
> `prompts/done/239-kettenspuren-karrenwege-und-granatkrater.md`. Im Code:
> `crates/mapgen/src/gen_textures.rs`,
> `crates/bridge/src/terrain_layers.rs`,
> `godot/assets/materials/terrain.gdshader`,
> `godot/assets/materials/terrain_meadow.gdshaderinc`,
> `godot/assets/biomes/forest_factory.tres`,
> `godot/scenes/terrain/terrain.gd`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` und
> `prompts/156-2d-karte.png`.
> **Wichtig:** Reine Darstellung – **keine neuen Geländearten in `crates/sim`**,
> Spielregeln & Golden Hashes bleiben unverändert! Bewegungsregel aus Prompt 071
> zwingend einhalten (keine kameraabhängigen Texturmaßstäbe!).

## 1. Vorlagenanalyse & Ist-Zustand

In `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` sind **fünf klar unterscheidbare
städtische Boden- und Straßenbeläge** die Basis des gesamten Bildcharms – jeder
mit eigener Struktur, Kantenführung und Farbstimmung:

1. **Kurvige Stadtstraßen & Hauptachsen (`ROAD`):**
   - Hell-mittelgraues, warm verwittertes **Kopfsteinpflaster / abgenutzter
     Stadtasphalt** (sRGB `#9a816d`–`#b8ae9e`, leicht wärmer als kalter Beton).
   - **Scharfe, saubere hellgraue Gehsteig-/Bordsteinkanten** entlang beider
     Straßenseiten – auch in engen Kurven und auf geschwungenen Kreuzungen
     (z. B. Kurve um den Ringlokschuppen `M3–N3`, Rathaus-Kreuzung `G8–I9`,
     Süd-Kurve `M12–K14`).
   - **Subtile dunklere Fahrspuren** (zwei bis drei parallele Abnutzungsbahnen,
     teils schmale Straßenbahn-/Rillenschienen-Optik auf den Hauptachsen) folgen
     weich dem Kurvenverlauf.
   - *Ist-Zustand:* `ROAD` nutzt aktuell einförmigen grauen Schotter (`road_gravel`)
     ohne Bordsteinsaum, ohne Kopfsteinpflaster-Feinstruktur und mit sichtbaren
     2-m-Splat-Stufen auf schrägen Kurven.
2. **Städtische Höfe, Plätze & Trümmerboden (`SAND` / `square` in `factory`):**
   - Am Rathausplatz (`H8`), in den Werkshöfen (`I3`, `I13`) und zwischen den
     zerschossenen Backsteinblöcken (`D5–J10`) liegt **warm-staubiger
     Sandstein-/Pflaster- und Trümmerstaubboden** (sRGB `#a69179`–`#c4b299`) mit
     hellen Mörtel-/Steinschutt-Flecken, rissigen Hofplatten und dunklen
     Rußspuren – **keine** glatte Sanddüne und **kein** Rasenteppich.
3. **Hafen-Kais & Lagerflächen (`square` an `K6–P7`, `L9–N10`):**
   - Helle, abgenutzte **Beton-/Werkstein-Kaiflächen** (sRGB `#887768`–`#a89d90`)
     mit Fugenraster, dunklen Öl-/Ladungsflecken, Radspuren und klarem Kontrast
     zu den angrenzenden Straßen.
4. **Vier Eck-Stützpunktplätze (`B2`, `O2`, `B14`, `O14`):**
   - Warme, sonnige **ockergelbe bis hellbraune festgestampfte Sand-/Lehmplätze**
     (sRGB `#a38767`–`#bfa378`) mit kreisenden LKW-Reifenspuren rund um den
     zentralen Fahnenmast und weichem Übergang zum umgebenden Grün.
5. **Stadtrand-Grün & Parkstreifen (`GRASS`):**
   - Gedämpftes, sonnenwarmes **Oliv-Moosgrün** (sRGB `#5b662b`–`#727b33`) ohne
     Frühlingsblumen (`flower_density = 0.0`), leicht fleckig mit trockenen
     Erdflecken, beschränkt auf Waldränder, Uferböschungen und Bauminseln.

## 2. Ziel

1. **Weiche, treppenfreie Kurvenstraßen mit Gehsteigsaum & Fahrspuren (`terrain.gdshader`, `terrain_layers.rs`):**
   - Einen opt-in Shader-Schalter (z. B. `urban_ground: float = 0.0` in
     `BiomePreset` / `terrain.gdshader`, nur für `forest_factory.tres` > 0, damit
     alle bestehenden Karten **Bit-für-Bit unverändert** bleiben!) einführen.
   - Bei `urban_ground > 0.0`:
     - **Kurvige Straßen (`ROAD`):** Splat-Übergang für `ROAD` mit feiner,
       stufenfreier Kantenkontur glätten (`smoothstep` auf dem gefilterten
       Straßengewicht `w[ROAD]` ohne starken Makro-Warp); am Randbereich
       (`w[ROAD]` ca. `0.28..0.52`) einen **hellen, schmalen Gehsteig-/Bordstein-Saum**
       (warmes hellgraues Werkstein-Band mit leichter Fugen-Normale) zeichnen; auf
       der Fahrbahn selbst feines **Kopfsteinpflaster-Relief** (über Pixelgröße
       gefiltert, absolut flimmerfrei nach Prompt 071!) sowie zarte dunklere
       Reifen-/Fahrbahnspuren entlang der Straßenrichtung (`track_tex` oder
       Abstand zum Straßenrand).
2. **Städtischer Trümmer-/Hofboden vs. Sandplatz:**
   - Bei `urban_ground > 0.0` erhält der Hof-/Trümmerboden (`SAND`) feine
     **Steinplatten-/Schuttstaub-Flecken** (kombiniert aus zwei festen
     Weltkoordinaten-Rauschskalen: rissige helle Mörtelflecken, dunkle
     Brand-/Rußflecken, kleinteiliges Schutt-Normalenrelief) – sodass Ruinenviertel
     und Werkshöfe authentisch nach zerschossener Industriestadt aussehen und
     sich klar von den hellen Kurvenstraßen absetzen.
   - Die vier Eck-Stützpunkte (`B2`, `O2`, `B14`, `O14`) behalten ihre wärmere,
     glattere sandige Färbung (ggf. über dezente Abgrenzung/Ringe).
3. **Schlacke-/Schotterbett (`MUD` / `TRACK` in Rangierbahnhöfen):**
   - Bei `urban_ground > 0.0` den `MUD`-Layer (unter den 3D-Gleisfeldern) als
     trockenen, körnigen **dunklen Schlacke- und Gleisschotter** (ohne nassen
     Schlammglanz, hohe Rauheit `~0.92`, körniges Normalen-Detail in warmem
     Rußbraun-Grau) rendern, damit die stählernen `env_rail_track`-Gleise darauf
     messerscharf hervortreten.
4. **Feinschliff der Kurvenpolygone in `build/factory_city/design.py`:**
   - Alle Straßenbreiten, Kreuzungsausrundungen, Plätze (`Rathausplatz`,
     `Werkshöfe`, `Hafenkais`) und Park-Polygone präzise an die neuen
     Bordsteinkanten anpassen, sodass nirgends unsaubere Zacken oder abgeschnittene
     Straßenenden entstehen.

## 3. Prüfen und zeigen

- **Vorher/Nachher-Aufnahmen** über `just factory-city-shots ground_after`:
  - Draufsicht (`compare_top.png`) direkt neben `prompts/156-2d-karte.png`,
  - Schrägansicht (`compare_oblique.png`) direkt neben `fabrikstadt.webp`,
  - Nahaufnahmen von Kurvenstraße + Gehsteig (`bridges`, `town_hall`),
    Hafenkai (`harbor`), Rangierbahnhof (`station`, `roundhouse`) und
    Ruinenviertel (`works`, `south`).
- **Flimmer- & Performance-Prüfung:**
  - `just ground-motion` auf `factory_city` (Kopfsteinpflaster & Bordsteine
    dürfen beim Schwenken nicht flimmern, Regel aus Prompt 071!).
  - `just terrain-bench` vorher/nachher; bestehende Karten (`river_fields`,
    `city_large`) bleiben unverändert.
- `just map-check factory_city`, `just check`, `just selftest`; Golden Hashes
  unverändert.

## 4. Nicht Teil dieses Prompts

- Neue 3D-Kaimauern (Prompt 252), 3D-Gleise/Weichen (Prompt 253) oder Gebäude
  (Prompts 258–268).
- Neue Geländearten oder geänderte Fahrgeschwindigkeiten in `crates/sim`.

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/251-fabrikstadt-boden-und-strassenbelag.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.

## Ergebnis

- **Opt-in `urban_ground`-Terrain-Shader (`godot/assets/biomes/biome_preset.gd`, `forest_factory.tres`, `godot/scenes/terrain/terrain.gd`, `godot/assets/materials/terrain.gdshader`):**
  - Über `urban_ground = 1.0` (Standard `0.0`, alle bestehenden Karten unverändert) werden rein weltkoordinatenbasiert (Prompt 071: `px` blendet nur Detailgewichte) fünf urbane Bodenbeläge gerendert:
    1. **Kurvige Stadtstraßen (`ROAD`):** 5-Tap-geglättete Kanten ohne 2-m-Splat-Treppen, verwitterte Sandstein-Bordsteine/Gehsteigränder, leicht versetztes Kopfsteinpflaster-Feinrelief und kurvenfolgende Fahrspuren.
    2. **Beton-Kais & Plätze (`square` / breite `ROAD`-Flächen):** `4,2 m`-Betonplatten-Fugenraster für Osthafen-Kais, Rathausplatz, Werkshöfe und Drehscheibenvorfeld.
    3. **Städtischer Hof- & Trümmerboden (`SAND`):** Staubig-warmer Sandstein-/Schuttboden mit Mörtel-, Ruß- und feinen `2,4 m`-Plattenfugen in klarer Abgrenzung zu den Straßen.
    4. **Eck-Stützpunktplätze (`TRACK`):** Festgestampfter, sonnenwarmer Sand-/Lehmboden in allen vier Ecklagern (`B2`, `O2`, `B14`, `O14`).
    5. **Gleisschotter (`MUD`):** Trockenes, mattes (`rough = 0.95`) dunkles Schlackebett unter allen Rangierbahnhöfen.
- **Prüfung:** Vergleichs- und Detailbilder in `build/factory_city/wave1_verified/` (`compare_oblique.png`, `compare_top.png`, `town_hall`, `bridges`, `harbor`, `station`, `roundhouse`, `works`, `south`), Bewegungsstabilität über `just ground-motion` (`survey_ground`: `slide 0.04 px/frame`, `ncc 16-32 px = 0.997`), `just map-check factory_city`, `just check` und `just selftest` grün.

