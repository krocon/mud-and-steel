# Prompt 253 – Fabrikstadt: Schienennetz, Weichen, Prellböcke & detailgetreue Güterwagen

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Material slots“,
> „Surfaces per building“), `docs/SOURCES.md`, `docs/SCALE.md`,
> `prompts/155-industriebauten-fabriken-hafen-gueterzuege.md` sowie im Code:
> `tools/blender/kit/industrial.py` (`rail_track`, `freight_wagon`),
> `assets-src/blueprints/neutral/env_rail_track.toml`,
> `assets-src/blueprints/neutral/env_wagon_box.toml`,
> `assets-src/blueprints/neutral/env_wagon_hopper.toml`,
> `assets-src/blueprints/neutral/env_wagon_flat.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `godot/scenes/world/map_objects.gd`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (Bahngleise & Züge in `B0–D3`,
> `A7–E10`, `A10–F13`, `C16–G15`, `N5–P7`, `L6–P7`, `O9–P10`) und
> `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Neue Varianten an bestehenden Objekten oder neue
> Katalogobjekte (`env_locomotive`, `env_wagon_tank`, `env_rail_buffer`) ändern
> den Golden Hash gewollt – Ursache prüfen, Gegenprobe bestätigen, Hashes sauber
> aktualisieren und im Commit nennen.

## 1. Vorlagenanalyse & Ist-Zustand

In `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` prägen die ausgedehnten
Rangierbahnhöfe und ihre bunten, realistisch gealterten Güterzüge sofort den
Charakter der West- und Ostseite:

1. **Schienenbelag & Gleisgeometrie:**
   - Dichte, saubere **parallele Schienenstränge** auf dunklem, rußbraun-grauem
     Schotterbett mit eng liegenden Holzschwellen, feinen glänzenden
     Stahl-Schienenköpfen, **sichtbaren Weichen-Abzweigen** (z. B. am
     Ringlokschuppen-Fächer `N5–P7`, an den Güterschuppen `B12–E13`, bei der
     Abzweigung `B8` und am NW-Kai `D2–C4`), **Stahl-Prellböcken** an
     Stumpfgleisen und **bündig eingelassenen Pflaster-Bahnübergängen**, wo
     Straßen die Gleise kreuzen (`E10`, `E13–F13`, `C3`).
   - *Ist-Zustand:* `env_rail_track` (`Intact` 10 m / `Short` 5 m) existiert als
     schlichter erster Quader-Prototyp; Weichen, Prellböcke, Bahnübergänge und
     echtes Trapez-Schotterprofil mit Schienenfuß/-kopf fehlen noch.
2. **Güterwagen in den Farben & Formen der Vorlage:**
   - **Gedeckte Güterwagen (`env_wagon_box`):** In `fabrikstadt.webp` sofort
     erkennbar als gemischte Zugverbände aus **ockergelben/senfgelben**
     Kühl-/Stückgutwagen (`A7–C8`, `A11–C12`, `N6–P6`) und **warmen
     oxblood-/terrakottaroten** Holzkastenwagen (`B8–C9`, `B15–D15`, `O6–P7`)
     mit leicht gewölbtem dunkelgrauem Blech-/Teerpappedach, vertikalen
     Holzplanken-Streben, seitlichen Schiebetüren, Pufferbohlen und Radsätzen!
     *Ist-Zustand:* `env_wagon_box` ist aktuell nur ein eintöniger graugrüner
     Quader (`Paint`-Slot mit neutraler Tarnfarbe).
   - **Offene Kohlen-/Schüttgutwagen (`env_wagon_hopper`):** Dunkel-rostbraune
     bis anthrazitfarbene Stahlwände mit vertikalen Außenrippen und gehäufter
     schwarzer Kohlenladung (teilweise auch leer als Kontrast).
   - **Beladene Flachwagen (`env_wagon_flat`):** Dunkles Holzdeck mit
     Seitenrungen, beladen mit Holzkisten, gestapelten Baumstämmen oder
     abgedeckter Planenfracht.
   - **Kesselwagen (`env_wagon_tank`, neu):** Zylindrischer dunkler/silbergrauer
     Stahlkessel mit Dom, Laufsteg und Leiter auf Untergestell (explosiv nach
     Fuel-Dump-Regel für die späteren Spielregeln, steht nahe den Tanklagern
     `A10–B11` und am Nordwerk/Osthafen).
   - **Schlepptender-Rangierlok (`env_locomotive`, neu):** Kompakter dunkler
     Dampflok-Kessel mit Schornstein, Dampfdom, rotem Fahrwerk/Rädern, Führerhaus
     und kurzem Kohlen-Tender – als markanter Blickfang am Ringlokschuppen-Fächer
     (`O6`) und im West-Rangierbahnhof (`B7`).

