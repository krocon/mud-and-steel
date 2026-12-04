# Prompt 250 – Fabrikstadt: Licht, Farben, Kanalwasser, Schornsteinrauch & Gesamtcharme

> In einer frischen Session im Repo-Ordner ausführen.
> Lies zuerst `CLAUDE.md`, `docs/ARCHITECTURE.md` („Lighting, atmosphere and biomes“,
> „Water“, „Effects“), `docs/PERFORMANCE.md` sowie im Code:
> `godot/assets/biomes/biome_preset.gd`,
> `godot/assets/biomes/forest_factory.tres`,
> `godot/assets/shaders/env_look.gd`,
> `godot/assets/shaders/env_surface.gdshaderinc`,
> `godot/assets/shaders/env_body.gdshaderinc`,
> `godot/assets/materials/water.gdshader`,
> `godot/scenes/world/atmosphere.gd`,
> `godot/scenes/world/effects.gd`,
> `godot/scenes/world/map_objects.gd`,
> `godot/scenes/terrain/map_surround.gd`,
> `data/map_sketches/factory_city.toml`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` und
> `prompts/156-2d-karte.png`.
> **Keine Bilder, Namen oder Assets aus Drittquellen ins Repo.**
> **Wichtig:** Reine Darstellung – **keine Änderungen in `crates/sim`** (bis auf
> etwaige reine Metadaten); Spielregeln & Golden Hashes bleiben unverändert!

## 1. Vorlagenanalyse & Ist-Zustand

Der unverwechselbare Miniatur-Diorama-Charme von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
entsteht aus dem Zusammenspiel von fünf visuellen Säulen, die über das initiale
Basis-Preset `godot/assets/biomes/forest_factory.tres` hinaus noch weiter
verfeinert werden müssen:

1. **Warmes Spätnachmittags-Sonnenlicht aus Südwesten:**
   - Kräftige, warme Gold-Bernstein-Sonne (Azimut ~`225°`, Elevation ~`34–38°`),
     sodass Schlagschatten sauber nach **Nordosten** fallen (wie an den vier
     Lagerfahnen und den hohen Werksschornsteinen der Vorlage).
   - Hoher lokaler Kontrast zwischen sonnenbeschienenen warmen Ocker-/Sandstein-
     und Ziegelflächen und kühlen, tiefen Schieferblau-Schatten (leicht
     entsättigte, kühle Schattenkerne ohne milchiges Auswaschen).
2. **Tiefes Petrol-Teal-Kanal- und Hafenwasser:**
   - In der Vorlage ist das Wasser der Kanäle und des Hafenbeckens ein sattes,
     dunkles **Petrol-Blaugrün** (gemessene Zielwerte im Bild: Hafenmitte sRGB
     `#20343c` / linear `(0.010, 0.031, 0.043)`, flachere Kanalpartien `#3b5d66`–`#4a686d`)
     mit feinen, gerichteten Windkräuseln, sanften Spiegelungen der Kaimauern
     und dezenter heller Wasserlinie direkt an Kaimauer, Brückenpfeilern und
     Frachter-Rumpf – **kein** knalliges Schwimmbad-Königsblau.
3. **Aufsteigende Rauchfahnen aus den Fabrikschornsteinen:**
   - Die Vorlage wird oben in der Mitte (`I2–L3`) und im Südwerk (`K13`) maßgeblich
     von **dichten, nach Nordosten abdriftenden grauen/dunkelgrauen Rauchfahnen**
     aus den hohen Backsteinschornsteinen geprägt (am Nordwerk zwei mächtige
     dunkle Hauptfahnen + eine dünnere Fahne links am Werksturm; am Südwerk eine
     hellere weiße/hellgraue Dampf- und Rauchfahne).
   - Derzeit rauchen unbeschädigte Fabrikschornsteine (`env_chimney_tall`,
     `env_chimney_brick`) auf `factory_city` gar nicht.
4. **Farb-Harmonie von Mauerwerk, Putz, Dächern und Staub:**
   - In `fabrikstadt.webp` ziehen sich warme, staubige Ocker-, Rost- und
     Sandsteintöne durch alle Oberflächen: kein grellweißer Putz, kein grelles
     Pink-Rot, kein kühles Mintgrün. Der leichte Industriedunst/Staub verbindet
     Boden, Trümmer, Backstein und Schieferdächer zu einer einheitlichen Welt.
5. **Stimmiges Umland (`map_surround.gd`):**
   - In der Schrägansicht (`survey_factory_city_oblique`) muss das Umland um
     `factory_city` nahtlos an die warme oliv-ockerfarbene Stadtrand-Palette und
     das Petrol-Wasser am Osthafen und Südkanal anschließen (ohne abrupten
     Farbsprung zum hellgrünen Standard-Wald).

## 2. Ziel

1. **Feinschliff `godot/assets/biomes/forest_factory.tres` & `EnvLook.LOOK["factory"]`:**
   - Sonnenlicht (`sun_color`, `sun_energy`, `sun_elevation_deg`, `sun_azimuth_deg`),
     Himmel/Ambient (`sky_top`, `sky_horizon`, `ground_horizon`, `ambient_energy`),
     Tonemapping/Grading (`exposure`, `contrast`, `saturation`, `color_correction`-
     Gradient mit kühlen Schatten und warmen Gold-Lichtern) und Dunst (`haze_*`)
     iterativ direkt gegen `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` abstimmen.
   - `EnvLook.LOOK["factory"]` in `godot/assets/shaders/env_look.gd` exakt so
     einstellen, dass Baumkronen warm gold-oliv leuchten, Backstein warm
     terrakotta-rostbraun wirkt und Putz/Beton leicht staubig-ocker patiniert sind
     (ohne Wüsten-Lehmverfärbung).
