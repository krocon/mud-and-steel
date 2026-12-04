# Prompt 264 – Fabrikstadt: Hafen-Portalkräne & schwerer Südkai-Bockkran (`J6–O9`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md`,
> `prompts/155-industriebauten-fabriken-hafen-gueterzuege.md` sowie im Code:
> `tools/blender/kit/industrial.py` (`crane_harbor`),
> `tools/blender/kit/city_landmarks.py` (`_lattice`),
> `assets-src/blueprints/neutral/env_crane_harbor.toml`,
> `godot/assets/shaders/env_lattice.gdshader`,
> `godot/scenes/world/tall_tower.gd`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (alle 9–10 ockergelben/
> rostgelben Hafenkräne entlang des Nordkais `J6–O8`, des Südufers `K8` und
> des Südkais `N9–O9` inkl. dem schweren Kasten-/Bockkran rechts am Südkai-Eck
> `O9`, Nahansichten `ref_ne.png` & `ref_se.png`) und `prompts/156-2d-karte.png`.
> **Wichtig:** Wenn nur `env_crane_harbor` (Geometrie, Farbe, Textur/Gitterwerk,
> `Intact`/`Damaged`/`Ruin`) überarbeitet wird, bleiben Golden Hashes unverändert;
> eine neue Variante `Gantry` (Bockkran) an `env_crane_harbor` ändert
> `data/objects.toml` gewollt (Hash dann sauber prüfen und dokumentieren).

## 1. Vorlagenanalyse & Ist-Zustand

Die **Hafenkräne** im Osthafen (`ref_ne.png`, `ref_se.png`) sind eines der
charakteristischsten Farbmotive von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`:
- **Sattes Ockergelb / Rost-Senfgelb (`#c49438`–`#a67528`)** im harten Kontrast
  zum dunklen Petrol-Blaugrün des Hafenwassers und dem grauen Betonkais!
  *Ist-Zustand:* Der aktuelle Prototyp `env_crane_harbor` nutzt helles
  Creme-Beige (`Plaster` / blasses Gelb) für das Führerhaus und wirkt zu blass,
  zu klein und zu kastenförmig ohne echtes Stahlgitter-Fachwerk und ohne
  Gegengewichts-Kabine.
- **Zwei markante Krantypen in der Vorlage:**
  1. **Halbportal- / Vollportal-Wippdrehkran (`Intact`, 8× am Nord- & Südkai):**
     - Vierbeiniges, breit gespreiztes **Stahlgitter-Portal** auf
       Kranschienen-Fahrwerken (lichte Durchfahrt für Kaigleis/LKW darunter!),
     - Drehkranz mit kastenförmigem, verglastem **Maschinen-/Führerhaus** in
       warmem **Industrie-Ockergelb mit Rostpatina**, rundlichem
       Gegengewichts-Heck und schmalem umlaufendem Laufsteg,
     - Steiler, langer **Gittermast-Wippausleger** (`~24–28 m` Spitzhöhe) aus
       echtem 3D- oder Durchsicht-Fachwerk (`env_lattice.gdshader` / 3D-Streben)
       mit Spitzenrolle, straffem Hubseil und schwerem Kranhaken über dem
       Hafenbecken!
  2. **Schwerer Südkai-Bock-/Hammerkopfkran (`Gantry`, 1× am Südkai-Eck `O9`):**
     - In `ref_se.png` rechts am Kai direkt vor dem Stichkanal steht ein
       massiver, wuchtiger **Stahl-Bockkran / Verladebrücke** mit kastenförmigem
       oberem Fachwerk-Gerüst, Laufkatze und breitem Vierbein-Portal in
       rostigem Ockerbraun!

## 2. Ziel