## 2. Ziel

1. **`env_rail_track` verfeinern (`tools/blender/kit/industrial.py`):**
   - Schotterbett als **abgeschrägtes Trapezprofil** (dunkler Schlackeschotter,
     weiche Kante ins Gleisbett), präzise Holzschwellen mit leichter Variation,
     T-Profil-Stahlschienen mit glänzender Oberkante und dunklen Schienenstegen.
   - Neue Varianten an `env_rail_track`:
     - `Crossing` (`dims_m = [10.0, 2.8, 0.24]`): gepflasterter/bebohlter
       Bahnübergang mit eingelassenen Rillenschienen für Straßenkreuzungen.
     - `Buffer` (`dims_m = [3.5, 2.8, 1.35]`): schwerer genieteter Stahl-Prellbock
       mit Holzbalken für Gleisenden (`C4`, `B9`, `D13`, `P7`, `O10`).
     - Optional `SwitchL` / `SwitchR` (`dims_m = [10.0, 4.2, 0.24]`): schlanke
       Weichenzunge mit Herzstück für die Gleisfächer.
2. **`env_wagon_box`, `env_wagon_hopper`, `env_wagon_flat` optisch auf Vorlagen-Niveau heben:**
   - **`env_wagon_box`:** Saubere gewölbte Dachkontur, erkennbare
     Stirn-/Seiten-Fachwerkstreben, Schiebetür mit Führungsschiene, Rangiertritte,
     Puffer und Speichen-/Scheibenräder genau auf Spurweite `1,435 m` (passend auf
     `env_rail_track`!). Zwei Farbvarianten für authentische bunte Züge:
     `Intact` (warmes **Oxblood-/Güterwagen-Rotbraun**, z. B. über `Wood`/`Stone`/
     `Plaster`-Materialslot oder `[surface]`), `Yellow` (warmes **Ockergelb/Senfgelb**
     wie die langen gelben Züge in `fabrikstadt.webp`!), plus `Damaged` (aufgerissenes
     Dach, schiefe Tür) und `Ruin` (ausgebranntes Stahlskelett).
   - **`env_wagon_hopper`:** Außenrippen am Stahlkasten, Bremsbühne an einem Ende,
     geformter Kohlenhaufen (`Intact`), leere/angeschossene Variante (`Damaged`),
     verbogenes Wrack (`Ruin`).
   - **`env_wagon_flat`:** Holzbohlendeck, seitliche Rungen, detaillierte Ladung
     (verschnürte Kisten, Holzstämme, Planenpaket) in `Intact`/`Damaged`/`Ruin`.
3. **Neue Rollmaterial-Modelle (Katalog + Regeln + Blueprints, ≤ 1 500 Tris je Modell):**
   - `env_wagon_tank` (`10,5 × 3,0 × 4,0 m`, `Intact`/`Damaged`/`Ruin`, explosiv
     wie `env_tank_storage`/`env_dump_fuel`, `blocks = "large"`).
   - `env_locomotive` (`16,5 × 3,1 × 4,3 m`, Dampf-Rangierlok mit Tender,
     `Intact`/`Damaged`/`Ruin`, `blocks = "all"`).
4. **Aktualisierung auf `factory_city` (`build/factory_city/design.py`):**
   - Gemischte gelbe & rotbraune Güterzüge exakt wie in `fabrikstadt.webp` auf
     allen Gleisfeldern zusammenstellen; 2–3 `env_locomotive` am Ringlokschuppen
     (`O6`) und im West-Rangierbahnhof (`A7`/`B11`), `env_wagon_tank` am
     West-Tanklager (`A10–B11`), `Crossing`-Gleisstücke an Straßenübergängen und
     `Buffer` an allen Stumpfgleis-Enden platzieren.

