# Prompt 266 – Fabrikstadt: Betonsilo-Batterie & genietete Großtanklager (`N12–O13`, `A10–B11`, `N1–N2`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md`,
> `prompts/155-industriebauten-fabriken-hafen-gueterzuege.md` sowie im Code:
> `tools/blender/kit/industrial.py` (`silo`, `tank_storage`),
> `assets-src/blueprints/neutral/env_silo.toml`,
> `assets-src/blueprints/neutral/env_tank_storage.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `data/fire.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (die markante zweistufige
> Betonsilo-Batterie im Südosten `N12–O13` in `ref_se.png`, das West-Tanklager
> `A10–B11` in `ref_sw.png` und das Nordost-Tanklager `N1–N2` in `ref_ne.png`)
> und `prompts/156-2d-karte.png`.
> **Wichtig:** Bei Beibehaltung der Katalogmaße und Varianten von `env_silo`
> und `env_tank_storage` (oder einer rein optischen Überarbeitung) bleiben
> `crates/sim` und die Golden Hashes **unverändert**! (Neue Größen-Varianten
> `Large`/`Small` an `env_tank_storage` würden `data/objects.toml` gewollt
> erweitern – dann Golden Hash sauber aktualisieren.)

## 1. Vorlagenanalyse & Ist-Zustand

Die **Silos** und **Großtanks** setzen in `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
helle, runde industrielle Gegenakzente zu den eckigen roten Backsteinblöcken:

1. **Südost-Betonsilo-Batterie (`env_silo`, `N12–O13`, `ref_se.png`):**
   - Dicht gepackte Gruppe hoher, schlanker **grau-beiger Stahlbeton-Zylinder**
     (verwitterter Beton `#989388`–`#7a766d` mit vertikalen Schalungsstreifen
     und dunkler Regen-Patina unter der Krone!) in **zwei gestaffelten Höhen**:
     - Vorne/links 6–7 mittelhohe Silos (`~18–21 m` hoch) mit flachen
       Betondeckeln, runden Einfüllluken und Laufstegen,
     - Hinten/rechts 3–4 deutlich höhere Hauptsilos (`~28–32 m` hoch), gekrönt
       von einem **offenen dunklen Stahlfachwerk-Fördergerüst / Aufzugsturm**
       und schrägen **Rohr-/Becherwerk-Verbindungsbrücken** hinunter zu den
       vorderen Silos!
   - *Ist-Zustand:* Das aktuelle `env_silo` hat sechs gleich hohe, glatte weiße
     Zylinder mit einem simplen grauen Kasten-Kopfhaus – ihm fehlen die
     dramatische Höhenstaffelung, das dunkle offene Stahl-Fördergerüst oben
     und die verwitterte graue Beton-Patina.
2. **Genietete Stahl-Großtanklager (`env_tank_storage`, `A10–B11` & `N1–N2`, `ref_sw.png` & `ref_ne.png`):**
   - Cluster aus **3 bis 4 zylindrischen Stahltanks in unterschiedlichen
     Durchmessern und Höhen** (z. B. ein großer Haupttank `~18 m` Ø × `15 m`
     hoch neben 2–3 mittelgroßen/kleinen Tanks `~11–14 m` Ø × `9–12 m` hoch!):
   - **Helles, leicht verwittertes silbergrau-beiges Stahlblech** (`#a8a59e`–`#8a8780`)
     mit horizontalen **Niet-/Blechring-Säumen**, schwach konischem
     **Kegeldach mit radialen Dachrippen**, Dachgeländer, zentralem
     Entlüftungsdom, **außenliegender dunkler Stahl-Wendeltreppe / Steigleiter**,
     Rohrleitungen zwischen den Tanks und niedrigem gemauertem/erdigem
     **Auffangwall (Bund)**!
   - *Ist-Zustand:* `env_tank_storage` ist derzeit nur ein einzelner gleichgroßer
     glatter Zylinder ohne Kegeldach-Rippen, ohne Außentreppe/Rohrleitungen und
     ohne Größenmischung innerhalb der Tankgruppen (`A10–B11`, `N1–N2`).

## 2. Ziel

