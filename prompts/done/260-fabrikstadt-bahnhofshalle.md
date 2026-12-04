# Prompt 260 – Fabrikstadt: Große Gewölbe-Bahnhofshalle (Westbahnhof `B6–D7`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Material slots“,
> „Surfaces per building“, „Polygon and texture budgets“), `docs/SOURCES.md`
> sowie im Code:
> `tools/blender/kit/industrial.py` (`station_vault`),
> `tools/blender/kit/city_landmarks.py` (`station_shed`, `station_front`),
> `assets-src/blueprints/neutral/env_station_vault.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (monumentale gewölbte
> Bahnhofshalle im linken Mittelgrund, Planquadrate `B6–D7`, Nahansicht
> `ref_nw.png`) und `prompts/156-2d-karte.png`.
> **Wichtig:** Wenn die Außenmaße in `data/catalog/neutral.toml` beibehalten
> oder nur die 3D-Geometrie & `[surface]`-Parameter von `env_station_vault`
> überarbeitet werden, bleiben `crates/sim` und die Golden Hashes **unverändert**!
> (Falls die Länge auf die exakte 2D-Plan-Länge ~`130 × 48 m` angepasst wird,
> Katalogmaß + `objects.toml`-Prüfung und ggf. Golden Hash beachten.)

## 1. Vorlagenanalyse & Ist-Zustand

Die **große Gewölbe-Bahnhofshalle (`B6–D7`)** ist das markanteste Einzelbauwerk
auf der Westseite von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`:
- **Geschwungenes Stahl-und-Glas-Tonnendach:**
  - Elegante halbkreisförmig-segmentbogige Dachschale in **kühlem, verwittertem
    Zink-/Schiefergrau** (`#5a6065`–`#757a7e`) mit deutlich plastischen
    **Bogenrippen / Quergurten** (alle ~`8 m`),
  - Durchlaufendes, erhöhtes **verglastes First-Oberlichtband (Dachreiter)**
    über die gesamte Hallenlänge mit seitlichen schmalen Oberlicht-Zonen,
- **Sandstein-/Ocker-Bogenfassade an beiden Giebelseiten:**
  - Warmes, sonniges **Sandstein-Ocker / Gelb-Backstein** (`#b59867`–`#9a7d52`,
    `Stone` Kind 1 `ASHLAR` mit `[surface] stone = "sand"`) rahmt den riesigen
    Bogen der Stirnwand ein!
  - Kräftige **gemauerte Eckpfeiler / Pylone** links und rechts des Bogens mit
    abgesetzten Kapitellen und rundem Gesimsband,
  - **Riesige verglaste Bogen-Vorhangfassade** in der Giebelöffnung:
    filigranes dunkles Eisensprossen-Raster (radiale Bögen + vertikale Pfosten),
    durch das die dunkle Hallentiefe spürbar wird, darunter 3–4 rundbogige
    Gleis-/Eingangstore!
- **Seitliche Längs-Arkade & flacher Seitenanbau:**
  - Entlang der südwestlichen Bahnsteig-Längsseite (zu den Gleisen hin) eine
    rhythmische Reihe hoher **Sandstein-Rundbogenfenster** zwischen kräftigen
    Strebepfeilern;
  - Auf der nordöstlichen Rückseite ein etwas niedrigerer, paralleler
    **Begleittrakt / Nebenhalle** mit eigenem flachem Satteldach (wie in
    `ref_nw.png` direkt hinter dem Hauptgewölbe!).
- *Ist-Zustand:* Das aktuelle Modell `env_station_vault` (`100 × 44 × 24 m`)
  hat bereits die grobe Tonnenform, aber die Stirnwand ist zu flach/dunkel,
  die warmen Sandstein-Eckpylone und der umlaufende Sandstein-Stirnbogen fehlen,
  die Seitenarkade ist rot statt sandfarben-ocker, und der charakteristische
  parallele Rückseiten-Anbau fehlt.

## 2. Ziel

