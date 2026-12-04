# Prompt 261 – Fabrikstadt: Ringlokschuppen mit Drehscheibe (Ostbahnhof `M4–P5`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md`, `docs/SOURCES.md` sowie im Code:
> `tools/blender/kit/industrial.py` (`roundhouse`),
> `assets-src/blueprints/neutral/env_roundhouse.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (ikonischer halbkreisförmiger
> Ringlokschuppen mit Drehscheibe am rechten Bildrand, Planquadrate `M4–P5`,
> Nahansicht `ref_ne.png`) und `prompts/156-2d-karte.png`.
> **Wichtig:** Bei gleichen Außenmaßen (`96 × 60 m`) bleiben `crates/sim` und
> die Golden Hashes **unverändert**! (Falls der Durchmesser leicht vergrößert
> wird, Katalog + Hash sauber prüfen.)

## 1. Vorlagenanalyse & Ist-Zustand

Der **Ringlokschuppen (`M4–P5`)** ist das unverwechselbare Wahrzeichen der
Ostseite von `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`:
- **Weiter, offener ~190°-Ringbogen aus ~13–14 Lokständen:**
  - Warmes, verwittertes **grau-braunes Rippen-/Blechdach** (`#7a746c`–`#635e57`)
    mit stark ausgeprägten **radialen Dachrippen / Ständerfugen** zwischen allen
    13 Ständen (auf `ref_ne.png` wie ein geöffneter Fächer perfekt ablesbar!),
  - **Durchlaufendes gestuftes Oberlichtband / Lichthaube** entlang der
    Bogenmitte + schlanke runde **Rauchabzug-Schlote** über jedem Lokstand,
  - **Warme rotbraune Backstein-Außenwand** entlang des äußeren Halbkreises mit
    hohen sprossengegliederten Industriefenstern je Stand und kräftigen
    Backstein-Stirngiebeln an beiden Enden des Bogens,
  - **Innere Torfront zur Drehscheibe:** 13 tiefe, dunkle **Lokschuppen-Tore**
    zwischen gemauerten Pfeilern, teilweise mit angelehnten hölzernen Torflügeln,
- **Versenkte gemauerte Drehscheibengrube & Strahlengleise:**
  - Kreisförmige **gemauerte Gruben-Einfassung** (heller Werksteinring mit
    dunklem Grubeninneren und kreisförmiger Laufschiene),
  - Detailreiche **Stahlfachwerk-Drehbrücke** mit kleinem verglastem
    **Drehscheiben-Bedienhäuschen** an einem Ende und sichtbaren Gleisschienen
    auf der Brücke,
  - **13 radiale Zufahrtsgleise** (Holzschwellen + glänzende Stahlschienen) von
    der Grube direkt in jeden einzelnen Lokstand!
- *Ist-Zustand:* Das aktuelle Modell `env_roundhouse` hat nur 10 schlichte Stände
  mit klotzigen weißen Oberlicht-Kästen, einer flachen rosa-grauen Bodenplatte
  ohne erkennbare radiale Schienen-Schwellen und einer sehr einfachen Drehbrücke
  ohne Bedienhäuschen und ohne markante radiale Dachrippen.

## 2. Ziel

