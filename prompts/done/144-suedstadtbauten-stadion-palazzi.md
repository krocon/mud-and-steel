# Prompt 144 – Bauten einer südlichen Großstadt: Stadion, Palazzi, Mietshausblöcke, Hallen, Sportanlagen (zerstörbar)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Die Prompts
> 120 (Mittelmeer-Biom: Pinie, Zypresse, Gebäudefamilie, Kirche mit Campanile)
> und 134 (Großstadthäuser: Blockrand-Baukasten, `[[city_block]]`, vorab
> zerstörte Häuser) sind erledigt (`prompts/done/120-*`, `prompts/done/134-*`).
> Lies zuerst `CLAUDE.md`, dann diese Prompts, `prompts/done/078-hochhaeuser.md`
> und `prompts/done/020-zerstoerung.md`; in `docs/ASSETS.md` Gebäude, Baukasten,
> Budgets; in `docs/ARCHITECTURE.md` „Destruction“, Sicht, Wegfindung, Besetzen;
> `data/destruction.toml`, `data/objects.toml`, `docs/SOURCES.md`,
> `docs/PERFORMANCE.md`; in `docs/MAPS.md` die Skizzen-Tabellen. Sind 137 oder
> 141 (weitere Großstadtbauten) erledigt, deren Bauteile wiederverwenden.
>
> **Vorlage** (nicht im Repo, nur lesen): `docs/.vorlagen/ockerstadt/ockerstadt.webp`,
> ein mit KI erzeugtes Bild eines Stadtviertels in einer südlichen Hauptstadt.
> Hier zählen nur die **Bauten**: ein großes ovales Stadion, ein kleines
> Stadion, große Hofbauten, Blöcke in Ocker und Terrakotta mit flachen
> Ziegeldächern, dichte Viertel kleiner Wohnhäuser, Hallen, Sportplätze. Die
> Karte baut Prompt 145.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Die Bauten einer **südeuropäischen Großstadt um 1944**, als zerstörbare
Kartenobjekte im Mittelmeer-Biom. Vorbilder sind **Bautypen**, keine bestimmten
Gebäude; neutrale Namen im Spiel; Maße als Bautyp mit Quelle nach
`docs/SOURCES.md`, nichts aus anderen Spielen. **Keine politischen Zeichen** der
Zeit an den Bauten (keine Rutenbündel, keine Inschriften, keine Bildnisse).

## 2. Bauten

- **Stadion** aus Teilen `env_stadium_stand` (gerades Tribünenstück, etwa 30 m
  lang, 20 m tief, 10–14 m hoch, offene Stufen aus Beton ohne Dach) und
  `env_stadium_curve` (Kurvenstück), aneinandergereiht zu einem Oval von etwa
  250 m × 190 m um ein Spielfeld mit Laufbahn; dazu ein **Torbau** mit
  Durchfahrt. Bautyp der 1920er/1930er Jahre, **nicht** das überdachte moderne
  Stadion der Vorlage. Das kleine Stadion entsteht aus denselben Teilen (eine
  Tribüne, niedrige Wälle).
- **Mietshausblock „Südstadt“:** eine Fassadenfamilie für die Haustypen aus 134
  (gerade, Eck-, Keil-, Torhaus): vier bis sechs Geschosse, Putz in Ocker,
  Terrakotta, Gelb und Altrosa, Fensterläden, flach geneigte Dächer mit
  Mönch-und-Nonne-Ziegeln oder Dachterrassen, Läden und Werkstätten im
  Erdgeschoss, Balkone mit Eisengittern.
- **Palazzina** `env_palazzina`: frei stehendes Wohnhaus mit drei bis vier
  Geschossen und vier bis acht Wohnungen, etwa 16 m × 14 m, Garten mit Mauer; zwei
  bis drei Varianten. Das ist das Haus der dichten Wohnviertel der Vorlage.
- **Palazzo** `env_palazzo_wing` und Eckstück: drei- bis viergeschossige Flügel
  mit Rustika-Sockel und Kranzgesims, die einen Hof umschließen (Ministerium,
  Kaserne, Schule, Kloster); Hof mit Brunnen oder Bäumen.