2. **Industrielle Kanalwasser-Optik (`water.gdshader` / `forest_factory.tres`):**
   - `water_shallow`, `water_deep`, `water_shore`, `water_foam`, `water_clarity`
     und `water_absorb` auf das Petrol-Blaugrün der Vorlage kalibrieren.
   - Prüfen, ob in `water.gdshader` bei `quay`-Ufern eine feine dunkle
     Kaimauer-Schattenkante + sehr schmaler, ruhiger weißlicher Saum (statt
     breiter heller Sandstrand-Bänder) optisch geschärft werden kann – opt-in
     bzw. über bestehende Biom-Parameter, damit andere Karten unverändert bleiben.
3. **Rein optische Schornstein-Rauchfahnen (Presentation only, 0 Sim-Änderung):**
   - In Godot (z. B. über `map_objects.gd` / `tall_tower.gd` / `effects.gd` für
     intakte `env_chimney_tall` und ausgewählte `env_chimney_brick` auf Karten mit
     `look = "factory"` oder über optionale Karten-Marker `smoke_*` in
     `data/map_sketches/factory_city.toml`):
     - Langsam aufsteigende, in Windrichtung nach Nordosten abdriftende
       Partikel-Rauchfahnen an der Schornsteinkrone (`z = height_m`), gespeist aus
       den vorhandenen weichen Rauch-Texturen (`effect_textures.gd`), mit
       unterschiedlicher Dichte/Farbe (dunkelgrau-rußig am Nordwerk `K3`/`L3`/`I2`,
       heller grau-weiß am Südwerk `K13`).
     - Automatisch gestoppt, sobald der Schornstein zerstört (`Damaged`/`Ruin` oder
       umgestürzt) ist; deterministisch per Spielzeit bzw. bei Pause stillstehend;
       auf Qualitätsstufe `low` ausgedünnt oder aus.
4. **Umland-Abgleich (`map_surround.gd`):**
   - Sicherstellen, dass `map_surround.gd` bei `look = "factory"` dieselben
     `layer_tint`, `meadow_tint`, `water_*` und `env_foliage`-Werte übernimmt,
     sodass der Rand der 1024-m-Karte harmonisch ins Umland übergeht.

## 3. Prüfen und zeigen

- Vergleichsbilder über `just factory-city-shots light_after` (besonders
  `compare_oblique.png`, `compare_top.png`, `survey_factory_city_works`,
  `survey_factory_city_harbor`, `survey_factory_city_south`) direkt neben
  `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` legen und Farbwerte (Wasser,
  Straßen, Dächer, Schatten, Rauch) visuell prüfen.
- Bestehende Biome (`forest`, `forest_bocage`, `forest_autumn`, `desert`,
  `winter`) bleiben **Bit-für-Bit unverändert** (Stichprobe z. B. `river_fields`).
- Bildrate (`just bench-view` oder Messung auf `factory_city` in `high`/`medium`/`low`
  mit aktiven Rauchfahnen): maximal 1–2 % Mehrkosten durch Schornsteinrauch.
- `just check`, `just selftest`; Golden Hashes unverändert.

## 4. Nicht Teil dieses Prompts

- Neue 3D-Gebäude-, Brücken- oder Baummodelle (Prompts 252–268).
- Änderungen an den Bodentexturen selbst (Prompt 251).
- Spielwirksamer Rauch / Sichtsperre durch Fabrikschornsteine (bleibt rein optisch).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/250-fabrikstadt-licht-farben-und-atmosphaere.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.

## Ergebnis

- **Licht, Farblook & Wasser (`godot/assets/biomes/biome_preset.gd`, `forest_factory.tres`, `env_look.gd`, `water.gdshader`, `water.gd`):**
  - Spätnachmittagssonne aus Südwesten (`225°`, Elevation `36°`, `sun_color = (1.0, 0.89, 0.72)`, `sun_energy = 2.45`), kühle Schiefer-Schatten und warmes Gold-Grading über `color_correction`, `roof_tint = (0.68, 0.44, 0.32, 0.18)` sowie `"factory"`-Look (`EnvLook.LOOK["factory"]`: warm gold-olives Laub, subtiler Mauerwerksstaub `dust = 0.05`).
  - Opt-in-Parameter `water_shore_width` und `water_quay_rim` (Standard `7.0` / `0.0`, andere Biome Bit-für-Bit unverändert) auf `forest_factory.tres` (`water_shallow = (0.11, 0.34, 0.41)`, `water_deep = (0.042, 0.17, 0.24)`, `water_shore_width = 2.0`, `water_quay_rim = 1.0`) für sattes Petrol-Teal-Kanalwasser mit dunklem Kaimauer-Schattensaum.
- **Rein optische Schornstein-Rauchfahnen (`godot/scenes/world/effect_library.gd`, `tall_tower.gd`, `map_objects.gd`):**
  - Partikel-Presets `chimney_smoke_heavy` (54 Partikel, dunkler Kohle-Rauch an `env_chimney_tall`) und `chimney_smoke_light` (38 Partikel, hellgrauer Werkrauch an ausgewählten intakten `env_chimney_brick`) mit `preprocess = 10.0` (sofort sichtbare, nach Nordosten driftende Fahnen ab Frame 0); automatisches Abschalten bei Beschädigung/Einsturz, anderen Biomen oder Qualitätsstufe `low`.
- **Umland (`godot/scenes/terrain/map_surround.gd`):** `"factory"` in `BIOME_TREES` ergänzt.
- **Prüfung:** Vergleichsbilder in `build/factory_city/wave1_verified/` (`compare_oblique.png`, `compare_top.png`, `survey_factory_city_works_00.5.png`, `south_00.5.png`, `harbor_00.5.png`), `just check` und `just selftest` grün.

