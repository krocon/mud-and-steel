# Prompt 141 – Bauten einer Alpenstadt: Dom, Laubenhäuser, Bergfestung, Flugplatz, Bahnanlagen, Bogenviadukt (zerstörbar)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Prompt 134
> (Großstadthäuser: Blockrand-Baukasten, `[[city_block]]`, vorab zerstörte
> Häuser) ist erledigt (`prompts/done/134-*`). **Empfohlen nach 139** (Burgteile,
> `[[castle_ruin]]`), **137** (Bahnhofshalle, Fallregel für hohe Bauten) und
> **115** (lange Brücken, Vorlandstücke auf Pfeilern); was davon erledigt ist,
> wird wiederverwendet, was fehlt, baut dieser Prompt in der einfachsten Form
> selbst. Lies zuerst `CLAUDE.md`, dann die genannten Prompts in `prompts/done/`,
> `prompts/done/078-hochhaeuser.md` und `prompts/done/020-zerstoerung.md`; in
> `docs/ASSETS.md` Gebäude, Baukasten, Brücken, Budgets; in
> `docs/ARCHITECTURE.md` „Destruction“, Sicht, Wegfindung, Brücken,
> Luftunterstützung („Air support“); `data/destruction.toml`,
> `data/objects.toml`, `docs/SOURCES.md`, `docs/PERFORMANCE.md`; in
> `docs/MAPS.md` die Skizzen-Tabellen und „Bridges“.
>
> **Vorlage** (nicht im Repo, nur lesen): `docs/.vorlagen/alpenstadt/alpenstadt.webp`,
> ein mit KI erzeugtes Bild einer Stadt in einem Alpental. Hier zählen nur die
> **Bauten**: ein Dom mit zwei Türmen und grünen Hauben, dichte Blöcke mit roten
> Dächern, eine Festung mit Kirchturm auf einem Felshügel, ein Flugplatz mit
> Kontrollturm und Halle, ein Bahnhof mit Gleisfeld, Bogenviadukte. Die Karte
> baut Prompt 142.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Die Bauten einer **Stadt im Alpental um 1944**, als zerstörbare Kartenobjekte.
Vorbilder sind **Bautypen**, keine bestimmten Gebäude; neutrale Namen im Spiel;
Maße als Bautyp mit Quelle nach `docs/SOURCES.md`, nichts aus anderen Spielen.

## 2. Bauten

- **Dom** `env_cathedral`: barocke Kirche mit **Doppelturmfassade** (zwei Türme
  um 50–60 m mit grünen Kupferhauben), Langhaus mit Kuppel über der Vierung,
  etwa 70 m × 35 m. Aus Teilen: Turmpaar, Langhaus, Chor, damit sie einzeln
  Schaden nehmen.
- **Laubenhaus:** eine Fassadenfamilie **„Alpenstadt“** für die Haustypen aus
  134 (gerade, Eck-, Keil-, Torhaus): drei bis fünf Geschosse, farbiger Putz
  (Ocker, Rosa, Hellgrün, Weiß), rote Ziegeldächer mit Gauben, **Laubengang**
  (Bögen) im Erdgeschoss an Plätzen und Hauptgassen, Erker. Dazu ein schmales
  **Altstadthaus** `env_house_arcade` (zwei Fensterachsen, vier Geschosse, tiefes
  Grundstück) für geschlossene Zeilen am Markt.
- **Bergfestung** aus Teilen: Ringmauer, Rundturm, Torbau, Wohnbau, Kapelle mit
  Turm, mit Dächern und Wehrgängen (intakt, als Kaserne genutzt). Sind die
  Burgteile aus 139 bzw. 127 da, diese um die **intakte Variante** ergänzen;
  sonst die Teile hier bauen (Mauerstück 20 m, Rundturm 12 m, Torbau mit
  Durchfahrt, Wohnbau, Kapelle).