- **Halle** `env_hall_concrete`: große Halle der 1930er Jahre (Betonbinder oder
  Bogendach, etwa 80 m × 40 m), als Depot, Markthalle, Fahrzeughalle.
- **Sportanlagen:** Spielfeld, Laufbahn und Tennisplätze als Bodenarten bzw.
  Flächen mit niedrigen Zäunen (überfahrbar); ein Umkleidebau aus vorhandenen
  kleinen Häusern.
- **Kleinbauten der Straße**, soweit sie einfach sind: Brunnenbecken für
  Rondelle, Kiosk, Mauer mit Tor für Gärten und Parks (vorhandene Mauern
  verwenden, wo sie passen).

Alle Bauten in `Intact`, `Damaged`, `Ruin` mit sichtbarem Inneren wie in
078/134. Stadion: beschädigte Tribüne mit eingestürzten Stufen, Ruine als
Schuttwall. Dreiecke je Bau im Budget von 078 (`docs/ASSETS.md`). Fenster,
Läden und Gitter im Shader bzw. als Textur.

## 3. Regeln (Simulation)

- Einträge in `data/objects.toml` und `data/destruction.toml` nach dem Muster der
  Gebäude: Mietshausblock wie das Blockrandhaus aus 134, Palazzina wie ein
  Steinhaus mit mehr Trefferpunkten, Palazzo-Flügel wie ein Blockrandhaus oder
  mehr, Halle schwächer und brennbar, Tribünenstück zäh (massiver Beton).
- **Besetzbar:** Blöcke, Palazzina, Palazzo, Halle. **Tribünen** sind nicht
  besetzbar, aber begehbar gedacht: einfach halten und sie als Mauer mit Höhe
  behandeln (sperren Weg und Sicht, geben Deckung); das **Spielfeld** ist
  offenes Gelände, erreichbar durch den Torbau und durch zerstörte
  Tribünenstücke. Soldaten auf den Rängen wären eine neue Regelart (offener
  Punkt).
- **Der Golden Hash ändert sich** (neue Einträge in den Regeltabellen); gewollter
  Regelzuwachs: Ursache prüfen, Hash neu setzen, im Commit nennen. Vergleichslauf
  auf einer Karte ohne die neuen Bauten zeigt gleiche Ergebnisse wie vorher.

## 4. Zusammenstellungen im Skizzen-Generator

In `docs/MAPS.md` beschreiben; bestehende Skizzenkarten bleiben Bit für Bit
gleich.

- **`[[stadium]]`:** Mittelpunkt, Länge, Breite, Drehung in 90°-Schritten, Lage
  der Tore; setzt Tribünenoval, Spielfeld, Laufbahn, Vorplatz.
- **Palazzo** als Rechteck aus Flügeln mit Hof (wie der Hofbau aus 134).
- **Palazzine-Viertel:** ein Schalter oder eine Tabelle, die Blöcke zwischen
  Straßen in Grundstücke von etwa 22 m × 26 m teilt und je eine Palazzina mit
  Gartenmauer, einer Pinie oder Zypresse und einem Tor setzt; Dichte wählbar.
  Für viele hundert Häuser gedacht: auf die Bildrate achten (Stufe 3).
- **Sportfeld-Gruppe:** Rechtecke mit Feldart und Zaun.
- `[[city_block]]` mit der Fassadenfamilie „Südstadt“.

## 5. Stufen

**Stufe 1 – Modelle:** alle Bauten `Intact`; eine Ansichtskarte
`south_city_test` (etwa 1000 m × 800 m im Mittelmeer-Biom: Stadion mit Vorplatz,
ein Palazzo, sechs Mietshausblöcke an einer Allee mit Pinien, ein
Palazzine-Viertel, eine Halle, Sportplätze); Bilder neben der Vorlage.