## 3. Prüfen und zeigen

- `just env env_rail_track env_wagon_box env_wagon_hopper env_wagon_flat env_wagon_tank env_locomotive`
- `just validate-env env_rail_track env_wagon_box env_wagon_hopper env_wagon_flat env_wagon_tank env_locomotive`
- `just building-preview` für jedes geänderte/neue Rollmaterial-Modell neben
  `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`.
- `just import && just thumbnails --only=env_rail_track,env_wagon_box,env_wagon_hopper,env_wagon_flat,env_wagon_tank,env_locomotive`
- `just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots rails_after` (Nahaufnahmen `station`, `roundhouse`,
  `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes sauber dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Fahrende Züge (Prompt 119).
- Bahnhofshalle (Prompt 260) und Ringlokschuppen (Prompt 261).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/253-fabrikstadt-schienennetz-und-gueterwagen.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.

## Ergebnis

- **Gleisnetz `env_rail_track` (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_rail_track.toml`, `data/objects.toml`):**
  - Trapezförmiges Schlackeschotterbett, dunkle Holzschwellen und zweistufige Stahlschienen (`1,435 m` Regelspur, `264/800 Tris`) in sechs Varianten: `Intact` (10 m), `Short` (5 m), `Crossing` (gepflasterter/bebohlter Bahnübergang), `Buffer` (genieteter Stahl-Prellbock mit Holzbalken & Warntafel), `SwitchL` und `SwitchR` (Weichenabzweige).
- **Güterwagen & neues Rollmaterial (`tools/blender/kit/industrial.py`, `tools/blender/kit/env.py`, `tools/glb_check.py`, Blueprints, `data/catalog/neutral.toml`, `data/objects.toml`, `data/destruction.toml`, `data/fire.toml`, `data/vision.toml`, `godot/scenes/world/map_objects.gd`):**
  - `env_wagon_box` (`732/800 Tris`): gewölbtes Dach, Fachwerkstreben, Schiebetür, Lüfterklappen, exakte Spurweite-Radsätze in `Intact` (oxblood-rotbraun), `Yellow` (ockergelb über `[surface] plaster = "yellow"`), `Damaged` und `Ruin`.
  - `env_wagon_hopper` (`588/800 Tris`): verrippter Stahlkasten, Bremsbühne und geformter Kohlenhaufen (`Intact`/`Damaged`/`Ruin`).
  - `env_wagon_flat` (`652/800 Tris`): Holzdeck, Seitenrungen, Baumstämme, Kisten & Planenladung (`Intact`/`Damaged`/`Ruin`).
  - Neu: `env_wagon_tank` (`760/1500 Tris`, glatter zylindrischer Stahlkessel mit Dom, Laufsteg & Leiter; explosiv in `data/fire.toml`, `blocks = "large"`).
  - Neu: `env_locomotive` (`1160/1500 Tris`, DRG-inspirierte schwarze Dampflok mit rotem Fahrwerk, 4 gekuppelten Treibachsen, Schornstein, Führerhaus & 3-achsigem Tender, `blocks = "all"`).
- **Platzierung auf `factory_city` (`build/factory_city/design.py`):**
  - 832 3D-Gleissegmente inkl. automatischer `Crossing`-Bahnübergänge an allen Straßenkreuzungen, `Buffer`-Prellböcken an Stumpfgleis-Enden und `SwitchR`-Weichen sowie 85 Rollmaterial-Einheiten (lange gelbe & oxblood-rote Zugverbände, Kesselwagen am West-Tanklager, 3 Dampfloks am West-Bahnhof, SW-Rangierfeld und Ringlokschuppen-Fächer).
- **Prüfung:** Alle 6 Modelle über `just validate-env` und `python3 -I tools/glb_check.py` (576 GLBs) grün, `just units-web-sync`, `just catalog-doc`, Vergleichsbilder in `build/factory_city/wave1_verified/` (`station`, `roundhouse`, `compare_oblique.png`), Golden Hashes dokumentiert aktualisiert (`0xe80e_8878_a06c_bd46` / `0x1e71_3ee5_b8e9_5dea`), `just check` und `just selftest` grün.

