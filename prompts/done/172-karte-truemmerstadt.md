# Prompt 172 – Karte nach Bildvorlage: Trümmerstadt (Flussgabel, drei Brücken, Häuserkampf)

**Zweck (Prompt 247, Kartentags):** Tag `multiplayer` – punktsymmetrisch, 1 gegen 1 und 2 gegen 2; Symmetrietest und KI-Turnier bleiben Pflicht. Der Tag steht in der Skizze bzw. in `map.toml` (`tags = [...]`, `docs/MAPS.md` „Map tags“) und mit Begründung und Alternative in der Entscheidungen-Tabelle.

> In einer frischen Session im Repo-Ordner ausführen. Keine harte
> Voraussetzung: Häuser mit `Intact` / `Damaged` / `Ruin` gibt es seit 078.
> **Empfohlen nach** 134 (Großstadthäuser), 155 (Fabrik, Schornstein,
> Kaimauer), 139 (Kleinstadtbauten) und 122 (Look je Karte); was davon fehlt,
> ersetzt die Session durch den nächsten vorhandenen Baustein und schreibt
> einen offenen Punkt. Keine neuen Modelle in diesem Prompt.
>
> Lies zuerst `CLAUDE.md`, dann `prompts/done/088-karten-nach-bildvorlagen.md`
> ganz und von `prompts/done/078-*` Ziel und Ergebnis, dazu, falls erledigt,
> `156-*` (Fabrikstadt) und `170-*` (Inselstadt). In `docs/MAPS.md` „Maps
> from picture sketches (prompt 088)“ ganz, die Einträge `river_city` und
> `city_large` (Symmetrie-Abschnitt: Punktsymmetrie), „Bridges“, „Objects“;
> in `docs/ARCHITECTURE.md` Wegfindung (Größenklassen: Panzer brauchen 8 m,
> besser 10–12 m), Sicht, „Destruction“, Gebäude besetzen, „Field works“;
> `data/scale.toml` (`[range]`), `data/objects.toml`, `data/terrain.toml`,
> `docs/TEAMS.md`, `docs/SOURCES.md`, `crates/cli/src/gen_sketch.rs` und
> `data/map_sketches/river_city.toml`.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/truemmerstadt/img.webp`: ein mit KI (ChatGPT) erzeugtes,
> frei erfundenes Bild, 1312 × 1199 px, **fast Draufsicht** (leicht schräg
> von Süden). Die Häuser sind im Bild zu klein gezeichnet: Die Session
> skaliert nach echten Hausmaßen (Wohnhaus 8–12 × 10–14 m, Straßen 10–14 m,
> Gassen 6–8 m) und zeigt den Plan in Stufe 1 neben dem Bild. Rauch und Brände
> sind Stimmung. Es gibt **keine SVG und keine Beschreibung**: Maße und Regeln
> kommen aus diesem Prompt.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Skizzenkarte `rubble_town` (im Spiel „Trümmerstadt“ / „Rubble town“),
Team Nord gegen Team Süd: eine **mittelgroße Stadt, schon weitgehend in
Trümmern**, die ein Fluss in zwei Hälften teilt. Fast jedes zweite Haus ist
beschädigt oder Ruine, in den Höfen stehen kahle Bäume, Schutt liegt in den
Straßen. Gekämpft wird **von Haus zu Haus** und um die **drei Brücken** in der
Stadtmitte. Am Stadtrand beider Seiten liegen Gräben mit Bunkern.

Die Vorlage zeigt (Bildkoordinaten in Pixeln, x nach rechts, y nach unten;
die Meter ergeben sich erst aus der Skalierung):

- **Fluss** etwa 40–60 m breit (im Bild 60–90 px), mit Ufermauern, kleinen
  Stegen und Booten: Ein **Westarm** läuft am linken Rand von Nord nach Süd
  (x ≈ 150–250), knickt bei y ≈ 600 und der **Hauptarm** läuft nach Osten zum
  rechten Rand (bei y ≈ 450); der Westarm läuft unten links weiter nach Süden;
- **Brücken:** drei breite **Straßenbrücken** über den Hauptarm bei
  (375, 660), (730, 650) und (1150, 490); kleinere Brücken und Stege über den
  Westarm bei (200, 70), (240, 245), (165, 580) und (60, 850);
- **Nordstadt** (zwischen Westarm und Hauptarm, oben): unregelmäßige Blöcke
  aus Wohnhäusern mit Gärten, eine **Kirche** mit Turm bei (500, 120) und ein
  **runder Platz mit Denkmal** davor (435, 200), ein großes **Herrenhaus** bei
  (835, 100), ein **Ringweg** um die Stadt, am Nordostrand Gräben;
- **Südstadt** (unter dem Hauptarm): ein **Fabrikviertel** mit Schornstein
  und langen Hallen im Südwesten um (250, 850), Wohnblöcke in der Mitte, eine
  **Parkanlage mit Brunnen** im Südosten um (985, 850), Lagerhallen am Ufer;
- **Westufer** (links vom Westarm): Wiese, Nadelwäldchen, Zickzack-Gräben;
- **Stadtrand Süd** (y ≈ 1000–1150): durchgehende Grabenlinie mit
  Holzverschalung, zwei **Rundbunker** bei (300, 1050) und (1020, 1025),
  Panzersperren, Schützenlöcher, dahinter Nadelwald;
- **Straßen** von Brücke zu Brücke und durch die Stadt, alle unbefestigt
  oder zerfahren, mit Fahrzeugwracks und Kisten.

## 2. Größe, Symmetrie, Spieler

- **Größe:** Die Stadt im Bild wird nach Hausmaßen auf etwa **1200 × 1100 m**
  skaliert. Die Karte legt Umland an, damit die Starts außer Reichweite liegen:
  Vorschlag **2400 × 2400 m**, Stadt in der Mitte, rundum Felder, Wälder und
  Vorstadt im Stil des Bildes. Biom `forest`, **später Winter / Vorfrühling**
  (kahle Bäume, braune Wiesen, ohne Schnee), Wetter bedeckt.
- **Punktsymmetrisch** um die Mitte des Hauptarms, (x, y) → (−x, −y), wie
  `city_large` und 156: Die Session zeichnet die **Nordhälfte** nach dem Bild
  (Nordstadt mit Kirche, Platz, Herrenhaus, Westarm nach Norden, Gräben am
  Nordrand) und dreht sie für die Südhälfte. Folgen, die so gewollt sind:
  - der Hauptarm läuft als flache S-Kurve West–Ost durch die Mitte; die
    mittlere der drei Straßenbrücken liegt auf dem Drehpunkt, die beiden
    anderen tauschen durch die Drehung die Plätze;
  - der Westarm nach Norden bekommt sein Gegenstück als **Ostarm nach Süden**
    (die Karte hat damit eine Z-Form aus Wasser), der Westarm nach Süden aus
    dem Bild entfällt;
  - Kirche, Denkmalplatz und Herrenhaus haben ihr Gegenstück im Süden; das
    **Fabrikviertel** und der **Park mit Brunnen** aus dem Bild werden in die
    Nordhälfte übernommen (Fabrik im Nordosten am Ostufer, Park im
    Nordwesten), damit beide Hälften beides haben. Hausvarianten dürfen
    abweichen, Grundrisse, Wege und Deckung nicht.
- **Spieler:** 1 gegen 1 und 2 gegen 2, Team Nord gegen Team Süd. Vorschlag:
  Spieler 0 (Nord) im Nordwesten hinter dem Westarm, Spieler 2 (Nord) im
  Nordosten, Spieler 1 (Süd) im Südosten hinter dem Ostarm, Spieler 3 (Süd)
  im Südwesten; bei 1 gegen 1 nur 0 und 1 (diagonal). Jeder Start: 60 m flach
  und frei, hinter der eigenen Grabenlinie, mindestens zwei Fahrzeugausfahrten.
- **Versorgungspunkte:** 9–11, paarweise gedreht, nach dem Ort benannt.
  Vorschlag: mittlere Brücke (Drehpunkt, neutral), je 1 an den beiden anderen
  Brückenköpfen, Kirchplatz, Herrenhaus, Fabrik, Park, je 1 hinter jedem
  Start.

## 3. Spielregeln für den Aufbau

- **Brücken:** drei Straßenbrücken über den Hauptarm (`env_bridge_stone`,
  mindestens 12 m Fahrbahn), jede einzeln sprengbar; jede Seite behält nach
  dem Sprengen einer beliebigen Brücke noch einen Fahrzeugweg über den Fluss.
  Die kleinen Brücken über den Seitenarm (Holz oder Stein) tragen leichte
  Fahrzeuge oder nur Infanterie: die Session entscheidet je Brücke und
  begründet. **Keine Furt** im Hauptarm; im Seitenarm höchstens eine flache
  Furt für Infanterie, wenn die Brückenprobe sonst scheitert.
- **Zerstörung:** etwa **40 %** der Häuser beginnen als `Damaged`, **25 %**
  als `Ruin`, gleich verteilt auf beide Hälften (durch die Drehung von
  selbst). Schutt nur an den Straßenrändern: Hauptstraßen behalten **12 m**
  freie Fahrbahn, Gassen 6–8 m für Infanterie und leichte Fahrzeuge.
- **Häuserkampf:** Häuser besetzbar, je Block mindestens zwei Eingänge,
  Ruinen als Deckung ohne Dach. Der **Kirchturm** ist der beste
  Aussichtspunkt; er darf keinen Start einsehen. Größte freie Fläche ohne
  Deckung in der Stadt höchstens 200 m, im Umland höchstens 500 m.
- **Stadtrand:** Grabenlinie, Draht, Sperren und Rundbunker
  (`fort_bunker_mg`, `fort_hedgehog`, `[[trench]]`, `[[wire]]`) wie im Bild,
  mit einer Fahrzeuggasse von mindestens 12 m an jeder Ausfallstraße.
- **Reichweiten:** Abstände rechnen und als Tabelle festhalten: Mörser vom
  eigenen Stadtrand erreichen den Fluss, leichte Artillerie vom Start
  erreicht die Brücken, aber nicht den gegnerischen Stadtrand.
- Gebäudezahl deutlich unter 3000 (Stadt etwa 250–400 Häuser).

## 4. Stufen

### Stufe 1: Plan und Skizze

Zuerst den skalierten Plan (Wasser, Brücken, Straßen, Blöcke, Plätze, Gräben,
Starts) als Bild neben der Vorlage zeigen, mit den gewählten Maßen und der
Drehung. Dann `data/map_sketches/rubble_town.toml`, erzeugt mit
`just gen-sketch rubble_town`. Bilder aus dem Spiel: Übersicht, jede
Straßenbrücke, Kirche mit Platz, Fabrik, Park, Grabenlinie mit Bunker, neben
dem Ausschnitt der Vorlage.

### Stufe 2: Prüfen

- `just map-check rubble_town`, `just map-reach rubble_town`: jeder Start und
  jeder Versorgungspunkt für Fahrzeuge erreichbar, auch mit jeder einzelnen
  gesprengten Brücke (Brückenprobe wie 131/152).
- Symmetrietest (Drehung), Test wie bei den anderen Skizzenkarten (zweimal
  erzeugt, gleiche Dateien).
- Engste Fahrzeuggasse auf jeder Brücke und Hauptstraße messen (≥ 12 m),
  auch mit dem Schutt der Anfangszerstörung.
- Sichtfeld-Bilder aus dem Kirchturm, vom Herrenhaus, von der mittleren
  Brücke; Reichweitentabelle.
- Wegsuche und Bildrate in der dichten, zerstörten Stadt wie bei
  `river_city` (`docs/PERFORMANCE.md`).
- **KI-Turnier** 1 gegen 1 und 2 gegen 2, auch mit vertauschten Seiten,
  Ergebnis in `docs/AI.md`: Ziel höchstens 55 % für eine Seite. Probleme der
  KI im Häuserkampf als offene Punkte; die KI nicht umbauen.

### Stufe 3: Look und Abschluss

Später-Winter-Look (kahle Bäume, braune Wiesen, nasse Straßen), Schutt- und
Brandspuren, Wasser mit Strömung. Menüname und Übersetzung, Eintrag in der
Tabelle der Skizzenkarten in `docs/MAPS.md` (mit Zuordnung Vorlage →
Baustein, Skalierung, Reichweiten- und Sichttabelle), `docs/SOURCES.md`
(Vorlage frei erfunden, kein reales Vorbild), `just selftest`,
`just lan-selftest`, `just check`. Der Golden Hash ändert sich durch eine neue
Karte nicht.

## 5. Nicht Teil dieses Prompts

- Neue Modelle (Herrenhaus, Denkmal, Brunnen, Bootsstege, falls nicht
  vorhanden): vorhandene Objekte als Ersatz, offene Punkte.
- Rauch und Brände als dauerhafte Kartenelemente.
- Eine Mission mit vorgegebenen Armeen.
- KI-Verbesserungen für Häuserkampf.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung | Grund | Alternative |
|---|---|---|---|
| Kartenzweck (Tag) | `tags = ["multiplayer"]` | Punktsymmetrische 1v1-/2v2-Stadtkarte mit Pflicht-Symmetrie-, Brücken- & Zerstörungsprobe und KI-Turnier nach Prompt 247 | zusätzlich `demo` |
| Vorlage | nur das Bild (`docs/.vorlagen/truemmerstadt/img.webp`, nach Hausmaßen skaliert); Maße und Regeln aus diesem Prompt | keine SVG vorhanden | – |
| Symmetrie & Wasser | `mirror = "point"` um `(1, 1)` plus Entwurfsskript `build/rubble_town/design.py`; Hauptarm West–Ost in flacher S-Kurve + NW-Seitenarm / gespiegelter SE-Seitenarm (Z-Form), 0 Furten | Garantiert bitgenaue Zell- und Wegsymmetrie über alle 360 000 Zellen | Hand-Skizze |
| Seitenarm-Brücken | obere & untere Brücke als volle Steinbrücken (`stone`), mittlere Seitenarm-Brücke als 16-t-Holzbrücke (`wood`) | Alle schweren Panzer behalten bei jeder einzelnen gesprengten Brücke mehrere volle Wege über den Seitenarm, während die Holzbrücke leichte Kräfte und Infanterie begünstigt | alle Holz oder alle Stein |
| Spieler & Größe | `2 400 × 2 400 m`, Stadt ~`1 200 × 1 100 m`, Team 0 Nord (`0 NW, 2 NE`) gegen Team 1 Süd (`1 SE, 3 SW`), 1v1 `0` vs `1` | Starts `1 769 m` getrennt (außer Divisionsartillerie), Stadt im Maßstab realer Hausgrößen | kleiner (Starts in Artillerie-Reichweite) |
| Jahreszeit & Look | `biome = "forest"`, `look = "mud"`, `weather = "overcast"` | Spätwinter / Vorfrühling ohne Schnee mit kahlen Bäumen (`shattered`), matschigen Wiesen und bedecktem Himmel | Standard-`forest` |

## Ergebnis

- **Skizze & Karte (`data/map_sketches/rubble_town.toml` → `data/maps/rubble_town/`, `tags = ["multiplayer"]`, `2 400 × 2 400 m`, `forest`, `look = "mud"`, `weather = "overcast"`, `mirror = "point"`):**
  5 907 Objekte: 302 Stadthäuser (**108 `Intact`, 116 `Damaged` [38,4 %], 78 `Ruin` [25,8 %]**), Kirche mit Denkmalplatz, Herrenhaus (`env_villa`), NE/SW-Fabrikviertel mit Schornstein, Brunnenpark, 38 Feldbefestigungen (Stadtrand-Grabenlinien, Draht, Rundbunker, Panzersperren), 762 Trichter; Z-förmiger tiefer Fluss mit 3 `stone_long`-Hauptbrücken + 6 Seitenarmbrücken (4 Stein, 2 Holz), 0 Furten; 4 Starts, 11 Versorgungspunkte.
- **Prüfungen & Tests:**
  - `map-check rubble_town`: 0 Fehler, 0 Warnungen (`0x2b1f8f61e6f275aa`).
  - `map-reach rubble_town`: 95,4 % Fahrzeuge (**100,0 % einzige Komponente**), exakte metergenaue Punktsymmetrie (`supply_center` 1 597 / 1 418 m).
  - `stuck-audit --map=rubble_town`: 140 Befehle, 448 Einheiten, **446 angekommen (0,7 % auf dem Brücken-Spawn `supply_center`)**.
  - `path-bench rubble_town`: 758 Anfragen (724 gefunden, 0 fehlgeschlagen), Planungs-Ticks Mittel **5,21 ms** (p99 `6,52 ms`), `map-info`: 1,39 MB, 7,21 MB RAM.
  - Tests `rubble_town_is_point_symmetric` (0 asymmetrische Wegzellen), `rubble_town_bridges_and_damage` (alle 9 Einzelbrücken-Sprengproben bestanden; ohne 3 Hauptbrücken Nord/Süd getrennt → 0 Furten; Schadensquote 38,4 % `Damaged` / 25,8 % `Ruin` geprüft), `map_sight::rubble_town_ranges` (Lager `1 769 m`, 0/30 Divisionswaffen; Mörser vom Stadtrand erreichen die Hauptbrücken `591–666 m`).
  - KI-Turnier (64 Spiele, 30 min, Seitentausch): 1v1 `us` 40/50 %, 1v1 `su` 45/55 % (kombiniert 1v1 **44,7/55,3 %**), 2v2 `us` 16/83 %, 2v2 `su` 33/58 % (trotz 0 asymmetrischer Wegzellen bekannter KI-Slot-Effekt wie `clock_tower`).
  - Übersetzung `MAP_RUBBLE_TOWN*` in `godot/locale/menu.csv`, Einträge in `docs/MAPS.md`, `docs/AI.md`, `docs/PERFORMANCE.md`, `docs/SOURCES.md`; Golden Hashes unverändert.
- **Offen:** eigene Modelle für Herrenhaus/Denkmal/Bootsstege, KI-Brückenkopf-Koordination im 2v2, gefensterte Godot-Screenshots / FPS-Messung.