1. **`env_silo` überarbeiten (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_silo.toml`):**
   - Zweistufige Silo-Batterie: 4 niedrigere vordere Beton-Zylinder + 2–3
     höhere hintere Zylinder (`Stone` Kind 2 `CONCRETE` mit abgesetzter
     verwitterter Krone und Betonringen), gekrönt von einem markanten
     **dunklen Stahlfachwerk-Förderaufbau (`DARK_METAL`)** samt verbindenden
     **Förderrohren / Laufstegen mit Geländer** zu den niedrigeren Silos und
     seitlicher Steigleiter.
   - `Intact`, `Damaged` (ein Zylinder oben aufgesprengt, schiefes Stahlgerüst,
     Betonschutt), `Ruin` (halbe zerbrochene Beton-Halbschalen mit
     Bewehrungs-Stahlschrott und grauem Schuttberg). Budget `≤ 3 000 Tris`.
2. **`env_tank_storage` überarbeiten (optional mit Variante `Small` / `Tall` für gemischte Tankfarmen):**
   - Detailreicher Stahltank: genietete Blech-Ringbänder (`GALV` / `STEEL` +
     subtile `RUST`-Akzente), flaches Kegeldach mit 8 radialen Rippen,
     Entlüftungshaube, umlaufender Dach-Handlauf, außen hochführende
     **Stahl-Treppenrampe / Leiter**, Boden-Rohrflansche und niedriger
     Beton-/Erd-Auffangring.
   - Optionale Größen-Variante `Small` (`dims_m = [12.0, 12.0, 10.5]`) und
     `Tall` (`dims_m = [18.0, 18.0, 16.5]`), sodass die 4 Tanks im Westen
     (`A10–B11`) und die 3–4 Tanks im Nordosten (`N1–N2`) exakt die
     gestaffelten Größen der Vorlage abbilden!
   - `Damaged` (verbeulter, rußgeschwärzter Tank mit eingedrücktem Dach) &
     `Ruin` (aufgerissener, verkohlter Stahlmantel-Rest im Auffangwall –
     Explosionsregel in `fire.toml`/`destruction.toml` bleibt erhalten!).
   - Budget `≤ 1 800 Tris` je Variante.
3. **Einsatz auf `factory_city` (`build/factory_city/design.py`):**
   - `N12–O13` Silo-Batterie (2–3 nahtlos gruppierte `env_silo`) und beide
     Tankfarmen (`A10–B11`, `N1–N2`) mit gestaffelten Tankgrößen exakt nach
     `prompts/156-2d-karte.png` und `fabrikstadt.webp` anordnen.

## 3. Prüfen und zeigen

- `just env env_silo env_tank_storage && just validate-env env_silo env_tank_storage`
- `just building-preview env_silo --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
- `just building-preview env_tank_storage --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
- `just import && just thumbnails --only=env_silo,env_tank_storage && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots silos_tanks_after` (`south`, `station`, `works`, `compare_oblique.png`).
- `just check`, `just selftest` (Golden Hashes prüfen/aktualisieren, falls neue
  Varianten in `objects.toml` hinzukamen).

## 4. Nicht Teil dieses Prompts

- Explosions-Kettenreaktions-Regeln (bereits in `fire.toml` vorhanden).
- Fabrikhallen & Fördertürme (Prompts 258–259).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/266-fabrikstadt-silos-und-tanklager.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- `env_silo` in `tools/blender/kit/industrial.py` & `env_silo.toml` (1 304/3 000 Tris) auf zweistufige Betonsilo-Batterie umgestellt: 4 niedrigere vordere Beton-Zylinder mit Einfüllluken & Laufsteg + 3 höhere hintere Hauptsilos, gekrönt von dunklem Stahlfachwerk-Fördergerüst (`DARK_METAL` + `_lattice`), schrägen Förderrohren & Steigleiter.
- `env_tank_storage` (1 132/1 800 Tris) um genietete Blech-Ringbänder, Kegeldach mit 8 radialen Rippen, Entlüftungshaube, Dachgeländer, umlaufende Außentreppe & Rohrflansch sowie die neuen Größenvarianten `Small` (`12 × 12 × 10,5 m`) und `Tall` (`18 × 18 × 16,5 m`) in Blueprint & `data/objects.toml` erweitert.
- Beide Tankfarmen (`A10–B11`, `N1–N2`) gestaffelt mit `Tall`/`Intact`/`Small` und die SE-Silobatterie (`N12–O13`) auf `factory_city` platziert (`build/factory_city/wave4_final/compare_oblique.png`).
