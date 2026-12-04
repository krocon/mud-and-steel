# Prompt 252 – Fabrikstadt: 3D-Steinkaimauern, Ufertreppen & glatte Kanalränder

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Polygon and
> texture budgets“, „Material slots“), `docs/SOURCES.md`, `docs/MAPS.md` sowie im
> Code:
> `tools/blender/kit/industrial.py`,
> `tools/blender/kit/env.py`,
> `tools/blender/build_env.py`,
> `crates/mapgen/src/gen_sketch/plan.rs` (`river.quay`),
> `crates/mapgen/src/gen_sketch/mod.rs`,
> `godot/scenes/world/map_objects.gd`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` und
> `prompts/156-2d-karte.png` (alle Kanalufer `E1–P9`, Stichkanal `O9–O11`,
> Südkanal `F10–H16`).
> **Hinweis zum Golden Hash:** Ein neues Umwelt-Objekt (`env_quay_wall`) in
> `data/objects.toml` erweitert die gehashten Regeltabellen gewollt – Ursache
> prüfen, unveränderte Gegenprobe auf bestehender Karte bestätigen, Golden Hashes
> in `crates/sim/tests/determinism.rs` und `crates/sim/tests/economy.rs` sauber
> aktualisieren und im Commit nennen.

## 1. Vorlagenanalyse & Ist-Zustand

In `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` werden sämtliche Kanäle und das
Osthafenbecken von **messerscharfen, gemauerten Naturstein- und Betonkaimauern**
eingefasst:
- Helle, abgewetterte **Werkstein-Abdeckplatten** (Kaimauerkrone, ca. `0,8–1,2 m`
  breit, leicht überstehend, warmes Grau-Sandstein `#9c9589`),
- Senkrechte, geschichtete **Quaderstein-Uferwand** (`~2,8–3,5 m` hoch vom
  Kanalgrund bis zur Uferkante), im unteren Meter direkt über der Wasserlinie
  **dunkel feucht und grünlich-braun bemoost**,
- Entlang der Hafenkais (`K6–P7`, `L9–O10`) zusätzlich **eiserne Poller**,
  schwere Holz-Fenderbalken an der Wasserwand, schmale **Anlegetreppen** und
  stumpfe **Kaiecken** (z. B. Landspitze bei `F3`, Hafenbecken-Ecken bei `K6`,
  `N9–O10`).
- *Ist-Zustand:* Durch das 2-m-Höhenraster (`CELL_M = 2.0`) bilden schräge und
  kurvige `quay = true`-Kanäle derzeit sichtbare **2-m-Sägezahn-Treppen** an der
  Uferböschung – besonders auffällig an den Diagonalen des Osthafens und in der
  NW-Schleife (`D4–F5`).

## 2. Ziel

