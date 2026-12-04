# Prompt 267 – Fabrikstadt: Backstein-Stadthäuser & zerschossene Trümmerblöcke (`A3–L13`)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Town and
> winter buildings“, „Surfaces per building“), `docs/SOURCES.md`,
> `prompts/done/134-grossstadthaeuser-blockrand.md`,
> `prompts/done/186-feinere-gebaeude-oberflaechen.md` und
> `prompts/done/240-zerfetzte-daecher-und-truemmerhaufen.md`. Im Code:
> `tools/blender/kit/city.py` (`block_brick*`),
> `tools/blender/kit/buildings.py` (zerfetzte Dächer & Ziegel-Trümmerhaufen),
> `assets-src/blueprints/neutral/env_block_brick*.toml`,
> `godot/assets/shaders/env_surface.gdshaderinc`,
> `godot/assets/shaders/env_roof.gdshaderinc`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (das gesamte zerschossene
> Stadtzentrum `D5–J10`, die Ruinenblöcke `A3–C5`, `D11–E12`, `K10–L11`,
> `H12–H13` sowie die intakten/halbzerstörten Gründerzeit-Backsteinblöcke an
> `A9`, `C10`, `F3–H5`, `C3–E3`, Nahansichten `ref_nw.png`, `ref_sw.png`,
> `ref_se.png`) und `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Werden neue speziell für zerschossene
> Industrie-Ruinen optimierte Blockmodelle (`env_ruin_block_a`,
> `env_ruin_block_b`) eingeführt, erweitern sie `data/objects.toml` und
> `data/destruction.toml` gewollt (Hashes sauber prüfen & dokumentieren). Reine
> Modell-/Oberflächenverbesserungen an `env_block_brick*` halten den Golden Hash
> unverändert!

## 1. Vorlagenanalyse & Ist-Zustand

Die **zerschossenen und teilweise ausgebrannten Backstein- und Putz-Stadthäuser**
machen rund die Hälfte der bebauten Fläche von
`docs/.vorlagen/fabrikstadt/fabrikstadt.webp` aus – und haben einen enorm
detailreichen, malerischen Ruinen-Charme, den die aktuellen `env_block_brick`-
Ruinen nur teilweise treffen:

1. **Warme europäische Gründerzeit-Mischfassaden (`Intact` & `Damaged`):**
   - 3- bis 4-geschossige städtische Wohnhäuser und Kontorbauten in lebendigem
     Wechsel aus **warmem Terrakotta-/Rost-Backstein** (`#8b4f3a`), **hellem
     Ocker-/Sandstein-Putz** (`#b8a588`) und **verwittertem Grau-Sandstein**
     (`#8f897e`), mit hellen Fenster-Umrahmungen, Erdgeschoss-Ladenzonen,
     dunklen **Schiefer-Walm- und Mansarddächern** (`#424950`), Gauben und
     kleinen Kaminen.
2. **Ikonische ausgebrannte Ruinen-Hüllen (`Ruin` — Herzstück von `fabrikstadt.webp`!):**
   - Schau genau auf `ref_nw.png` und `ref_sw.png`! Die Ruinenblöcke sind
     **keine flachen Knie-hohen Mäuerchen**, sondern **2- bis 3-geschossige,
     ausgehohlte Fassadengerippe** mit:
     - **Scharf gezackten, unregelmäßig ausgebrochenen Mauerkronen** (eine
       Hausecke steht noch 3 Stockwerke hoch, die Mitte ist auf 1,5 Stockwerke
       herabgebrochen!),
     - **Tiefen, schwarzen ausgebrannten Fensterhöhlen** durch alle erhaltenen
       Geschosse (klar lesbares Fensterraster in den Ruinenwänden!),
     - **Sichtbaren verkohlten hölzernen Dachsparren, schräg eingestürzten
       Deckenbalken und halb stehenden Zwischenwänden** im Inneren!
     - **Üppigen, hell-ockerfarbenen und backsteinroten Schutt- und
       Mauerwerk-Trümmerbergen**, die innen hoch aufgeschüttet sind und über
       durchbrochene Erdgeschoss-Mauern weich in den Hof und an den Gehsteigrand
       auslaufen!
- *Ist-Zustand:* Die aktuellen `env_block_brick*:Ruin`-Modelle sind oft zu
  niedrig, zu gleichmäßig kastenförmig und haben blassgraue glatte Innenwände
  ohne verkohlte Balken-Skelette, ohne dramatisch gezackte 3-Geschoss-Fassaden-
  Reste und ohne den warm-cremefarbenen/ziegelroten Schutt-Kontrast der Vorlage.

## 2. Ziel