1. **Architektonische Verfeinerung von `env_roundhouse` (`tools/blender/kit/industrial.py`, `assets-src/blueprints/neutral/env_roundhouse.toml`):**
   - **13 radiale Stände** über einen satten `~185°–195°`-Bogen:
     - Deutlich erhöhte **radiale Dachrippen / Stehfalz-Träger** (`DARK_METAL`
       oder abgesetztes `Roof`) an jedem Segmentstoß, sodass die Fächerstruktur
       schon aus großer Schrägsicht exakt wie in `ref_ne.png` ins Auge springt!
     - Schlankeres, realistischeres umlaufendes **Oberlichtband** mit
       Sprossenverglasung (nicht klobig weiß!) + 13 runde **Rauchabzüge** mit
       Kegelhauben.
     - **Äußere Backsteinwand** (`[surface] brick = "red", roof = "slate"`):
       Pilaster zwischen allen Ständen, große Bogen-/Sprossenfenster,
       saubere Backstein-Stirnwände mit Gesims.
     - **Innere Torfront:** 13 tiefe bogen- oder rechteckförmige Toröffnungen,
       3–4 halb geöffnete hölzerne Torflügel als lebendige Variation.
   - **Drehscheibe & Strahlen-Gleisfeld:**
     - Plastischer Werkstein-Grubenrand (`ASHLAR`), abgedunkelte Grubenwand,
       kreisförmige Laufschiene, genietete **Stahl-Drehbrücke mit seitlichem
       Bedienhäuschen, Geländer und Gleisschienen**.
     - 13 klar lesbare **radiale Gleisstränge** (dunkle Schwellen + glänzende
       Stahlschienen `GALV`) vom Grubenrand bis in die Tore.
     - Verzicht auf eine überdimensionierte glatte Rechteck-Platte vor der
       Drehscheibe, damit der Übergang zu den 3D-Fächergleisen (`env_rail_track`)
       nahtlos wirkt!
   - **Schadensstufen (`Intact`, `Damaged`, `Ruin`):**
     - `Damaged`: 3–4 Dachfelder eingestürzt (freiliegende radiale Dachbinder),
       Rußspuren, angeknickte Drehbrücke.
     - `Ruin`: Halbhohe bogenförmige Backstein-Rückwandruine mit Trümmerhaufen
       in den Ständen und verkanteter Drehbrücke in der Grube.
   - Dreiecksbudget: `≤ 4 000 Tris` (`just validate-env env_roundhouse` grün!).
2. **Abgleich der Fächergleise auf `factory_city` (`build/factory_city/design.py`):**
   - Sicherstellen, dass die 6 abgehenden `env_rail_track`-Fächergleise exakt
     am Grubenrand der Drehscheibe ansetzen (ohne Lücke und ohne Überlappung
     mit der Drehbrücke!).

## 3. Prüfen und zeigen

- `just env env_roundhouse && just validate-env env_roundhouse`
- `just building-preview env_roundhouse --ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp`
  (Draufsicht, Schrägansicht auf Tore & Drehscheibe, `Damaged`, `Ruin` neben
  `ref_ne.png`).
- `just import && just thumbnails --only=env_roundhouse && just units-web-sync`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots roundhouse_after` (`roundhouse`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes unverändert (bei unveränderten Maßen).

## 4. Nicht Teil dieses Prompts

- Güterzüge & Rangierloks auf den Fächergleisen (Prompt 253).
- Animierte Drehung der Drehscheibe.

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/261-fabrikstadt-ringlokschuppen.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- `env_roundhouse` in `tools/blender/kit/industrial.py` & `assets-src/blueprints/neutral/env_roundhouse.toml` detailgetreu überarbeitet (`96 × 60 × 12,5 m`, 2 956/4 500 Tris, `brick = "red", stone = "sand", roof = "slate"`): 13 radiale Backstein-Lokstände über 192°, kräftige Stehfalz-Dachrippen, umlaufendes schlankes Glas-Oberlichtband, 13 Rauchabzüge, halb geöffnete Holztore, kreisrunde werksteingefasste Drehscheibengrube mit dunklem Grubenboden, Stahlträger-Drehbrücke samt verglastem Bedienhaus und 13 strahlenförmigen Zufahrtsgleisen (ohne störende Rechteckplatte).
- Depotgelände auf `factory_city` per `flat_m = 62 m` auf dem `roundhouse`-Marker exakt nivelliert und die 6 Fächergleise (`N5–P7`) nahtlos an den Grubenrand angeschlossen (`build/factory_city/wave4_final/survey_factory_city_roundhouse_00.5.png`).
