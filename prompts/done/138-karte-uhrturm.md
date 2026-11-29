# Prompt 138 – Karte nach Bildvorlage: Uhrturm (Großstadt am Flussknie, 2 gegen 2)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Die Prompts
> 134 (Großstadthäuser, `[[city_block]]`) und 137 (Uhrturm, Ratsbau, Stadtpalast,
> Bahnhofshalle, Kraftwerk, Riesenrad, Backsteinblöcke, Fallregel) sind erledigt
> (`prompts/done/134-*`, `prompts/done/137-*`). Empfohlen nach 115 (lange
> Brücken). Lies zuerst `CLAUDE.md`, dann diese Prompts und
> `prompts/done/088-karten-nach-bildvorlagen.md` ganz, in `docs/MAPS.md` „Maps from
> picture sketches (prompt 088)“ ganz (besonders `[[river]]`, `[[crossing]]`,
> `[[road]]`, `[[ring_road]]`, `[[square]]`, `[[wood]]`, `[[rail]]`,
> `[[city_block]]` und die Zusammenstellungen aus 137), „Bridges“ und die
> Punktsymmetrie von `city_large`; `river_city` als Muster
> (`data/map_sketches/river_city.toml`); in `docs/ARCHITECTURE.md` Sicht,
> Wegfindung, „Destruction“; `data/scale.toml` (`[range]`),
> `crates/cli/src/gen_sketch.rs`, `docs/AI.md`, `docs/PERFORMANCE.md`. Ist Prompt
> 136 (Karte Eisenturm) erledigt, auch dessen Ergebnis: gleiche Bauweise, dort
> gefundene Lösungen (Boulevards, Kaimauern, Blockdichte, Bildrate) übernehmen.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/uhrturm/uhrturm.webp`. Genau ansehen. Ein mit KI erzeugtes
> Stadtbild, das an eine nordeuropäische Hauptstadt erinnert, aber nicht
> lagegetreu ist. Der Maßstabsbalken ist unstimmig und wird ignoriert. Die Karte
> ist eine **frei erfundene Stadt** mit neutralem Namen; keine Ortsnamen in
> Karte, Markern, Menüs.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Stadtkarte `clock_tower` (im Spiel „Uhrturm“ / „Clock tower“) für **2 gegen
2** (Team West gegen Team Ost, auch 1 gegen 1): eine Backsteinstadt an einem
Fluss, der in zwei rechten Knien durch die Karte läuft, mit fünf Brücken,
Ringstraßen, runden Parks und Wahrzeichen auf beiden Ufern. Alle Bauten sind
zerstörbar; Uhrturm und Schornstein stürzen um und sperren Straßen.

Die Vorlage zeigt:

- einen **Fluss in Z-Form**: von Westen am Südrand entlang, dann im Knie nach
  Norden durch die Mitte, dann im zweiten Knie nach Osten am Nordrand entlang;
  Kaimauern, Uferstraßen, Anleger, vertäute Kähne;
- **fünf Brücken**: eine in der Mitte, je eine an den beiden Knien, je eine auf
  den Außenstrecken;
- am Westufer einen **Stadtpalast mit Vorplatz** in einem großen runden Park und
  am Kai einen **gotischen Bau mit Uhrturm**;
- am Ostufer ein **Riesenrad** am Kai, eine **Bahnhofshalle** mit Tonnendach und
  weiter nördlich ein **Kraftwerk mit Schornstein** am Wasser;
- **Backsteinblöcke** mit Innenhöfen und gebogene Häuserzeilen an Ringstraßen,
  kleine Kreisel, **runde Parks** mit Rondell (sieben davon mit Stern als Ziel);
  mehrere **Blöcke in Trümmern**;
- vier **Lager in Parkecken**.

Die Vorlage ist nur Vorbild für Anordnung und Wirkung.

## 2. Größe und Symmetrie

- **3,6 km × 2,4 km** (Seitenverhältnis der Vorlage), Biom `forest`, Wetter klar
  (bedeckt, falls es ein passendes Wetter gibt; sonst klar).
- **Keine Drehung nötig:** Der Fluss läuft schon achsparallel, alle Brücken
  liegen Nord-Süd oder West-Ost. Die schrägen Brücken an den Knien der Vorlage
  werden auf die geraden Strecken neben den Knien gelegt.
- **Punktsymmetrisch** um die Kartenmitte, (x, y) → (−x, −y), für Fluss,
  Brücken, Straßennetz, Parks, Blöcke, Starts und Ziele. **Ausnahme sind die
  Wahrzeichen:** Der Westen hat Palast, Ratsbau und Uhrturm, der Osten
  Riesenrad, Bahnhof und Kraftwerk mit Schornstein. Sie stehen an gespiegelten
  Plätzen mit ähnlicher Ausdehnung (Palastpark gegen Bahnhofsgelände, Uhrturm am
  Kai gegen Riesenrad am Kai; der Schornstein bekommt als Gegenstück einen
  Kirchturm im Westen). Ob das ausgeglichen ist, zeigt das Turnier mit
  vertauschten Seiten.

## 3. Aufbau

Richtwerte in Metern (x nach Osten, y nach Süden, Mitte 0/0). Die Session
übernimmt die Werte und glättet sie nach den Stufenbildern. Was nur für eine
Seite steht, gibt es unter (x, y) → (−x, −y) auch für die andere.

- **Fluss** als `[[river]]`, etwa 170 m breit: Westrand (−1800, 760) →
  (−950, 800) → (−500, 800) → Knie (−150, 650) → (0, 400) → Mitte (0, 0) →
  (0, −400) → Knie (150, −650) → (500, −800) → (950, −800) → Ostrand
  (1800, −760). Die Knie weit ausgerundet. **Kaimauern** auf beiden Ufern,
  dahinter Uferstraßen mit Baumreihen; Fahrzeuge kommen nur über Brücken hinüber.
- **Zwei Landmassen:** Das **Westland** ist alles westlich der Mittelstrecke und
  nördlich der Südweststrecke, dazu der **Nordstreifen** (etwa 300 m tief)
  nördlich der Nordoststrecke bis zum Ostrand. Das **Ostland** ist das
  Spiegelbild mit dem **Südstreifen**. Jede Seite hat damit einen schmalen
  Streifen, der hinter die Flanke des Gegners führt.
- **Fünf Brücken** (`[[crossing]]`): **Mittelbrücke** West-Ost bei (0, 0);
  Nord-Süd bei (450, −800) und (950, −800), sie verbinden den Nordstreifen mit
  dem Ostland; gespiegelt (−450, 800) und (−950, 800). Mit Prompt 115 lange
  Brücken über die volle Breite, sonst verengt der Generator das Wasser an den
  Brücken wie bisher (als Entscheidung festhalten). Brücken sind sprengbar.
- **Westland, Wahrzeichen:**
  - **Palastpark**, rund, etwa 750 m Durchmesser, um (−1000, −300): Wege im
    Stern, Rasen, Baumgruppen, zwei Teiche; darin der **Stadtpalast** bei
    (−1150, −260) mit Vorplatz nach Osten;
  - **Ratsbau mit Uhrturm** am Kai der Mittelstrecke, Linie von (−330, 30) bis
    (−330, 230), Uhrturm am Nordende bei (−330, 20), davor ein Grünplatz bis
    x −600 (der „Ratsgarten“);
  - ein **Kirchturm** (vorhandene Kirche) als Gegenstück zum Schornstein bei
    (−1050, 600).
- **Ostland, Wahrzeichen:**
  - **Riesenrad** am Kai bei (260, −400), darunter ein kleiner Park bis
    (200, −150);
  - **Bahnhof**: Halle aus vier bis fünf Stücken, Längsachse Südwest–Nordost
    bzw. achsparallel (einfachste Lösung), um (520, −300), Kopfbau zur
    Mittelbrücke hin, **Gleise** (`[[rail]]`) aus der offenen Stirnseite nach
    Osten bis zum Kartenrand, mit Bahnübergängen an den Boulevards und einem
    Streifen Bahngelände (Schuppen, Lagerplatz);
  - **Kraftwerk mit Schornstein** am Südufer der Nordoststrecke um
    (1050, −620), mit Kohlenhof und Anleger.
- **Runde Parks** (Rondell mit Brunnen oder Pavillon, Ringweg, Bäume; je etwa
  250–300 m Durchmesser): bei (−430, −850) und (430, 850); bei (820, 150) und
  (−820, −150) (der westliche liegt im Rand des Palastparks). Baumreihen an
  allen Boulevards.
- **Stadtviertel:** der Rest aus `[[city_block]]` mit der Fassadenfamilie
  **Backstein** (137), etwa 110–130 Blöcke von 70–150 m Kantenlänge, vier bis
  fünf Geschosse:
  - **Ringstraßen** um Palastpark und runde Parks, daran gebogene Häuserzeilen;
  - **Boulevards** (etwa 25–30 m breit): von jedem Start zur Mittelbrücke und zu
    den äußeren Brücken, die Uferstraßen, ein großer Bogen von Brücke zu Brücke
    durch jedes Land; kleine **Kreisel** an ihren Kreuzungen;
  - dazwischen Nebenstraßen (12–15 m) in leicht gebogenen Rastern, wie in der
    Vorlage: kaum eine Straße ist ganz gerade;
  - Nordstreifen und Südstreifen: eine Zeile Blöcke zwischen Uferstraße und
    Kartenrand, dazwischen Lagerhäuser und Anleger.
- **Trümmer:** etwa jeder zehnte Block ganz oder zur Hälfte als Ruine bzw.
  beschädigt (Schalter aus 134), punktsymmetrisch verteilt, in Gruppen von zwei
  bis drei wie in der Vorlage (Bombenschneisen).
- **Parkecken:** alle vier Ecken sind baumbestandene Parks (etwa 300 m × 250 m,
  ohne Häuser); in zweien liegen Starts, zwei sind Ziele.

## 4. Spiel

- **Starts** (60 m eben und frei): Team West (−1550, −950) in der Nordwestecke
  und (−1550, 250) am Westrand (kleiner Park); Team Ost gespiegelt (1550, 950)
  und (1550, −250). **Abweichung von der Vorlage:** Dort liegen Lager in allen
  vier Ecken. Die Ecken Nordost und Südwest liegen aber auf dem Nord- bzw.
  Südstreifen, nur 300 m vom gegnerischen Ufer; ein Start dort wäre vom ersten
  Tick an unter Feuer. Sie werden Ziele. Spielerzuordnung wie bei den anderen
  Skizzenkarten (Team 0 West: Spieler 0, 2; Team 1 Ost: 1, 3). 1 gegen 1 nutzt
  den ersten Start jedes Teams.
- **Versorgungspunkte** (elf): Mittelbrücke (0, 0), umkämpft; Ratsgarten
  (−530, 150) und Bahnhofsplatz (530, −150); Palastpark (−820, −285) und Park
  Ost (820, 285); Rundparks (−430, −850) und (430, 850); Kraftwerk (1030, −650)
  und Kirchplatz (−1030, 650); Parkecken Nordost (1500, −1000) und Südwest
  (−1500, 1000).
- **Die Streifen:** Der Nordstreifen gehört zum Westland und endet in der
  Parkecke Nordost, zwei Brücken führen von ihm ins Ostland nahe dem zweiten
  Start des Ostens. Wer den Streifen hält, bedroht die Flanke; wer ihn verliert,
  hat den Gegner im Rücken. Gespiegelt für den Süden.
- **Stürzende Türme:** Uhrturm (am Kai neben der Mittelbrücke) und Schornstein
  (am Wasser) können mit ihrem Trümmerband Uferstraße oder Brückenzufahrt
  sperren. Die Wege so legen, dass danach kein Start und kein Ziel abgeschnitten
  ist (Test mit Fall in jede Richtung).
- **Reichweiten** (indirekt 1/8): Tabelle in `docs/MAPS.md` wie in Prompt 123.
  Ziel: aus den Startparks die eigenen Brückenköpfe, nicht die gegnerischen
  Starts; vom Nordstreifen aus das gegnerische Kraftwerk und der Bahnhof.

## 5. Stufen

**Stufe 1 – Skizze:** `data/map_sketches/clock_tower.toml` nach Abschnitt 2 bis
4, erzeugt mit `just gen-sketch clock_tower`. Zuerst Fluss, Brücken, Parks,
Boulevards und Wahrzeichen; dann die Blöcke. Bestehende Skizzenkarten müssen Bit
für Bit gleich bleiben.

**Stufe 2 – Prüfen:**

- `just map-check clock_tower`, `just map-reach clock_tower`: alle Starts und
  Ziele für Fahrzeuge erreichbar, keine zugebauten Straßen, keine Blöcke im
  Wasser oder auf Straßen; die Streifen vom eigenen Land aus ohne Brücke
  erreichbar.
- **Symmetrietest:** unter Punktspiegelung gleiche Höhen, Gelände, Wege und
  Objekte; die Wahrzeichen sind als Ausnahme benannt.
- **Sichtprüfung:** Sichtfeld-Bilder von der Mittelbrücke, vom Ratsgarten, vom
  Bahnhofsplatz, aus dem Palastpark, vom Nordstreifen über den Fluss und aus
  einer Nebenstraße.
- **Zerstörungsprobe:** Lauf mit schwerem Beschuss eines Viertels, des Uhrturms
  und des Schornsteins; Wege und Sicht stimmen danach, die Wegsuche bleibt im
  Zeitbudget.
- **Bildrate und Wegsuche** in jeder Ansicht (`docs/PERFORMANCE.md`), auch über
  dem dichtesten Viertel. Reicht das Budget nicht: Blöcke vergrößern,
  Randviertel durch Parks und Bahngelände ersetzen oder die Karte auf
  3,0 km × 2,0 km verkleinern; als Entscheidung festhalten.
- **KI-Turnier** 2 gegen 2 und 1 gegen 1, **auch mit vertauschten Seiten**,
  Ergebnis in `docs/AI.md`: Kommt die KI durch die gebogenen Straßen und über die
  Brücken, nutzt oder sichert sie die Streifen, ist eine Seite durch ihre
  Wahrzeichen im Vorteil (Ziel: höchstens 60 % für eine Seite)? Probleme als
  offene Punkte; die KI nicht umbauen.

**Stufe 3 – Abschluss:** Menüname und Übersetzung, Eintrag in der Tabelle der
Skizzenkarten in `docs/MAPS.md` mit der Reichweitentabelle, Test wie bei den
anderen Skizzenkarten (zweimal erzeugt, gleiche Dateien). `just check`,
`just selftest`. Der Golden Hash ändert sich nicht (neue Karte; die Regeln kamen
mit 134 und 137); wenn doch, Ursache finden.

## 6. Nicht Teil dieses Prompts

- Kähne, Anlegerkräne, Laternen, Doppeldeckerbusse, Züge (Kulisse, offene
  Punkte).
- Regen und Nebel als Wetter, Nacht, Verdunkelung.
- Eine Mission oder ein geschichtliches Szenario; die Karte ist freies Gefecht.
- Eine lagegetreue Karte nach Geodaten (Muster Prompt 127), Boote (Prompt 119).

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | 3,6 × 2,4 km, nicht verkleinert; etwa 175 Blöcke (100–190 m) statt 110–130 | Bildrate in jeder Ansicht im Budget (hoch 79–111 FPS, über den Blöcken 93–99, mittel 119); die Kamera sieht nie mehr als einige Dutzend Blöcke. |
| 2 | Wetter `overcast` | Ein bedecktes Wetter gibt es (Sicht 90 %, Boden fest). |
| 3 | Fluss 170 m, Kaimauern, Knie als Kreisbögen mit 400 m Radius; Promenade 24 m (statt 14 m wie in 136) mit Baumreihe, Uferstraße 16 m | Die Rampen der Brücken schnitten eine schmalere Promenade samt Uferstraße durch; die Blöcke am Brückenkopf hingen dann am Ufer und wurden keine Blöcke. |
| 4 | Fünf lange Steinbrücken (`stone_long`, neun Bögen, Deck 1,5 m über dem Kai), Wasser nicht verengt; die Nord-Süd-Brücken auf x = 449 / 949 (und Bild −447 / −947) | Prompt 115 ist erledigt; 449 ist die Pfadzellenlinie neben 450 auf der geraden Strecke hinter dem Knie. |
| 5 | Ausnahmen von der Symmetrie als drei Paare `[[unmirrored]]` an gespiegelten Plätzen: Ratsbau mit Uhrturm, Kaipark und Ratsgarten (West) gegen Riesenradpark, zwei Blöcke und Bahnhof mit Bahnhofsplatz (Ost); Kraftwerk (Ost) gegen Kirche mit Kirchplatz (West); Palast mit Vorplatz (West) gegen einen Kuppelpavillon im Ostpark | Die Ziele Ratsgarten/Bahnhofsplatz, Kraftwerk/Kirchplatz und Palastpark/Park Ost sind im Prompt Bildpaare; so stehen die Wahrzeichen an gespiegelten Plätzen. Der Palastpark selbst ist ein Park und deshalb gespiegelt (der „Park Ost“ ist sein Bild). |
| 6 | Ratsbau auf der Linie x = −312 (Prompt −330), Front zum Fluss, davor ein Kaipark bis zur Uferstraße, Uhrturm am Nordende (−318, 34) 15 m neben dem Achsboulevard; Ratsgarten dahinter (x −340 … −596) | Wie in der Vorlage liegt der Bau hinter einem Grünstreifen am Kai; so sperrt der fallende Turm die Brückenzufahrt (Achse), nicht den Kai. |
| 7 | Riesenrad am Kai (200, −250) statt (260, −400), Radebene längs des Flusses | „Am Kai“ und Gegenstück zum Uhrturm; bei (260, −400) läge es im Knie hinter der Uferstraße. |
| 8 | Bahnhof achsparallel mit Kopfbau nach Süden (Front (520, −200)), Halle aus vier Stücken nach Norden, Bahnhofsplatz vor dem Kopfbau mit dem Versorgungspunkt (532, −148); Gleise aus der offenen Stirnseite nach Norden, dann nach Osten auf zwei Linien bis zum Kartenrand | Einfachste Lösung; „Kopfbau zur Mittelbrücke hin“ und Platz an der Stelle des Ziels. |
| 9 | Die Gleise nur in der Nordhälfte; ihr Bild läuft im Westen vom Rand bis an die Westzone und endet an einem Güterbahnhof (zwei Lagerhäuser, Rampe, Lager) | Außerhalb der Ausnahmeflächen spiegelt der Generator alles; ein Gleis ins Leere wäre schlechter als ein Güterbahnhof. |
| 10 | Kraftwerk bei (1 110, −634) (Prompt (1 050, −620)), Schornstein am Westende zur äußeren Brücke, Kohlenhof südlich, ein Anleger; Versorgungspunkt Kraftwerk (1 030, −590), Kirchplatz (−1 028, 592) | Bei −620 stand der Block auf der (wegen der breiteren Promenade weiter landeinwärts liegenden) Uferstraße und wurde ausgelassen; der Prompt-Punkt (1 030, −650) läge im Schornstein. |
| 11 | Ringblöcke um Palastpark, Park Ost und die Rundparks als eigene `[[city_block]]` mit `curves = true` zwischen Ringstraße, Radialstraßen und äußerer Ringstraße; Höfe leer (`court = false`) | `[[city_quarter]]` findet nur konvexe Blöcke (keine Innenbögen); bei Ringsegmenten setzte der Hof seine Hinterhäuser in den Park. |
| 12 | Nebenstraßen als je Viertel anders gedrehte gerade Raster und Radialen vom Knie, Krümmung nur an Ringen und Boulevards | `[[city_quarter]]` braucht konvexe Blöcke; gekrümmte Nebenstraßen hätten die hohlen Seiten leer gelassen. |
| 13 | Vier kleine Kreisel (Platz mit Säule) statt an jeder Kreuzung: wo der große Bogen den Nordboulevard trifft und an der äußeren Nordostbrücke, je mit Bild | Ein Kreisel braucht Straßen, die am Pflaster enden; Kreuzungen auf der Spiegelachse können kein Denkmal tragen (Objekte auf der Achse fallen weg). |
| 14 | Trümmer: elf Blöcke je Hälfte ganz oder halb in Ruinen, in Gruppen (Knieviertel, Westband, Nordstreifen, Rundpark, Parkringe), sonst 5 % beschädigt, 1,5 % Ruinen | Etwa jeder achte Block, wie in der Vorlage in Schneisen. |
| 15 | Nordstreifen: eine Blockzeile zwischen Uferstraße und Nordboulevard, eine zwischen Boulevard und Randstraße; Kai-Lagerhäuser auf der Promenade, vier Anleger | Der Streifen ist 315 m tief; eine einzige Zeile wäre 250 m tief geworden. |
| 16 | Reichweiten: aus der Eckpark-Ecke erreicht nur die Hummel den eigenen Mittelbrückenkopf (1 463 m), vom Randstart jede Feldhaubitze die eigenen Südbrücken (757 / 1 194 m); kein Start erreicht einen gegnerischen | Die Starts liegen nach dem Prompt in der Ecke 1,7 km vom nächsten Brückenkopf; als Tabelle in `docs/MAPS.md` festgehalten, Karte nicht verzerrt. |
| 17 | `objects_bench.gd` (Blockgefecht) kennt jetzt auch die Backsteinhäuser | Sonst fand `just block-fight` auf einer reinen Backsteinkarte kein Haus. |
| 18 | KI-Turnier (Seiten wechseln jedes Spiel): 1v1 normal 54 % West, 2v2 47 % West, 1v1 schwer 35 % West (17 entschiedene Spiele); Karte nicht geändert | 1v1 normal und 2v2 im Ziel (höchstens 60 %). Der Ostvorteil bei schwer gleicht dem aus 136, der dort auf einer ganz symmetrischen Variante noch größer war: er kommt nicht von den Wahrzeichen. |
| 19 | Stuck-Audit 351 von 352: ein Tiger der schweren Gruppe gibt am Südkopf der Brücke x = 449 auf (Gegenverkehr auf der einspurigen Brücke), als offener Punkt | Ein höheres oder niedrigeres Deck und eine breitere Zufahrt änderten nichts (1,0 m: drei Aufgaben); der zweite Tiger kommt hinüber. |

## Ergebnis (29.11.2026)

- Karte `clock_tower` („Uhrturm“), Skizze `data/map_sketches/clock_tower.toml` (geschrieben von einem Entwurfsskript der Session, wie jede Skizze von Hand änderbar), Commit „Clock tower map …“; kein Generator-Umbau, nur die Tabellen aus 134–137.
- Tests in `crates/mapgen/src/gen_sketch/tests.rs` (`clock_tower_is_point_symmetric`, `clock_tower_strips_without_bridges`, `clock_tower_ways_after_the_towers_fall`) und `crates/cli/src/map_sight.rs` (`clock_tower_bridges_and_ranges`); Karte im Zweimal-Test. `just check`, `just selftest` grün; Golden Hash unverändert.
- Bilder: `build/clock_tower/stage1/` und `build/clock_tower/final/` (`compare_top.png`, `compare_oblique.png`, `sheet_*.png`), Sicht `build/clock_tower/sight/sight_sheet.png`, Uhrturm fällt `build/clock_tower/tower_fight_sheet.png`, Schornstein `build/clock_tower/chimney_fight_sheet.png`, Blockgefecht `build/clock_tower/block_fight_sheet.png`.
- Bildrate, Wegsuche: docs/PERFORMANCE.md; KI-Turnier: docs/AI.md; Reichweiten und Aufbau: docs/MAPS.md.
- Offen: KI nutzt die Streifen nicht als Flanke und besetzt keine Häuser; 1v1-schwer-Ostvorteil (wie 136, außerhalb der Karte); ein Tiger bleibt im Stuck-Audit am Südkopf der Brücke x = 449 (Gegenverkehr auf einspuriger Brücke); `map-reach`/`map-sight` kennen keine Schadensstufen; Sicht in Nebenstraßen hängt am 2-m-Versatz des Sichtgitters; Ringblöcke ohne Hof; Kähne, Kräne, Laternen, Züge (Kulisse).