- **Flugplatz:**
  - `env_hangar`: Flugzeughalle, Stahlfachwerk mit Wellblech oder Holzbinder,
    etwa 40 m × 30 m, große Tore (offen und geschlossen);
  - `env_airfield_tower`: Flugleitungsbau der 1930er Jahre, zwei Geschosse mit
    verglastem Aufsatz, etwa 12 m hoch (nicht der moderne Kontrollturm der
    Vorlage);
  - Barackenzeile aus vorhandenen Baracken, Tanklager aus vorhandenen
    Treibstofflagern;
  - **Rollbahn** als Bodenart bzw. Straßentyp (befestigt, sehr breit) und
    Grasnarbe; abgestellte Flugzeuge nur als Wracks bzw. Kulisse, wenn es dafür
    schon Modelle gibt (sonst offener Punkt).
- **Bahnanlagen:**
  - `env_station_building`: Empfangsgebäude einer mittleren Stadt, drei
    Geschosse, Mittelteil und zwei Flügel, etwa 90 m lang (Kopfbau aus 137
    verwenden, falls vorhanden);
  - `env_platform_roof`: Bahnsteigdach auf Stützen, in Stücken von 30 m, offen
    (sperrt keine Sicht, gibt keine Deckung, für Infanterie begehbar);
  - `env_engine_shed`: Lokschuppen als Ringsegment oder Rechteckschuppen,
    Backstein;
  - `env_signal_box`: Stellwerk, klein, zwei Geschosse;
  - Güterwagen als Kulisse nur, wenn es Modelle gibt (sonst offener Punkt).
- **Bogenviadukt** `env_viaduct_arch`: Steinbogen-Stück von etwa 20 m Länge und
  wählbarer Höhe (10–25 m), aneinandergereiht zu einem Viadukt für **Gleis oder
  Straße**; unter den Bögen frei (Durchfahrt für Fahrzeuge unter einer
  Mindesthöhe, die die Session nach den Regeln aus 115 festlegt). Ist 115
  erledigt, als Variante der Vorlandstücke bauen. Ist 115 nicht erledigt und
  wäre die Unterführung eine neue Regelart, das Viadukt als **Damm mit zwei bis
  drei gemauerten Durchlässen** bauen (Durchlass = kurze Brücke über einen Weg)
  und das echte Viadukt als offenen Punkt notieren.

Alle Bauten in `Intact`, `Damaged`, `Ruin` wie in 078/134. Dom: Türme fallen
einzeln (Fallregel aus 137, falls vorhanden; sonst Ruine an Ort und Stelle wie
der Kirchturm). Viadukt: jedes Stück einzeln sprengbar wie eine Brücke.
Dreiecke je Bau im Budget von 078 (Dom höchstens das Doppelte; in
`docs/ASSETS.md` festhalten).

## 3. Regeln (Simulation)

- Einträge in `data/objects.toml` und `data/destruction.toml` nach dem Muster der
  Gebäude. Richtgrößen: Dom-Langhaus etwa das Doppelte einer Kirche, Turmpaar
  wie eine Kirche, Festungsmauern zäh wie in 139, Hangar und Bahnsteigdach
  schwach (Hangar brennt), Empfangsgebäude wie ein Blockrandhaus, Viaduktstück
  wie eine Steinbrücke.
- **Besetzbar:** Laubenhäuser, Empfangsgebäude, Stellwerk, Lokschuppen, Wohnbau
  und Türme der Festung, Flugleitungsbau, Hangar (wenig Schutz). Nicht
  besetzbar: Domtürme, Bahnsteigdächer, Viadukt.
- **Laubengang:** nur Darstellung; der Grundriss des Hauses reicht bis zur
  Straße (keine begehbare Arkade als Regel; offener Punkt).
- **Rollbahn und Gleisfeld** sind offenes, festes Gelände: schnell für
  Fahrzeuge, ohne Deckung. Gleise bremsen Radfahrzeuge leicht, wenn es dafür
  schon eine Geländeart gibt; keine neue Regel dafür.
- **Flugplatz ohne Regelwirkung auf die Luftunterstützung** (sie kommt weiter vom
  Kartenrand); ein Bonus für den Besitzer wäre eine neue Regel und ist ein
  offener Punkt.
- **Der Golden Hash ändert sich** (neue Einträge in den Regeltabellen); gewollter
  Regelzuwachs: Ursache prüfen, Hash neu setzen, im Commit nennen. Vergleichslauf
  auf einer Karte ohne die neuen Bauten zeigt gleiche Ergebnisse wie vorher.