1. **Modulares 3D-Kaimauer-Bauset `env_quay_wall` (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_quay_wall.toml`):**
   - Katalogmaße 1:1 mit Quelle nach `docs/SOURCES.md` (europäische Kanal- und
     Hafenkaimauern um 1900–1940), `category = "env_prop"`, `blocks = "none"`
     (die Kaimauer verdeckt die Wasser-/Land-Stufe, das Wasser dahinter blockiert
     ohnehin; MultiMesh-instanziert in `map_objects.gd`, `range = 0.0`,
     `shadow = true`):
   - **Varianten:**
     - `Intact` (`length_m = 12.0`, `width_m = 2.6`, `height_m = 3.8`,
       `env_embed_m = 3.4` so die Oberkante sauber `~0,35 m` über dem Uferniveau
       abschließt und die Wand `3,4 m` tief bis unter den Kanalgrund reicht –
       kein Schweben bei leichtem Geländerelief!): massive Werksteinwand (`Stone`
       Kind 1 Quader), vorspringende helle Deckplatte, leichter unterer
       Wasserlinien-Versatz (dunkler feuchter Sockel), alle `6 m` ein dunkler
       Gusseisen-Poller (`Metal` Kind 3) auf der Krone.
     - `Short` (`dims_m = [6.0, 2.6, 3.8]`): halb so lang für enge Kanalkurven
       (`D4`, `F5`, `F11–F13`, `O10`).
     - `Pier` (`dims_m = [12.0, 2.6, 3.8]`): Hafen-Variante mit zwei vertikalen
       dunklen Holz-Fenderbalken (`Wood` Kind 1) an der Wasserseite + zwei
       Doppelpollern + Eisenringen (für Osthafen-Nordkai `K6–P7` und Südkai `L9–O10`).
     - `Stairs` (`dims_m = [12.0, 2.6, 3.8]`): Kaimauerstück mit seitlich
       eingeschnittener schmaler Steintreppe hinunter zur Wasserlinie und
       Eisengeländer.
   - Dreiecksbudget: `≤ 450 Tris` pro Variante (`validate-env` grün!).
   - Alle Kaimauer-Varianten erhalten eine leicht konvexe/verzahnte Stirnseite
     oder `0,3 m` Überlappung beim Setzen, damit auch in engen Kanalkurven **keine
     Lücken** zwischen Nachbarsegmenten entstehen.
2. **Automatisches Platzieren entlang aller Kanal- und Hafen-Ufer auf `factory_city` (`build/factory_city/design.py`):**
   - Aus den glatten Catmull-Rom-Mittelachsen + `widths_m` aller drei Kanäle
     (`nw_canal`, `dock_slip`, `sw_canal`) beidseitig die exakten linken und
     rechten Uferkurven berechnen (mit Aussparung exakt an den 8 Brücken-Widerlagern
     und an der Einmündung des Stichkanals `O9–O10`).
   - Entlang jeder Uferkurve `env_quay_wall` (`Intact` auf geraden Strecken,
     `Short` in engen Kurven, `Pier` am Osthafenbecken, vereinzelt `Stairs`)
     nahtlos aneinanderreihen (`tight = true` oder eigener leichter Platzierer,
     sodass der 2-m-Treppeneffekt des Höhenrasters komplett hinter der scharfen
     3D-Kaimauer verschwindet!).
3. **Prüfen der Terrain-Höhe direkt hinter der Kaimauer:**
   - Sicherstellen, dass die Oberkante der `env_quay_wall` bündig (ca. `+0,15 bis
     +0,30 m`) mit den gepflasterten Hafenkais und Uferstraßen abschließt und
     Brückenköpfe sauber an die Kaimauer anschließen.

## 3. Prüfen und zeigen

- `just env env_quay_wall && just validate-env env_quay_wall`
- `just building-preview env_quay_wall --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
- `just import && just thumbnails --only=env_quay_wall && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- Vorher/Nachher-Vergleich über `just factory-city-shots quays_after` – Nahaufnahmen
  von Osthafenbecken (`harbor`), NW-Kurve & Brücken (`bridges`) und Rathaus-Kanal
  (`town_hall`): keine 2-m-Sägezahn-Ufer mehr sichtbar!
- Performance-Check (`factory_city` Draw-Calls & Frame-Zeit durch MultiMesh-Batching).
- `just check`, `just selftest`; Golden Hashes sauber dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Brücken selbst (Prompts 254–256), Hafenkräne (Prompt 264) und Frachter (Prompt 265).
- Zerstörbarkeit einzelner Kaimauersegmente (Kaimauern sind feste Ufereinfassung).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/252-fabrikstadt-kaimauern-und-hafenbecken.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.

## Ergebnis

- **Modulares 3D-Kaimauer-Bauset `env_quay_wall` (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_quay_wall.toml`, `data/catalog/neutral.toml`, `data/objects.toml`, `godot/scenes/world/map_objects.gd`):**
  - Vier Varianten (`Intact` 12 m, `Short` 6 m, `Pier` 12 m mit Holz-Fendern & Doppelpollern, `Stairs` 12 m mit eingelassener Anlegetreppe & Geländer; `412/800 Tris`, `5,6 m` breit, `embed = 4,5 m`), warme Werkstein-Abdeckplatte (`ASHLAR`, passend zu `env_bridge_stone` und Betonkais) auf dunklerer verwitterter Ufermauer mit feuchtem Wasserliniensockel und gusseisernen Pollern (`blocks = "none"`, MultiMesh-instanziert mit `range = 0.0`, `shadow = true`).
  - **Uferkanten-Verankerung (`crates/bridge/src/objects.rs`):** `object_height` verankert `env_quay_wall` an der landseitigen `-X`-Kante statt am niedrigsten Wassereck, sodass die wasserseitige `+X`-Wand sauber `~2 m` über den `3,5 m`-Kanalabsturz übersteht ohne abzusacken (inkl. Unit-Test `quay_wall_anchors_to_inland_bank_edge_not_canal_bed`).
- **Vollständige Ufer-Integration (`build/factory_city/design.py`):**
  - Exakte Iso-Kontur-Projektion (`canal_water_dist` identisch zu Rust `RiverDef::width_at`) entlang beider Ufer aller drei Kanäle (`nw_canal`, `dock_slip`, `sw_canal`) mit automatischem `Short`-Wechsel in engen Kurven und direkt an allen 8 Brückenwiderlagern sowie freier Einmündung am Stichkanal; 2-m-Geländetreppen verschwinden vollständig.
- **Prüfung:** `just validate-env env_quay_wall`, `python3 -I tools/glb_check.py`, `just map-check factory_city`, `just map-reach factory_city`, Vergleichsbilder `build/factory_city/wave1_verified/` (`harbor`, `bridges`, `town_hall`, `compare_oblique.png`), Golden Hashes mit Prompt 253 dokumentiert aktualisiert (`0xe80e_8878_a06c_bd46` / `0x1e71_3ee5_b8e9_5dea`), `just check` und `just selftest` grün.