1. **Ruinen- & Schadens-Qualitätssprung (entweder als überarbeitete `Damaged`/`Ruin`-Stufen der `env_block_brick*`-Familie oder als eigene Ruinen-Blockfamilie `env_ruin_industrial_*` für `factory_city`, ohne andere Karten ungewollt umzufärben):**
   - **Dramatische gezackte Fassaden-Hüllen (2–3 Geschosse hoch):**
     - Asymmetrische, ausgebrochene Mauerkronen mit 2–3 erhaltenen
       Fenstergeschossen an Eck- und Giebelpartien, dunklen leeren
       Fensteröffnungen, Rußfahnen über den Fensterstürzen und stehenden
       inneren Trennmauern/Schornsteinzügen!
   - **Verkohlte Dach- und Deckenbalken:**
     - Schräg eingeknickte, verkohlte Holzsparren und Deckenbalken (`Wood`
       Kind 3 `charred`) quer durch das offene Hausinnere und am Dachrand –
       analog zu den zerfetzten Dächern aus Prompt 240, aber auf städtische
       3–4-geschossige Blockrandhäuser übertragen!
   - **Farbreiche, plastische Trümmerhaufen (`_Debris`):**
     - Mehrteilige, kantige Schuttkegel in warmem **Sandstein-/Mörtel-Ocker**
       (`ASHLAR` / `OCHRE_PL`) durchsetzt mit **Backstein-Brocken (`BRICK`)**
       und verkohlten Balkenstücken, die das Ruinen-Innere satt füllen.
   - **Farbvielfalt wie in `fabrikstadt.webp`:**
     - Mindestens 3 harmonisch abgestimmte Fassaden-Töne über `[surface]`
       (`brick = "red"`, `plaster = "ochre"` / `"cream"` mit `spall = 0.35`,
       `stone = "sand"` / `"grey"`), damit eng gepackte `2×2`-Ruinenblöcke
       lebendig und organisch statt geklont wirken!
   - Dreiecksbudget: `≤ 3 500 Tris` je Blockstück (`just validate-env` grün!).
2. **Dichte Block-Zusammenstellung auf `factory_city` (`build/factory_city/design.py`):**
   - Alle 20+ Ruinen- und Stadthausblöcke auf `prompts/156-2d-karte.png`
     (`A3–C5`, `D5–J10`, `D11–E12`, `K10–L11`, `H12–H13`, `P13`, `P15`) sauber
     mit den neuen Fassaden- und Ruinenvarianten füllen, sodass die dichte,
     zerbombte Großstadt-Silhouette von `fabrikstadt.webp` entsteht.

## 3. Prüfen und zeigen

- `just env ... && just validate-env ...`
- `just building-preview` für jedes geänderte/neue Stadthaus- und Ruinenmodell
  direkt neben `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (`ref_nw.png` &
  `ref_sw.png`).
- `just import && just thumbnails --only=... && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots blocks_after` (`town_hall`, `station`, `bridges`,
  `compare_oblique.png`).
- `just check`, `just selftest` (und Golden Hashes sauber aktualisieren, falls
  neue IDs in `objects.toml` ergänzt wurden).

## 4. Nicht Teil dieses Prompts

- Große Industrie-Wahrzeichen (Prompts 258–266).
- Begehbare Keller oder veränderte Infanterie-Besatzungsregeln.

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/267-fabrikstadt-stadthaeuser-und-truemmerbloecke.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Neue dreiteilige Gründerzeit-Stadthaus- & Industrie-Ruinenfamilie (`env_ruin_industrial_a` roter Backstein, `env_ruin_industrial_b` abplatzender Ockerputz `spall = 0.35`, `env_ruin_industrial_c` Dunkelziegel/Graustein; je `22 × 14 × 13,5 m`, 1 624/3 500 Tris) in `tools/blender/kit/industrial.py`, Blueprints & Katalog/Regeldateien gebaut.
- `Intact` mit 3 Geschossen, Walmdach, Gauben & Kaminen; `Damaged` als ausgehöhlte Schale mit aufgerissenem Dach, dunklem verkohltem Innenboden & freiliegenden verkohlten Sparren (`Wood kind=3`); `Ruin` als dramatische, asymmetrisch gezackte 2–3-geschossige Fassadenhülle mit durchbrochenen Fensterhöhlen, Trennwand, Kaminzug, schrägen verkohlten Balken und warmen Sandstein-Ocker-/Backstein-Schuttkegeln.
- Sämtliche 30+ dichten Stadt- und Ruinenblöcke (`A3–L13`) auf `factory_city` damit bestückt (`build/factory_city/wave4_final/survey_factory_city_station_00.5.png`, `town_hall`, `south`, `compare_oblique.png`).