## 4. Zusammenstellungen im Skizzen-Generator

In `docs/MAPS.md` beschreiben; bestehende Skizzenkarten bleiben Bit für Bit
gleich.

- **Festung:** `[[castle_ruin]]` mit Schalter „intakt“ (oder eigene Tabelle).
- **`[[airfield]]`:** Rollbahn als Linie mit Breite, Grasfläche als Polygon,
  Vorfeld, Hallen, Flugleitungsbau, Baracken, Tanklager, Zaun.
- **`[[rail_yard]]`:** Gleisfeld aus n parallelen Gleisen zwischen zwei
  Punkten, Bahnsteige mit Dächern, Empfangsgebäude, Lokschuppen, Stellwerk,
  Güterschuppen; die Strecke schließt mit `[[rail]]` an.
- **Viadukt:** Schalter an `[[rail]]` bzw. `[[road]]` für einen Abschnitt „auf
  Bögen“ (Höhe aus dem Gelände), mit benannten Durchfahrten.
- `[[city_block]]` mit der Fassadenfamilie „Alpenstadt“.

## 5. Stufen

**Stufe 1 – Modelle:** alle Bauten `Intact`; eine Ansichtskarte
`alpine_town_test` (etwa 1000 m × 800 m: Domplatz mit Laubenhäusern, Festung auf
einer Kuppe, ein Stück Flugplatz, ein kleiner Bahnhof, ein Viadukt über eine
Senke); Bilder neben der Vorlage.

**Stufe 2 – Zustände, Regeln, Generator:** Abschnitt 3 und 4; Tests: Besetzen,
Zerstörung in Stufen, Durchfahrt unter dem Viadukt bzw. durch den Durchlass,
gesprengtes Viaduktstück unterbricht Gleis oder Straße, Fahrt über Rollbahn und
Gleisfeld, zweimal gleicher Lauf ergibt gleichen Hash.

**Stufe 3 – Abschluss:** Kamera am Dom (Regel aus 078), Bildrate über
`alpine_town_test` in jeder Ansicht (`docs/PERFORMANCE.md`), Gefechtsreihe als
Bilder, Vorschaubilder für jedes neue Modell (`just thumbnails --only=…`),
`just units-web-sync`, `just catalog-doc`, `docs/ASSETS.md`, `docs/MAPS.md`,
`docs/ARCHITECTURE.md`, `docs/SOURCES.md`. `just check`, `just selftest`.

## 6. Nicht Teil dieses Prompts