**Stufe 2 – Zustände, Regeln, Generator:** Abschnitt 3 und 4; Tests: Weg durch
den Torbau aufs Spielfeld, Bresche in der Tribüne öffnet einen Weg, Besetzen,
Zerstörung in Stufen, zweimal gleicher Lauf ergibt gleichen Hash.

**Stufe 3 – Abschluss:** **Bildrate** über `south_city_test` in jeder Ansicht
und hochgerechnet auf die Stadt aus Prompt 145 (etwa 250 Blöcke und 1500
Palazzine); reicht das Budget nicht, Palazzine zu Zeilen zusammenfassen oder
ferne Häuser vereinfachen und festhalten (`docs/PERFORMANCE.md`). Gefechtsreihe
als Bilder (Kampf um das Stadion), Vorschaubilder für jedes neue Modell
(`just thumbnails --only=…`), `just units-web-sync`, `just catalog-doc`,
`docs/ASSETS.md`, `docs/MAPS.md`, `docs/ARCHITECTURE.md`, `docs/SOURCES.md`.
`just check`, `just selftest`.

## 6. Nicht Teil dieses Prompts

- Die Karte (Prompt 145) und die Technik für sehr große Karten (Prompt 143).
- Antike Bauten (Amphitheater, Tempel, Bögen), Kuppelkirchen, Obelisken.
- Hochstraßen und Kleeblattkreuzungen der Vorlage (nach 1945).
- Soldaten auf Tribünenrängen, Innenräume.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung |
|---|---|
| Ids | 16 neue Modelle: Stadion `env_stadium_stand` (gerades Stück, Variante `Bank` = niedriger Erdwall mit Stufen für kleine Plätze, mit `BankDamaged`/`BankRuin`), `env_stadium_curve`, `env_stadium_gate`; Familie „Südstadt“ `env_block_south`, `_b`, `_c`, `_corner`, `_wedge`, `_gate`; `env_palazzina` (drei Entwürfe `Intact`, `B`, `C` mit eigenen Stufen), `env_palazzo_wing` (mit `Gate`) und `env_palazzo_corner`, `env_hall_concrete`, `env_kiosk`, `env_fountain`, `env_pitch_lines` (`Football`, `Tennis`, `Track`). Gartenmauer: vorhandenes `env_railing_iron` (Gitter mit Torpfeilern, wie bei italienischen Palazzine), Umkleidebau `env_house_med_small` |
| Stadionform | Rechteck mit abgerundeten Ecken statt Ellipse: gerade Stücke von 30 m an allen Seiten, jede Ecke ein Viertelkreis aus fünf Kurvenstücken zu 18° (Feldseite 60 m, Außenseite 80 m Radius). 18° statt 15°, damit alle Drehungen ganze Grad sind (die Karte speichert Grad als ganze Zahl; mit 15° entstanden halbe Grad und sichtbare Fugen). Länge und Breite frei in Schritten von 30 m ab 160 m; 250 × 190 m (Prompt) geht genau auf: je Längsseite drei, je Stirnseite ein Stück, 20 Kurvenstücke. Tore ersetzen das gerade Stück, das einem Punkt `gates_m` am nächsten liegt (Standard: Mitte beider Stirnseiten) |
| Tribüne in den Regeln | Mauer mit Höhe, keine neue Regelart (wie im Prompt): sperrt alle, Sicht bis 12,2 m, Deckung wie jedes panzersperrende Objekt; niemand auf den Rängen (offener Punkt). Massiver Beton: 12 000 Trefferpunkte, Torbau 9 000, unter 7,5 cm wirkungslos (`min_caliber_mm` wie die Festung aus 141). Zerstört: Schuttwall 30 % der Höhe, sperrt nur Fahrzeuge → Bresche für Infanterie; Fahrzeuge kommen nur durch den Torbau aufs Feld. Torbau auf zwei Pylonen (`Shape::Feet` 10 × 10 m an den Ecken), 10 m Durchfahrt (Regel aus 139: so breit, dass Fahrzeuge in jedem Winkel durchkommen), 7,5 m licht |
| Tribünenmodell | ein Querschnitt (Feldmauer 1,4 m, 20 Stufen zu 0,5 × 0,86 m bis 11 m, Umgang, Brüstung bis 12,2 m, verputzte Außenfront mit Pfeilern, Eingängen, Öffnungsreihen, Gesims) wird längs gezogen (gerade oder um einen Mittelpunkt); zwei Mundlöcher (Vomitorien) je geradem Stück. Beschädigt: ein Drittel der Länge mit eingestürzten oberen Rängen (Platten, Schutt, gestufte Front, Löcher); Ruine: rauer Schuttwall 3,5 m mit Stümpfen. Beton Stone kind 2, Front Putz „cream“ |
| Fassadenfamilie „Südstadt“ | die Grundrisse der Kalksteinhäuser aus 134 (wie Alpenstadt und Backstein), fünf / sechs / vier Geschosse; neuer Putzwert `plaster = "south"`: jedes Haus wählt nach seiner Lage eine südliche Farbe (Ocker zweimal, helles Ocker, Terrakotta, Gelb, Altrosa, Lachs, Sand), damit eine Straße nicht einfarbig ist; dazu `yellow`. Mönch-und-Nonne (`roof = "mission"`), Walmdach 22°, `_b` mit Dachterrasse und Treppenhausaufbau. Hof eines Südstadt-Blocks: Hinterhaus `env_house_med_two`, Pinien, Zypressen, Oliven (gleiche Zufallszüge) |
| Fensterläden | im Shader: `city_house` lernt `louvres`: je Fenster zwei Flügel als Wood-Quad (UV 1104 + u), `louvre_shutter` zeichnet Rahmen, Riegel und Lamellen und färbt je Fenster grün, braun oder graugrün; geschlossene Läden als geschlossenes Paar. Einzelbalkone mit Eisengitter (`balcony_span`) als dunkles Band wie in 134 (das Gitter-Material hätte je Haus einen weiteren Zeichenaufruf gekostet) |
| Palazzina | eine Id mit drei Entwürfen (Varianten wie `Plain` in 141): `Intact` vier Geschosse, Einzelbalkone, Walmdach; `B` drei Geschosse, Dachterrasse; `C` vier Geschosse mit Rustika-Sockel (`rustic`) und tiefem Gesims. Wände 16 × 14 m (mit Balkonen 17,6 × 15,6 m), Grundriss `square` (vier Fronten), Eingang an der langen Seite. Regeln: 4 500 Trefferpunkte (Steinhaus 3 500 + mehr), 16 Mann |
| Palazzo | Flügel 40 m und Eckstück 16 m (`city_house`, vier Geschosse 5,2/4,8/4,2/3,6 m, Rustika bis 5,6 m, Kranzgesims 1,1 m, Ocker einheitlich: mit der Hausfarbe je Lage sah jeder Flügel anders aus). Zugang zum Hof: Flügelvariante `Gate` mit Durchfahrt 4,6 × 5 m, nur Infanterie (wie die Torhäuser aus 134). Hof mit Brunnen und vier Bäumen. 12 000 / 9 000 Trefferpunkte, 40 / 20 Mann |
| Halle | eigener Generator: Betonwände 8 m mit Fensterband, Segmentgewölbe auf Rippen alle 8 m, Lichtband im Scheitel, Giebel mit Lünette und Tor, 80 × 40 × 16,7 m; 4 000 Trefferpunkte, brennt wie ein Lagerhaus, 40 Mann mit mehr Aussetzung (15 / 40 %) |
| Sportanlagen | keine neue Bodenart: Spielfeld Gras, Laufbahn und Tennisplätze der Bodentyp Feldweg (im Mittelmeer-Biom Terra rossa, liest sich als Asche bzw. Sand); die Linien als flaches Kartenobjekt `env_pitch_lines` (Farbe 6 cm über dem Boden, sperrt nichts), damit die Plätze aus der Kamera als Sportplätze lesbar sind; niedriger Lattenzaun (überfahrbar), Umkleidehaus |
| Kleinbauten | Brunnen (`env_fountain`, 10 m Becken, sperrt Fahrzeuge, unzerstörbar), Kiosk (`env_kiosk`, sperrt Fahrzeuge, schwere schieben ihn um, brennt), Gartenmauer = vorhandenes Eisengitter mit Torpfeilern |
| Skizzen-Tabellen | `[[stadium]]` (Mitte, Länge, Breite, `turn_deg` in 90°-Schritten, `gates_m`, `forecourt_m`, `track`, `small` = kleiner Platz mit einer Tribüne und drei Wällen), `[[palazzo]]` (Rechteck wie `[[quad]]`), `[[palazzine]]` (Grundstücke 22 × 26 m an allen Straßen im Polygon wie `[[villas]]`, `density`, `railings`, `trees`), `[[sports_ground]]` (`field` football / tennis / track, `courts`, `fence`, `changing`), `[[city_block]] family = "south"`. Stadion und Sportplätze werden eingeebnet und bemalt (`south::ground`); `[[city_quarter]]` lässt sie aus. Allee im Mittelmeer-Biom nur mit Pinien (keine Macchia auf dem Gehweg; keine ältere Karte ist Mittelmeer-Biom) |
| Golden Hash | ändert sich nur durch die gewachsenen Regeltabellen: Demo Seed 42 vorher/nachher (sauberer Build mit eigenem Build-Verzeichnis), jede Einheit an derselben Stelle mit demselben Ziel (`0x0d0e…ba26` → `0xbe60…4bc3`); Wirtschaft `0x8948…c5da` → `0x636f…2845`. Alle 32 älteren Skizzenkarten neu erzeugt: Bit für Bit gleich |
| Bilder je Stufe | Stufe 1: `just south-city-shots` → `build/south_city_test/stage1/` (`compare_*.png` neben der Vorlage); Stufe 2: Schadensstufen `just block-shots build/south_city_test/stage2 south_city_test` (Mittelmeer, Tag und Abend) und Vorschaublätter `build/preview/<id>/<id>_mediterranean.png` (Tribüne, Kurve, Torbau, Südstadt-Haus, Palazzina, Palazzo-Flügel, Halle); Stufe 3: `build/south_city_test/final/`, Gefecht `build/south_city_test/fight/` |
| Gefechtsreihe | `just block-fight build/... south_city_test`: zwei Panzer fahren vor die Nordtribüne (Marker `breach`) und beschießen sie mit dem Befehl „Objekt angreifen“ bis zum Schuttwall (12 000 Trefferpunkte in etwa 30 s Spielzeit), die Trupps stürmen durch die Bresche aufs Feld, die übrigen Fahrzeuge fahren durch den Torbau ein. Der erste Versuch mit „Boden angreifen“ auf die Mitte der Tribüne traf nichts (der Punkt liegt in der Tribüne) |
| Bildrate | gemessen auf dem Mac mini der Session (M1, GPU-gebunden) direkt nacheinander neben `alpine_town_test`: über den Blöcken 32,0 / 25,2 / 22,9 FPS (35 / 110 / 350 m) gegen 28,8 / 25,5 / 23,4; nah, mittel, Dorf −8 % bis +34 %; Übersicht 19,9 gegen 30,7 FPS (der blanke Boden des Mittelmeer-Bioms allein 26,3 gegen 35,3). Hochrechnung auf 145 mit einer nicht eingecheckten Stresskarte (2,4 × 1,6 km, 1 808 Palazzine, 56 Blöcke mit 1 415 Häusern): Ansichten bis 150 m 23–35 FPS, Übersicht 16,4 FPS (5 089 Zeichenaufrufe, 3,5 M Dreiecke) → auf dem M1 Max etwa 60–65 FPS (Faktor 3,9 aus 139/141). Reicht knapp; nichts zusammengefasst oder vereinfacht. Erster Schritt, falls 145 darunter liegt: ein Fernmodell der Palazzina oder ein Gitterstück je Grundstück (`docs/PERFORMANCE.md`) |
| Prüfung | `just check` grün (882 Tests), `just selftest` grün (Flow, Fahrer, Geschützbedienungen, Boote; im Log 39 alte Fehler „Invalid polygon data“ aus `hud_icons.gd` über `state_marks.gd`, nicht neu) |
| Bauten nicht im Prompt | keine Laternen, Bänke, Werbung, Schilder; keine Fahnen am Torbau |

