# Prompt 263 – Fabrikstadt: Hafen-Lagerhallen & Bahn-Güterschuppen (`K6–N10`, `B12–E13`, `H1`, `O4`, `K15–N16`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md` sowie im Code:
> `tools/blender/kit/alpine.py` (`engine_shed`),
> `tools/blender/kit/buildings.py` (`warehouse`),
> `tools/blender/kit/blocks.py` (`warehouse_quay`),
> `tools/blender/kit/industrial.py`,
> `assets-src/blueprints/neutral/env_warehouse.toml`,
> `assets-src/blueprints/neutral/env_warehouse_quay.toml`,
> `assets-src/blueprints/neutral/env_engine_shed.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (Nordkai-Lagerhallen `K6–M7`,
> Südkai-Lagerhallen `L9–N10`, Bahn-Güterschuppen `B12–C12` & `D13–E13`,
> Nordhalle `H1`, Lokdepot-Schuppen `O4` & `M6`, Süd-Werkshallen `K15–N16`) und
> `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Neue Katalog-IDs (`env_harbor_shed`,
> `env_freight_shed`) erweitern `data/objects.toml` / `data/destruction.toml`
> gewollt (Hashes prüfen, Gegenprobe bestätigen, sauber dokumentiert aktualisieren).

## 1. Vorlagenanalyse & Ist-Zustand

Entlang der Hafenkais und Bahnkorridore von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
stehen zwei unverwechselbare, flache bis mittelhohe **Industrie-Lagerhallen-Typen**,
die sich klar von den hohen 5-geschossigen Backstein-Speichern (`env_warehouse_quay`)
und den Lokschuppen (`env_engine_shed`) unterscheiden:

1. **Hafen-Kailagerhalle (`env_harbor_shed`, `K6–M7`, `L9–N10`):**
   - Breite, eingeschossig-hohe **Stahl- und Blech-/Sandstein-Hafenhalle**
     (`~46 × 22 × 11,5 m`, plus kompakte Variante `~30 × 18 × 10,5 m`):
   - **Helles, verwittertes blaugraues Wellblech-/Zink-Satteldach**
     (`#7a8389`–`#959da0`) mit deutlich sichtbaren Dachrippen, Rostfahnen und
     flachen **Oberlicht-Fensterbändern** auf beiden Dachflächen!
   - **Sandstein- oder ockergraue verputzte bzw. gemauerte Längswände**
     (`#8d8373`–`#6f6b64`) mit 3–4 breiten **Schiebetoren** unter einem
     durchlaufenden **Stahl-Ladevordach**, kleiner Beton-Laderampe und einem
     niedrigeren seitlichen **Büro-/Schuppen-Anbau** (wie am Südkai `M10` in
     `ref_se.png` deutlich zu sehen!).
2. **Bahn-Güterschuppen & Werksschuppen (`env_freight_shed`, `B12–E13`, `H1`, `O4`, `M6`, `K15–N16`):**
   - Langgestreckter **rotbrauner Backstein-Güterschuppen** (`~44 × 18 × 11,0 m`)
     mit **verwittertem anthrazitgrauem Schiefer-/Zinkdach** (`#5a5855`),
     markanten Dachlüftern / Schornsteinen, großen **Segmentbogen-Werkstatttoren**
     an der Giebelseite (für Einfahrt oder Verladung), langen **hölzernen
     Laderampen** entlang der Gleisseite und schmalen Sprossenfenstern zwischen
     Backstein-Wandpfeilern (perfekt sichtbar in `ref_sw.png` links über dem
     grünen Lager `B12–E13` und in `ref_se.png` unten `K15–N16`!).
- *Ist-Zustand:* Derzeit dienen bestehende `env_engine_shed`, `env_warehouse` und
  `env_warehouse_quay` als Platzhalter; ihnen fehlen das helle blaugraue
  Hafen-Wellblechdach, der Südkai-Anbau, die Laderampen und die charakteristische
  Farbharmonie der Vorlage.

## 2. Ziel

1. **Neues Hafen-Kailagerhaus `env_harbor_shed` (`46,0 × 22,0 × 11,5 m`):**
   - Varianten: `Intact` (lange Hafenhalle mit blaugrauem Zink-/Wellblech-
     Satteldach, Dachrippen, Oberlichtern, Schiebetoren, Ladevordach und
     flachem Seiten-Anbau), `Compact` (`dims_m = [30.0, 18.0, 10.5]` ohne Anbau
     für `M7`/`L9`), `Damaged` (aufgerissenes Blechdach, ausgehängtes Tor,
     Brandspuren), `Ruin` (verbogenes Stahldachgerippe über halben Wänden und
     Kisten-/Steintrümmern). Budget `≤ 2 600 Tris`.
2. **Neuer Bahn-Güterschuppen `env_freight_shed` (`44,0 × 18,0 × 11,0 m`):**
   - Varianten: `Intact` (dunkelroter Backsteinbau mit Lisenen, großen
     Giebeltoren, Laderampe, Vordach und grauem Satteldach mit Dachlüftern),
     `Damaged`, `Ruin`. Budget `≤ 2 600 Tris`.
3. **Einsatz auf `factory_city` (`build/factory_city/design.py`):**
   - Nordkai (`K6–M7`) & Südkai (`L9–N10`) mit `env_harbor_shed` (`Intact` /
     `Compact`) bestücken; alle Bahn-Güterschuppen (`B12–C12`, `D13–E13`, `H1`,
     `O4`, `M6`, `K15–N16`) auf `env_freight_shed` umstellen.

## 3. Prüfen und zeigen

- `just env env_harbor_shed env_freight_shed && just validate-env env_harbor_shed env_freight_shed`
- `just building-preview` für beide Modelle neben `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`.
- `just import && just thumbnails --only=env_harbor_shed,env_freight_shed && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots sheds_after` (`harbor`, `station`, `south`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes sauber dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Hafenkräne (Prompt 264), Küstenfrachter (Prompt 265), Nord-/Südwerk-
  Hauptfabriken (Prompts 258–259).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/263-fabrikstadt-hafen-lagerhallen-und-gueterschuppen.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Zwei neue Lagerhallen-Typen in `tools/blender/kit/industrial.py`, Blueprints & Katalog/Regeldateien (`data/catalog/neutral.toml`, `data/objects.toml`, `data/destruction.toml`, `data/fire.toml`, `data/vision.toml`, `godot/scenes/world/map_objects.gd`):
  - `env_harbor_shed` (`46 × 22 × 11,5 m`, 648/3 000 Tris, `Intact` mit flachem Seiten-Anbau, `Compact` `30 × 18 × 10,5 m`, `Damaged`, `Ruin`): blaugraues Wellblech-Satteldach (`GALV`) mit Stehrippen & langen Oberlicht-Fensterbändern, Sandstein-/Putz-Wände, Schiebetore & Ladevordach;
  - `env_freight_shed` (`44 × 18 × 11,0 m`, 520/3 000 Tris, `Intact`/`Damaged`/`Ruin`): langer dunkelroter Backstein-Bahn-Güterschuppen mit Lisenen, Giebeltoren, hölzerner Laderampe, überstehendem Schiefer-Vordach, Dachlüftern & Ziegelschlot.
- Alle Nord-/Südkai-Hallen (`K6–M7`, `L9–N10`) und Bahn-Güterschuppen (`H1`, `O4`, `M6`, `B12–E13`, `K15–N16`) auf `factory_city` umgestellt (`build/factory_city/wave4_final/survey_factory_city_harbor_00.5.png`).