- Die Karte (Prompt 142).
- Stadion, Autobahnkreuz und moderner Kontrollturm der Vorlage (nach 1945).
- Startende und landende Flugzeuge, Flugplatz als Regel, Züge und Lokomotiven.
- Seilbahn, Skischanze, weitere Wahrzeichen.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung |
|---|---|
| Ids | `env_cathedral` gibt es seit Prompt 202 (Dom mit Kronenturm) und steht auf Karten: der Dom heißt in Teilen `env_cathedral_tower` (ein Turm, zweimal gesetzt: „Türme fallen einzeln“), `env_cathedral_nave` (Langhaus mit Westfassade zwischen den Türmen, Querhaus, Vierungskuppel), `env_cathedral_choir`. Festung `env_fortress_wall`, `_tower`, `_gate`, `_hall`, `_chapel`; Alpenstadt-Familie `env_block_alpine`, `_b`, `_c`, `_corner`, `_wedge`, `_gate`; dazu `env_house_arcade`, `env_hangar`, `env_airfield_tower`, `env_station_building`, `env_platform_roof`, `env_engine_shed`, `env_signal_box`, `env_viaduct_arch` (22 neue Modelle) |
| Burgteile aus 127/139 | nicht als Variante ergänzt: die Ruinenteile von 139 haben eigene Regeln (Bergfried nicht besetzbar, Breschen), die Teile von 127 sind eine schottische Burg (Halbmondbatterie, Torhaus ohne Durchfahrt). Eigene Ids mit eigenen Regeln, Geometrie wie 139 (Torbau mit 10-m-Durchfahrt auf Füßen, Mauerstück 20 m), dazu Dächer und gedeckter Wehrgang; `[[castle_ruin]] intact = true` setzt sie |
| Kupferhauben | neuer Oberflächen-Schlüssel `[surface] copper = 1`: Dachflächen der Art 3 (bisher Bretter) werden grünes Kupferblech (Stehfalze, Patina, Schlieren; `env_surface_c.w`), die übrigen Dachflächen behalten ihre Deckung. Kein neues Material, kein neuer Shader; Gebäude ohne den Schlüssel unverändert |
| Laubengang | `city_house` lernt `arcade = [Tiefe, Bogenbreite]`: Rundbögen im Erdgeschoss der Straßenseiten (Zwickel und Laibung), dahinter Boden, Decke und Rückwand mit Läden und Türen; der Gang läuft an den Brandwänden zum Nachbarn weiter. Nur Darstellung (der Grundriss reicht bis zur Straße, wie im Prompt) |
| Häuser mit und ohne Laubengang | dieselbe Id mit Variante `Plain` (Läden statt Bögen) und deren Stufen `PlainDamaged`, `PlainRuin`; die Zerstörung kennt je Klasse nur einen Namen je Stufe: die Simulation liest eine gesetzte Variante, die auf den Stufennamen endet, als diese Stufe, die Darstellung zeigt `<Variante><Stufe>`, wenn es sie gibt (`variant_for`). `[[city_block]] arcades` / `arcade_edges` wählt die Fronten mit Laubengang (Platz, Hauptgasse) |
| Viadukt | **auf Füßen, oben Kulisse**: ein Bogenstück steht auf halben Pfeilern an seinen Enden (`Shape::Feet` 1,5 × 4 m an den Ecken des 20 × 8-m-Kastens), unter dem Bogen fahren alle Fahrzeuge in jeder Richtung durch (lichte Höhe am Scheitel ab 6,9 m; Mindesthöhe nach 115: 4,5 m, alle Fahrzeuge des Katalogs sind niedriger); oben fährt kein Zug und geht niemand. Grund: 115 hat keine Unterführung gebaut (eine Ebene je Wegzelle), Brückendecks sind achsparallel und sperren den Boden darunter, die Viadukte der Vorlage (und der Karte 142) laufen schräg und Straßen führen darunter durch. Ein Damm mit Durchlässen bräuchte dieselbe zweite Ebene. Straßenviadukte mit befahrbarer Fahrbahn: offener Punkt (achsparallel geht `stone_long`) |
| Viadukthöhen | Varianten 10, 13, 16 (`Intact`), 19, 22, 25 m mit eigenen Schadensstufen (`H19Damaged` …); der Generator legt die Gleislinie gerade zwischen den Abschnittsenden, nimmt je Bogen die nächste Höhe und verschiebt den Boden unter der Bogenmitte um höchstens 1,5 m; die Darstellung stellt ein Stück auf den Boden seiner Mitte, die Pfeiler reichen 6 m in den Boden. Unter 8,5 m Höhe ein eigener Damm (1:2) mit Schotterbett |
| Viadukt zerstört | Trefferpunkte 9 000 wie Burgmauerwerk, nur schweres Feuer ab 10 cm, jede Explosion im Kasten zählt (`shelled`); neues Klassenfeld `ruin_outline`: der eingestürzte Bogen sperrt den ganzen Kasten für Fahrzeuge (Infanterie klettert durch), die Nachbarbögen bleiben. „Sprengbar wie eine Brücke“ durch Pioniere: offener Punkt (deren Ladungen sind ein Befehl für Brückendecks) |
| Empfangsgebäude | neues Modell statt des Kopfbaus aus 137 (66-m-Backstein-Kopfbahnhof mit Uhrturm): ein Durchgangsbahnhof aus drei Körpern von `house` (Mittelteil drei Geschosse, Flügel zwei), Hausbahnsteig mit Dach zur Gleisseite, 90 × 18 m |
| Flugplatz | Rollbahn und Vorfeld sind befestigte Straße (Bodenart `road`), Grasnarbe der normale Boden, um die Rollbahn frei von Bäumen und Häusern; Hallen-Variante `Open` (Tore offen); Baracken und Tanklager aus vorhandenen Modellen. Kein Bonus für die Luftunterstützung. Abgestellte Flugzeuge: keine Kulissenmodelle vorhanden (offener Punkt) |
| Bahnanlagen | Gleise sind wie bisher Schotterbetten von `[[rail]]` (offen, Tempo eines Feldwegs, keine neue Regel); Bahnsteig mit Dach sperrt Fahrzeuge (sie steigen nicht auf den Bahnsteig), Infanterie geht darüber, verdeckt keine Sicht. Lokschuppen als Rechteckschuppen für drei Gleise. Güterwagen: keine Modelle (offener Punkt) |
| Trefferpunkte | Alpenhäuser 7 500 / 6 000 / 4 500 (5 / 4 / 3 Geschosse), Torhaus 5 000, Altstadthaus 3 500; Domlanghaus 12 000 (doppelte Kirche), Domtürme und Chor 6 000 (wie Kirche; Türme fallen: Band 56 × 22 m); Festungsmauer 6 000 mit Bresche für Infanterie, Turm und Torbau 9 000, Wohnbau 7 000, Kapelle 5 000 (Festungsmauerwerk ab 7,5 cm); Hangar 2 500 (brennt wie die Scheune), Bahnsteigdach 800, Empfangsgebäude 9 000, Lokschuppen 6 000, Flugleitungsbau 3 500, Stellwerk 2 500 (brennt wie Holzhäuser) |
| Besetzen | Alpenhäuser 30 / 20 / 14 / 20 / 20 / 12, Altstadthaus 10, Domlanghaus 40, Chor 12, Wohnbau 32, Festungsturm 12, Torbau 16, Kapelle 8, Empfangsgebäude 48, Lokschuppen 30, Stellwerk 6, Flugleitungsbau 10, Hangar 20 mit wenig Schutz (30 % / 55 %). Nicht: Domtürme, Bahnsteigdach, Viadukt, Festungsmauer |
| Budgets | Häuser 6 000 wie 134/137, Domlanghaus und Empfangsgebäude 12 000 (das Doppelte), Domturm, Chor, Hangar, Lokschuppen 6 000, Wohnbau und Kapelle 5 000, übrige 3 000; gebaut 208–11 738 |
| Zusammenstellungen | eigene Tabellen: `[[cathedral]]` (Mitte, Blickrichtung der Fassade), `[[airfield]]` (Rollbahn, Vorfeld mit Rollweg, Hallen, Flugleitungsbau, Baracken, Tanklager, Zaun), `[[rail_yard]]` (Gleise, Inselbahnsteige mit Dächern, Empfangsgebäude mit Vorplatz, Lokschuppen mit Stumpfgleisen, Stellwerk, Güterschuppen), `[[rail]] viaduct_m` / `passages_m` (Bogenstücke, Durchfahrten möglichst weit von den Pfeilern), `[[castle_ruin]] intact`, `[[city_block]] family = "alpine"`. Alle anderen Skizzenkarten Bit für Bit gleich |
| Golden Hash | ändert sich nur durch die gewachsenen Regeltabellen (und `ruin_outline`): Demo Seed 42 vorher/nachher, jede Einheit an derselben Stelle mit denselben Trefferpunkten (`0x3707…df91` → `0x0d0e…ba26`); Wirtschaft `0x2e72…6ef7` → `0x8948…c5da` |
| Bilder je Stufe | Stufe 1: `just alpine-town-shots` → `build/alpine_town_test/stage1/` (`compare_*.png` neben der Vorlage); Stufe 2: Schadensstufen `just block-shots build/alpine_town_test/stage2 alpine_town_test` und Vorschaublätter `build/preview/<id>/`; Stufe 3: `build/alpine_town_test/final/`, Kamera am Dom `build/alpine_town_test/cathedral-camera/`, Gefecht `build/alpine_town_test/fight/` |
| Bildrate | gemessen auf dem Mac mini der Session (M1, GPU-gebunden, schon der blanke Boden unter 40 FPS) neben `spa_town_test` auf derselben Maschine: Altstadt 22,0 / 24,9 / 22,7 FPS gegen 30,9 / 25,2 / 21,6 (35 / 110 / 350 m), Übersicht 26,4 gegen 31,8; gleiche Größenordnung, auf dem M1 Max (Ziel ≥ 60) hochgerechnet etwa 85–100 FPS, dort nicht gemessen; nichts zusammengefasst |
| Gefechtsreihe | `just block-fight build/alpine_town_test/fight alpine_town_test`: ein Trupp besetzt das Laubenhaus an der Hauptgasse (Marker `blocks`), zwei Panzer schießen es zur Ruine |

