# Prompt 262 – Fabrikstadt: Zentrales Rathaus mit Uhrturm (`G7–H8`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md` sowie im Code:
> `tools/blender/kit/industrial.py` (`city_hall_tower`),
> `tools/blender/kit/city_landmarks.py` (`clock_tower`, `council_hall`),
> `assets-src/blueprints/neutral/env_city_hall_tower.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (das zentrale Rathaus mit
> hellem Uhrturm und dunklem Spitzhelm direkt am mittleren Stern-Platz,
> Planquadrate `G7–H8`, Nahansichten `ref_nw.png` & `ref_ne.png`) und
> `prompts/156-2d-karte.png`.
> **Wichtig:** Bei Beibehaltung der Außenmaße (`44 × 18 × 32 m` oder passender
> Korrektur ohne neue IDs) bleiben `crates/sim` und die Golden Hashes
> **unverändert**!

## 1. Vorlagenanalyse & Ist-Zustand

In der Kartenmitte von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` bildet das
**Rathaus mit Uhrturm (`G7–H8`)** den klaren architektonischen Ankerpunkt über
dem Rathausplatz (Stern #2):
- **Zweigeschossiger repräsentativer Backstein- und Sandstein-Baukörper:**
  - Symmetrische, langgestreckte Fassade (`~48–52 m` lang) mit **leicht
    vorspringenden Eckpavillons** links und rechts und warmem **Sandstein-
    Erdgeschoss mit Rundbogen-Arkaden** (3–4 Bögen je Flügel),
  - Obergeschoss in warmem **rötlich-braunem Backstein** mit hellen
    **Sandstein-Eckquadern, Gesimsen, Fensterrahmungen und Dreiecksgiebeln**,
  - Steiles, dunkles **blaugraues Schiefer-Walmdach** (`#454c54`) mit kleinen
    Dachgauben, Firstkamm und Schornsteinen,
- **Schlanker, heller Sandstein-Uhrturm in der Mitte (`~32–36 m` hoch):**
  - Kräftiger quadratischer Turmschaft in **warmem cremefarbenem/ockerhellem
    Werkstein** (`Stone` Kind 1 `sand`/`pale`, **nicht** kalkweiß!) mit
    Ecklisenen und umlaufenden Gesimsbändern,
  - Alle vier Seiten tragen ein sauber eingefasstes **rundes Turmuhr-Zifferblatt**
    mit dunklen Zeigern und erhabenem Steinrahmen,
  - Darüber ein leicht eingezogenes **Glockengeschoss** mit paarigen
    Rundbogen-Schallluken,
  - Gekrönt von einem markanten **steilen, dunklen Schiefer-Spitzhelm /
    Pyramidenhelm** mit kleiner Eck-Uhrgaube, Laterne und vergoldeter/dunkler
    Turmspitze!
- *Ist-Zustand:* Das aktuelle Modell `env_city_hall_tower` wirkt zu kastenförmig
  mit zu niedrigem, grellweißem Turmklotz und schlichter grauer Dachbox ohne
  Arkaden, Eckpavillons, Sandstein-Gliederung, Gauben und eleganten Schiefer-
  Spitzhelm.

## 2. Ziel

1. **Detailgetreue Überarbeitung von `env_city_hall_tower` (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_city_hall_tower.toml`):**
   - **Gesamtbaukörper:** Zweigeschossiger Hauptbau mit vortretenden
     Eckrisaliten/Pavillons, rundbogigem Sandstein-Arkadengang im Erdgeschoss
     (platzseitig), warmem Backstein-Obergeschoss mit hellen Sandstein-
     Fensterstürzen/Eckquadern und steilem Schiefer-Walmdach (`[surface]
     brick = "red", stone = "sand", roof = "slate"`) samt kleinen Dachgauben.
   - **Zentraler Uhrturm:** Eleganter, schlanker Sandstein-Turm (warmes
     Ocker-Creme statt Kalkweiß!), umlaufende Gesimsbänder, vier detaillierte
     Uhr-Zifferblätter mit Zeigern (`_dial`), oberes Glockengeschoss mit
     Schallluken und steiler blaugrauer Schiefer-Pyramidenhelm mit
     Turmkugel/Spitze.
   - **Schadensstufen (`Intact`, `Damaged`, `Ruin`):**
     - `Damaged`: Teile des Flügeldachs aufgerissen, Turmhelm schief
       aufgebrochen, rußgeschwärzte Fensterhöhlen, Ziegelschutt vor den
       Arkaden.
     - `Ruin`: Abgebrochener Uhrturm-Stumpf (~`14 m`) über gezackter
       Fassaden- und Arkadenruine mit üppigem hellem Sandstein-/Backsteinschutt.
   - Dreiecksbudget: `≤ 3 500 Tris` (`just validate-env env_city_hall_tower` grün!).
2. **Einbindung auf `factory_city`:**
   - Ausrichtung am Rathausplatz (`G7–H8`, `heading_deg = 142`) prüfen, sodass
     die Arkadenfront und die Haupt-Turmuhr sauber zum Stern-Platz (`H8`) und
     zur Kamera (Süden/Südosten) blicken.

## 3. Prüfen und zeigen

- `just env env_city_hall_tower && just validate-env env_city_hall_tower`
- `just building-preview env_city_hall_tower --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
  (Platzfront, Uhrturm-Nahansicht, Rückseite, `Damaged`, `Ruin` neben `ref_nw.png`).
- `just import && just thumbnails --only=env_city_hall_tower && just units-web-sync`
- `just factory-city-shots town_hall_after` (`town_hall`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes unverändert.

## 4. Nicht Teil dieses Prompts

- Umliegende Ruinenblöcke am Rathausplatz (Prompt 267) und Platz-Requisiten
  (Prompt 268).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/262-fabrikstadt-rathaus-uhrturm.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- `env_city_hall_tower` in `tools/blender/kit/industrial.py` & `assets-src/blueprints/neutral/env_city_hall_tower.toml` (`stone = "sand", brick = "red", roof = "slate"`, 1 066/3 500 Tris) überarbeitet: symmetrische vorspringende Eckrisalite mit Sandstein-Quaderung, bodentiefer Sandstein-Arkaden-Sockel zum Rathausplatz, rotes Backstein-Obergeschoss, steiles dunkles Schiefer-Walmdach mit Dachgauben & Firstgitter sowie schlanker warm-sandfarbener Uhrturm mit 4 gerahmten Zifferblättern, Glockengeschoss und steilem Schiefer-Spitzhelm.
- Visuell auf `factory_city` geprüft (`build/factory_city/wave4_final/survey_factory_city_town_hall_00.5.png`).