## Ergebnis (29.11.2026)

- 16 Modelle mit Katalog (Bautyp-Quellen), Vorschaubildern und Einheitenseite: Stadion `env_stadium_stand` (mit `Bank`), `env_stadium_curve`, `env_stadium_gate`; Familie „Südstadt“ `env_block_south`, `_b`, `_c`, `_corner`, `_wedge`, `_gate`; `env_palazzina` (Entwürfe `Intact`, `B`, `C`), `env_palazzo_wing` (mit `Gate`), `env_palazzo_corner`, `env_hall_concrete`, `env_kiosk`, `env_fountain`, `env_pitch_lines` (`Football`, `Tennis`, `Track`). Neues Modul `kit/south_city.py`; `city_house` lernt `louvres` (Fensterläden mit Lamellen im Shader, UV 1104), `rustic`, `balcony_span`, `hip_cap`; Putzwerte `yellow` und `south` (südliche Farbe je Haus).
- Regeln: Tribüne als Mauer mit Höhe (sperrt alle, Sicht bis 12,2 m, Deckung), Beton 12 000 Trefferpunkte ab 7,5 cm, Ruine als Schuttwall nur für Fahrzeuge gesperrt; Torbau auf Pylonen mit 10-m-Durchfahrt; Häuser nach Geschossen, Palazzina 4 500 / 16 Mann, Palazzo-Flügel 12 000 / 40 Mann mit `Gate` für Infanterie, Halle 4 000 und brennbar, Kiosk umwalzbar, Brunnen sperrt Fahrzeuge, Linien sperren nichts. Golden Hash `0xbe60…4bc3`, Wirtschaft `0x636f…2845` (Demo gleich).
- Skizzen: `[[stadium]]` (auch `small`), `[[palazzo]]`, `[[palazzine]]`, `[[sports_ground]]`, `[[city_block]] family = "south"` (Hof mit Mittelmeer-Hinterhaus und Pinien); Allee im Mittelmeer-Biom mit Pinien; Karte `south_city_test` (1,0 × 0,8 km); alle 32 anderen Skizzenkarten Bit für Bit gleich.
- Tests: `crates/sim/tests/south_city.rs` (Besetzen, Stufen auch der Entwürfe und des Walls, 5 cm wirkungslos, aufs geschlossene Feld nur durch den Torbau, Bresche nur für Infanterie, Panzer schießen eine Tribüne zur Bresche, Ring aus 20 Kurvenstücken geschlossen, gleicher Hash), `south_city_test_has_its_buildings` (Bauten, Wege aufs Feld, in den Palazzo-Hof und einen Blockhof nur für Infanterie), Karte im Zweimal-Test.
- Bilder: Stufe 1 `build/south_city_test/stage1/compare_*.png`, Stufe 2 `build/south_city_test/stage2/` und `build/preview/<id>/<id>_mediterranean.png`, Stufe 3 `build/south_city_test/final/compare_*.png`, Gefecht `build/south_city_test/fight/`.
- Offen: Soldaten auf den Rängen (neue Regelart), Fahrzeuge aufs Feld nur durch die Tore (der Schuttwall sperrt sie), Vomitorien nur gezeichnet; der Ring der Rondelle ist wie bisher ein Feldweg (rötlich im Mittelmeer-Biom); das Eckhaus der Alpenstadt (141) hat vermutlich dasselbe offene Feld im Walmdach wie die Südstadt-Ecke vor `hip_cap` (Vorschaubild und Dachflächen deuten darauf; nicht neu gebaut); Bildrate nur auf dem M1 gemessen (Hochrechnung auf den M1 Max); die Einheitenseite zeigt Läden und Putzfarben nicht (flache Slotfarben).