1. **`env_crane_harbor` komplett auf Vorlagen-Niveau überarbeiten (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_crane_harbor.toml`):**
   - **Farbe & Material:** Echtes warmes **Industrie-Ockergelb / Senf-Ocker**
     (z. B. `[surface] plaster = "yellow"` / `ochre` oder warmes `Metal` `RUST` +
     `OCHRE_PL` auf der Kabine) kombiniert mit dunklem ölverschmiertem Stahl
     (`DARK_METAL`) an Fahrwerken, Seilrollen und Seilen!
   - **Portal-Wippkran (`Intact`):**
     - Breit gespreiztes 4-Bein-Portal mit genieteten Diagonalstreben und
       Radkästen (`Shape::Feet` in `objects.toml` bleibt durchfahrbar!),
     - Drehkranz-Plattform mit Geländer, verglastem Führerhaus (vorne große
       Kanzel-Fenster), Heck-Gegengewicht und oberem A-Bock,
     - Filigraner langer **Gitter-Wippausleger** (dreieckiger oder
       viereckiger Fachwerk-Ausleger mit gekreuzten Streben, Umlenkrolle,
       Abspannseilen zum A-Bock und herabhängendem Seil + Hakenblock).
   - **Schwerer Bockkran (`Gantry`):**
     - Optionale Variante für `O9`: schweres Portal-Fachwerk mit oberem
       Kasten-Ausleger und Laufkatze exakt wie rechts in `ref_se.png`.
   - **Schadensstufen (`Damaged`, `Ruin`):**
     - `Damaged`: Verbogener, leicht abgeknickter Ausleger, eingedrücktes
       Führerhaus, gerissene Seile.
     - `Ruin`: Zur Seite gekippter / zusammengebrochener ockergelber Gittermast
       auf verbeulten Portalfüßen (kompatibel mit der Fallregel in `tall_tower.gd`,
       falls angebunden).
   - Dreiecksbudget: `≤ 2 500 Tris` je Variante (`just validate-env env_crane_harbor` grün!).
2. **Einbindung auf `factory_city` (`build/factory_city/design.py`):**
   - Alle 9–10 Kranpositionen (`J6`, `K7`, `L7`, `M8`, `N8`, `O8`, `K8`, `N9`,
     `O9` als `Gantry`) mit leicht variierten Ausleger-Drehwinkeln (`±15°`) zum
     Frachter und den Kai-Lagerhallen ausrichten, sodass der Hafen lebendig wirkt!

## 3. Prüfen und zeigen

- `just env env_crane_harbor && just validate-env env_crane_harbor`
- `just building-preview env_crane_harbor --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
  (Seitenansicht, Schrägansicht, `Gantry`, `Damaged`, `Ruin` neben `ref_ne.png`
  und `ref_se.png`).
- `just import && just thumbnails --only=env_crane_harbor && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots cranes_after` (`harbor`, `compare_oblique.png`).
- `just check`, `just selftest` (Golden Hashes prüfen/aktualisieren, falls
  `Gantry`-Variante in `objects.toml` ergänzt wurde).

## 4. Nicht Teil dieses Prompts

- Animiertes Schwenken der Kräne.
- Kaimauern (Prompt 252) und Frachter (Prompt 265).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/264-fabrikstadt-hafenkraene.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- `env_crane_harbor` in `tools/blender/kit/industrial.py` & `assets-src/blueprints/neutral/env_crane_harbor.toml` (`plaster = "yellow"`, 510/2 600 Tris) komplett überarbeitet: sattes Industrie-Ockergelb, breit gespreiztes 4-Bein-Stahlgitterportal mit Radkästen, Drehkranz mit Geländer, verglaste Kanzel, Heck-Gegengewicht, A-Bock, langer ockergelber Gitter-Wippausleger mit Seilen & Kranhaken.
- Neue Variante `Gantry` (`22 × 16 × 22 m`, schwerer Kasten-Bockkran mit Laufkatze) in Blueprint & `data/objects.toml` ergänzt. Alle 8 Portalkräne (`J6–O8`, `K8`, `N9`) mit belebt variierten Drehwinkeln sowie der schwere Südkai-Bockkran (`O9`) trocken auf den Betonkais von `factory_city` platziert (`build/factory_city/wave4_final/survey_factory_city_harbor_00.5.png`).
