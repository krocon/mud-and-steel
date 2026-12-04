# Prompt 254 – Fabrikstadt: Stahlbogen-Fachwerkbrücken (Nordwest- & Südwest-Kanal)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Material slots“,
> „Polygon and texture budgets“), `docs/SOURCES.md`, `docs/MAPS.md` („Bridges“),
> `prompts/done/014-wasser-fluesse-bruecken.md`,
> `prompts/done/115-lange-bruecken.md` sowie im Code:
> `tools/blender/kit/parts_neutral.py` (Stahlbogenbrücke),
> `assets-src/blueprints/neutral/env_bridge_steel_arch.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `crates/mapgen/src/gen_sketch/plan.rs` (`steel_arch`, `Arch60`),
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (die zwei markanten dunklen
> parabolischen Stahlbogen-Fachwerkbrücken über den Nordwest-Kanal in `E4–F4`
> und über den Süd-Kanal in `E10–G10`) sowie `prompts/156-2d-karte.png`.
> **Wichtig:** Wenn nur die bestehende Variante `Arch60` / `Arch60Down` von
> `env_bridge_steel_arch` geometrisch und optisch verfeinert wird (bei exakt
> gleichen Maßen `60 × 12 m` und gleicher `deck_height_m`), bleiben
> `crates/sim` und die Golden Hashes **unverändert**!

## 1. Vorlagenanalyse & Ist-Zustand

In `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` sind die beiden Stahlbogen-
Fachwerkbrücken (`E4–F4` und `E10–G10`) ikonische Blickfänge im Mittel- und
Nordwestteil der Stadt:
- **Dunkles, verwittertes Schmiede-/Stahlfachwerk** (tiefes Anthrazit-Rostbraun
  `#322d2a`–`#4a413a`, deutlich dunkler und kontrastreicher als hellgrauer
  Stahl!):
  - Zwei hoch aufragende **parabolische Doppel-Bogengurte** (Ober- und
    Untergurt mit feiner diagonaler Fachwerk-Ausfachung dazwischen),
  - **Obere Querverstrebungen & X-Windverbände** zwischen beiden Bögen über der
    Fahrbahn (mit ausreichend Durchfahrtshöhe `≥ 5,2 m` für LKW und Panzer),
  - **Vertikale Hängestangen / Stützen** vom Bogen hinunter zum genieteten
    Fahrbahnträger mit unterem Fachwerk-Längsträger,
  - **Gemauerte Naturstein-Widerlagerköpfe** (warmer graubrauner Quaderstein)
    direkt in die Kaimauern beider Kanalufer eingebettet,
  - **Verwitterte graue Kopfsteinpflaster-Fahrbahn** (`10–12 m` Gesamtbreite)
    mit schmalen erhöhten Gehwegen und dunklen eisernen Geländern beidseits.
- *Ist-Zustand:* `env_bridge_steel_arch` (`Arch60` / `Arch60Down`) wirkt aktuell
  noch zu schlicht und zu hellgrau – eher wie ein glatter grauer Beton-/Rohrbogen
  ohne feines Doppelgurt-Fachwerk, ohne sichtbare Naturstein-Widerlagerköpfe
  und ohne den tiefdunklen verwitterten Eisencharakter der Vorlage.

## 2. Ziel

1. **Geometrie- & Material-Überarbeitung von `Arch60` & `Arch60Down` an `env_bridge_steel_arch` (`tools/blender/kit/parts_neutral.py` / `industrial.py`):**
   - Exakte Maße beibehalten (`60,0 m` Länge, `12,0 m` Breite, `deck_height_m`
     unverändert, damit Weggitter & alle diagonalen Querungen auf `factory_city`
     sofort ohne Regeländerung funktionieren!).
   - **Doppelgurt-Parabolbogen-Fachwerk:** Ober- und Untergurt (je 10–12
     Bogensegmente) verbunden durch echte diagonale Fachwerkstreben (`Metal`
     Kind 3 `DARK_METAL` + gezielte Rost-Akzente `Metal` Kind 1 `RUST`), plus
     vertikale Hänger und unterer Fahrbahn-Längsträger.
   - **Obere Portal- und Windverbände:** 5–7 überkopfliegende Querträger mit
     gekreuzten Diagonal-Windverbänden (`z ≥ deck_height_m + 5,5 m`).
   - **Naturstein-Widerlagerköpfe (`Stone` Kind 1 `ASHLAR`):** massive gemauerte
     Brückenköpfe mit abgeschrägten Flügelmauern an beiden Enden, die tief bis
     unter die Wasserlinie (`z = 0`) reichen und bündig an die Kaimauern
     anschließen.
   - **Fahrbahn & Gehwege:** Gepflasterte/graue Fahrbahn (`Stone` Kind 2),
     leicht erhöhte Seiten-Gehwege mit Bordstein und filigranem dunklem
     Eisengeländer.
   - **Zerstörte Variante `Arch60Down`:** In der Mitte durchgebrochener und in
     den Kanal abgesackter Fachwerkbogen mit geknickten Trägern, schräger
     gebrochener Fahrbahnplatte und stehengebliebenen Steinwiderlagern an beiden
     Ufern.
   - Dreiecksbudget einhalten (`docs/ASSETS.md`, `just validate-env env_bridge_steel_arch`
     grün!).
2. **Einbindung auf `factory_city`:**
   - Prüfung beider Standorte (`E4–F4`, `heading_deg = 76` und `E10–G10`,
     `heading_deg = 77`): bündiger Anschluss der Straßenfahrbahn und der
     Kaimauern ohne Spalten oder schwebende Widerlager.

## 3. Prüfen und zeigen

- `just env env_bridge_steel_arch && just validate-env env_bridge_steel_arch`
- `just building-preview env_bridge_steel_arch --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
  (Ansichten von `Arch60` und `Arch60Down` neben dem Ausschnitt der Vorlage).
- `just import && just thumbnails --only=env_bridge_steel_arch && just units-web-sync`
- `just factory-city-shots steel_bridges_after` (Nahaufnahme `bridges` +
  `compare_oblique.png`).
- Bestehende Karten mit `Arch244`/`Arch120` bleiben optisch und geometrisch
  intakt.
- `just map-check factory_city`, `just check`, `just selftest`; Golden Hashes
  unverändert.

## 4. Nicht Teil dieses Prompts

- Steinbogenbrücken (Prompt 255) und Hafen-/Stichkanalbrücken (Prompt 256).
- Änderungen an Spreng- oder Reparaturregeln der Brücken in `crates/sim`.

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/254-fabrikstadt-stahlbogen-fachwerkbruecken.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- `tools/blender/kit/buildings.py` (`bridge_steel_arch`, `L <= 70 m`-Zweig für `Arch60`/`Arch60Down`): dunkles schmiedeeisernes Doppelgurt-Parabel-Fachwerk (`DARK_METAL`) mit Warren-Diagonalen, Querverbänden über der Fahrbahn, Werkstein-Widerlagern und sauber in die Kanalbreite eingepasster Einsturzvariante `Arch60Down` (`Arch244`/`Arch120` unverändert).
- Auf `factory_city` (`build/factory_city/design.py`) exakt an den beiden Stahlbogen-Übergängen (`E4–F4` und `E10–G10`) im Straßenwinkel gesetzt; `just validate-env`, `glb_check`, `just map-check factory_city`, `just check` und `just selftest` grün. Vergleichsrenders in `build/factory_city/wave4_final/`.