## Ergebnis (29.11.2026)

- 22 Modelle mit Katalog (Bautyp-Quellen), Vorschaubildern und Einheitenseite: Dom aus Teilen `env_cathedral_tower` (zweimal, fällt), `env_cathedral_nave` (Vierungskuppel), `env_cathedral_choir`; Alpenstadt-Familie `env_block_alpine`, `_b`, `_c`, `_corner`, `_wedge`, `_gate` und `env_house_arcade` mit Laubengang (`city_house` `arcade`, `hip_dormers`; Varianten `Plain` ohne Laubengang); Bergfestung `env_fortress_wall` (gedeckter Wehrgang), `_tower`, `_gate`, `_hall`, `_chapel`; `env_hangar` (`Open`), `env_airfield_tower`; `env_station_building`, `env_platform_roof`, `env_engine_shed`, `env_signal_box`; `env_viaduct_arch` in sechs Höhen (10–25 m) mit eigenen Schadensstufen. Neues Modul `kit/alpine.py`, Kupfer als Oberflächen-Schlüssel `[surface] copper`.
- Regeln: Einträge in `objects.toml`, `destruction.toml`, `infantry.toml`, `fire.toml`, `vision.toml`; Domtürme fallen (Band 56 × 22 m); Festungsmauerwerk ab 7,5 cm mit Bresche für Infanterie; Hangar brennt; Viadukt auf Pfeilern (unten frei, oben Kulisse), nur ab 10 cm, neues Klassenfeld `ruin_outline` (eingestürzter Bogen sperrt Fahrzeuge); Stufen-Varianten je Ausgangsvariante (`PlainRuin`, `H19Damaged`) in Simulation und Darstellung. Golden Hash `0x0d0e…ba26`, Wirtschaft `0x8948…c5da` (Demo gleich).
- Skizzen: `[[cathedral]]`, `[[airfield]]`, `[[rail_yard]]`, `[[rail]] viaduct_m` / `passages_m`, `[[castle_ruin]] intact`, `[[city_block]] family = "alpine"` mit `arcades` / `arcade_edges`; Karte `alpine_town_test` (1,0 × 0,8 km); alle 29 anderen Skizzenkarten Bit für Bit gleich (neu erzeugt und verglichen).
- Tests: `crates/sim/tests/alpine_town.rs` (Besetzen, Stufen auch der `Plain`- und Höhenvarianten, Durchfahrt unter dem Viadukt bei 0/30/45°, gesprengtes Bogenstück sperrt seine Durchfahrt für Fahrzeuge, 7,5 cm wirkungslos, Panzer durch den Festungstorbau, Domturm fällt 56 m, gleicher Hash), `alpine_town_test_has_its_buildings` (Bauten, gerade Gleislinie über dem Viadukt, Wege in den Festungshof, über die Rollbahn, über das Gleisfeld, unter dem Viadukt durch), Karte im Zweimal-Test.
- Bilder: Stufe 1 `build/alpine_town_test/stage1/compare_*.png`, Stufe 2 `build/alpine_town_test/stage2/` und `build/preview/<id>/<id>_forest.png`, Stufe 3 `build/alpine_town_test/final/compare_*.png`, `build/alpine_town_test/cathedral-camera/`, `build/alpine_town_test/fight/`.
- Offen: befahrbares Straßenviadukt mit Durchfahrt darunter (zwei Ebenen je Wegzelle; achsparallel ohne Durchfahrt geht `stone_long`), Pioniere sprengen Viaduktstücke (Sprengbefehl für Kartenobjekte), oben auf dem Viadukt geht niemand (keine Züge), Laubengang nur Darstellung, kein Luftunterstützungs-Bonus für den Flugplatzbesitzer, abgestellte Flugzeuge und Güterwagen als Kulisse (keine Modelle), Bildrate nur auf dem M1 gemessen, die Einheitenseite zeigt Kupfer und Laubengang nicht (flache Slotfarben).