1. **Detailgetreue Überarbeitung von `env_station_vault` (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_station_vault.toml`):**
   - **Proportionen prüfen:** Prüfen, ob `118 × 50 × 25 m` (oder Beibehaltung
     `100 × 44 × 24 m` mit angebautem Seitenflügel) das Planquadrat `B6–D7` auf
     `factory_city` noch präziser füllt; Maße nach realen europäischen
     Bahnhofshallen (z. B. Frankfurt/Leipzig/Dresden-Typ) in `neutral.toml`
     belegen.
   - **Tonnendach:** Sanft gerundeter 12-Segment-Bogen mit echten
     hervorstehenden Stahl-Bogenrippen (`DARK_METAL`), feiner Dach-Fugenoptik,
     erhöhtem Satteldach-Firstoberlicht (verglaste Seitenwände + Zinkdeckel)
     und seitlichen Glas-Streifenbändern.
   - **Monumentale Stirnfassaden (`±Y`):** Warmer Sandstein-Triumphbogen
     (`Stone` Kind 1, `[surface] stone = "sand"`), kräftige Eckpylone mit
     Stufenkronen, feingliedriges halbrundes Sprossenfenster-Bogenfeld
     (Eisen-Rahmen + dunkles Glas) und hohe Durchgangs-/Gleisbögen im Sockel.
   - **Längsfassaden & Rückseiten-Anbau:** Rhythmus aus Sandstein-Pfeilern und
     hohen Bogenfenstern an der Gleisfront (`-X`), dazu der direkt angebundene
     niedrigere Seitenflügel (`+X`) mit Pult-/Satteldach und Backstein-Giebel
     exakt wie in `ref_nw.png`.
   - **Schadensstufen (`Intact`, `Damaged`, `Ruin`):**
     - `Damaged`: Großes zerfetztes Loch im Zink-Tonnendach mit freiliegenden
       dunklen Stahl-Bogenbindern, eingestürztem Oberlicht-Abschnitt und
       beschädigtem Stirnbogen.
     - `Ruin`: Skelett aus erhaltenen Stahl-Bogenbindern über halbhohen
       gezackten Sandstein-Seitenmauern und großen Schuttbergen auf den
       Bahnsteigen.
   - Dreiecksbudget: `≤ 4 500 Tris` (`just validate-env env_station_vault` grün!).

## 3. Prüfen und zeigen

- `just env env_station_vault && just validate-env env_station_vault`
- `just building-preview env_station_vault --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
  (Frontbogen, Seitenarkade, Draufsicht, `Damaged`, `Ruin` neben `ref_nw.png`).
- `just import && just thumbnails --only=env_station_vault && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots station_after` (Nahaufnahme `station`, `compare_oblique.png`).
- `just check`, `just selftest` (Golden Hash nur prüfen/aktualisieren, falls
  Katalogmaße geändert wurden).

## 4. Nicht Teil dieses Prompts

- Rangierbahnhof-Gleise und Güterzüge vor der Halle (Prompt 253).
- Innen-Durchfahrbarkeit für Fahrzeuge (kommt bei Bedarf erst im Spielbarkeits-Schritt).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/260-fabrikstadt-bahnhofshalle.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- `env_station_vault` in `tools/blender/kit/industrial.py` & `assets-src/blueprints/neutral/env_station_vault.toml` komplett überarbeitet (`100 × 44 × 22 m`, 3 212/4 500 Tris, `roof = "slate"`): warm-sandfarbene Sandstein-Triumphbogen-Stirnwände mit gestuften Eckpylonen, radiale Glas-Sprossen-Vorhangfassade über 4 dunklen Gleisportalen, 12-Segment-Zink-Tonnendach mit markanten Quergurten & verglastem First-Oberlichtband, Sandstein-Arkade zur Gleisseite und paralleler niedriger Backstein-Seitenanbau.
- Bahnhofsgelände (`station`, `flat_m = 56 m`) auf `factory_city` sauber nivelliert; visuell gegen `fabrikstadt.webp` geprüft (`build/factory_city/wave4_final/survey_factory_city_station_00.5.png`).
