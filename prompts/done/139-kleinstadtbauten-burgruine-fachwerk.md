# Prompt 139 – Kleinstadtbauten im Mittelgebirge: Burgruine, Fachwerkhäuser, Villen, Kurhaus, Aussichtsturm (zerstörbar)

> In einer frischen Session im Repo-Ordner ausführen. Lies zuerst `CLAUDE.md`, dann
> `prompts/done/020-zerstoerung.md`, `prompts/done/078-hochhaeuser.md` (Zustände
> `Intact` / `Damaged` / `Ruin`, Regeln für Gebäude) und den Prompt, der die
> Stadthäuser brachte (`env_house_town`, in `docs/ASSETS.md` „Town and winter
> buildings“, Prompt 041); in `docs/ASSETS.md` Gebäude, Baukasten
> (`kit/buildings.py`, Generator `house`), Budgets; in `docs/ARCHITECTURE.md`
> „Destruction“, Sicht, Wegfindung, Besetzen; `data/destruction.toml`,
> `data/objects.toml`, `docs/SOURCES.md`, `docs/PERFORMANCE.md`; in
> `docs/MAPS.md` die Skizzen-Tabellen (`[[town]]`, `[[village]]`, `[[row]]`,
> `[[building]]`). Sind die Prompts 127 (Burgfelsen: vereinfachte Burg aus
> mehreren Objekten), 134 (Zusammenstellungen im Generator, vorab zerstörte
> Häuser) oder 137 (Fallregel für hohe Bauten) erledigt, auch deren Ergebnis;
> Bauteile und Regeln wiederverwenden statt neu bauen.
>
> **Vorlage** (nicht im Repo, nur lesen):
> `docs/.vorlagen/taunusfieber/taunusfieber.webp`, ein mit KI erzeugtes Bild
> einer Kleinstadt im Mittelgebirge. Hier zählen nur die **Bauten**: eine große
> Burgruine auf einem Felshügel, ein dichter Altstadtkern mit roten und grauen
> Dächern, lockere Viertel aus Einzelhäusern mit Gärten, ein Turm auf dem
> höchsten Berg. Die Karte baut Prompt 140.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Die Bauten einer **deutschen Kleinstadt und Kurstadt im Mittelgebirge um 1944**,
als zerstörbare Kartenobjekte: eine Burgruine aus Teilen, Fachwerkhäuser für den
Altstadtkern, Villen für die Hangviertel, ein Kurhaus und ein steinerner
Aussichtsturm. Vorbilder sind **Bautypen**, keine bestimmten Gebäude; Maße als
Bautyp mit Quelle nach `docs/SOURCES.md`, nichts aus anderen Spielen.

## 2. Bauten

- **Burgruine** aus Teilen (alle aus Bruchstein, oben ausgebrochen, bewachsen):
  - `env_ruin_wall`: Ringmauer-Stück, etwa 20 m lang, 2 m dick, 6–9 m hoch, mit
    Breschen in zwei Varianten;
  - `env_ruin_bastion`: Rundbastion bzw. Rondell, etwa 18 m Durchmesser, 10 m
    hoch, oben offen (Stellung für Infanterie und ein leichtes Geschütz);
  - `env_ruin_keep`: Bergfried, rund oder quadratisch, etwa 10 m breit, 25–30 m
    hoch, ohne Dach;
  - `env_ruin_palas`: Palas als leere Hülle, drei Geschosse hohe Außenmauern
    mit Fensterhöhlen, ohne Dach und Decken, innen begehbar;
  - `env_ruin_gate`: Torbau mit Durchfahrt (für Fahrzeuge bis zu einer Breite,
    die die Session nach der Wegfindung festlegt).
  Ist die Burg aus Prompt 127 schon gebaut, deren Teile verwenden und nur die
  Ruinenvarianten ergänzen.
- **Fachwerkhaus** `env_house_timber` und **Fachwerk-Eckhaus**
  `env_house_timber_corner`: zwei bis drei Geschosse, Erdgeschoss aus Stein,
  darüber Fachwerk mit hellen Gefachen, steiles Dach mit Schiefer oder roten
  Ziegeln, Giebel oder Traufe zur Straße, in Zeilen aufreihbar; zwei bis drei
  Varianten (Farbe des Holzes, Vorkragung, Laden im Erdgeschoss). Fachwerk als
  Textur, nicht als Geometrie.
- **Villa** `env_villa`: frei stehendes Wohnhaus der Zeit um 1900, zwei
  Geschosse plus ausgebautes Dach, Erker oder Turmerker, Veranda, Schieferdach;
  zwei Varianten (Putz hell, Backstein). Dazu vorhandene Mauern, Zäune und
  Hecken als Gartengrenze.
- **Kurhaus** `env_spa_house`: langer, zwei- bis dreigeschossiger Bau mit
  Mittelteil und zwei Flügeln, Veranda bzw. Wandelgang zur Gartenseite, etwa
  70 m × 18 m; dient auch als Hotel, Sanatorium oder Schule (**ohne Rotes
  Kreuz**).
- **Aussichtsturm** `env_lookout_tower`: steinerner Turm mit Zinnenkranz oder
  Haube, um 25–30 m hoch, etwa 7 m breit, wie sie um 1900 auf vielen Gipfeln
  gebaut wurden. Die Vorlage zeigt einen rot-weißen Sendemast; den gab es 1944
  so nicht, er wird durch diesen Turm ersetzt.

Häuser, Villa, Kurhaus und Turm in `Intact`, `Damaged`, `Ruin` wie die
vorhandenen Häuser. Die Burgteile sind schon Ruinen: `Intact` ist der heutige
Zustand, `Damaged` mit frischen Breschen, `Ruin` ein Schuttwall. Dreiecke je Bau
im Budget der vorhandenen Häuser (`docs/ASSETS.md`).

## 3. Regeln (Simulation)

- Einträge in `data/objects.toml` und `data/destruction.toml` nach dem Muster der
  Häuser: Fachwerkhaus etwas schwächer als das Steinhaus und **brennt leicht**
  (Brandregel der Gebäude, höchste vorhandene Stufe), Villa wie das
  Backsteinhaus, Kurhaus wie ein großes Stadthaus.
- **Burgmauern sind zäh:** Ringmauer, Bastion, Bergfried mit sehr vielen
  Trefferpunkten (Richtgröße: ein Mauerstück wie eine Kirche, Bergfried das
  Doppelte); kleine Kaliber tun nichts (Schwelle wie bei Bunkern prüfen und die
  einfachste Regel wählen). Eine Bresche öffnet einen Weg für Infanterie, ein
  Schuttwall bleibt für Fahrzeuge gesperrt.
- **Besetzbar:** Palas-Hülle, Bastion (offen, Deckung wie eine Sandsackstellung
  mit Höhe), Kurhaus, Häuser, Villa. Nicht besetzbar: Bergfried, Aussichtsturm
  (Beobachter auf Türmen sind ein offener Punkt). Mauern geben Deckung und
  sperren Sicht und Weg.
- **Bergfried und Aussichtsturm stürzen um**, wenn Prompt 137 bzw. 135 die
  Fallregel gebracht hat (nur in die Tabelle eintragen); sonst werden sie zur
  Ruine an Ort und Stelle wie der Kirchturm.
- **Der Golden Hash ändert sich** (neue Einträge in den Regeltabellen); gewollter
  Regelzuwachs: Ursache prüfen, Hash neu setzen, im Commit nennen. Vergleichslauf
  auf einer Karte ohne die neuen Bauten zeigt gleiche Ergebnisse wie vorher.

## 4. Zusammenstellungen im Skizzen-Generator

In `docs/MAPS.md` beschreiben; bestehende Skizzenkarten bleiben Bit für Bit
gleich.

- **`[[castle_ruin]]`**: Umriss der Ringmauer als Polygon, daraus Mauerstücke
  mit Breschen, Bastionen an den Ecken, Torbau an einer benannten Kante,
  Bergfried und Palas an benannten Punkten, Hof mit Gras und Schutt. Oder als
  `[[building]]`-Listen, wenn das einfacher ist.
- **Altstadt:** `[[town]]` bzw. `[[row]]` mit Fachwerkhäusern als wählbarer
  Hausfamilie (Zeilen ohne Lücken, enge Gassen).
- **Villenviertel:** ein Schalter oder eine Tabelle, die an einer Straße
  Grundstücke von etwa 25 m × 40 m abteilt und je ein Haus mit Garten, Zaun oder
  Hecke und ein bis zwei Bäumen setzt (die Vorlage besteht zu drei Vierteln
  daraus).

## 5. Stufen

**Stufe 1 – Modelle:** alle Bauten `Intact`; eine Ansichtskarte `spa_town_test`
(etwa 800 m × 600 m: Burgruine auf einer Kuppe, eine Altstadtgasse mit Platz und
Kirche, ein Villenhang, Kurhaus mit Garten, Aussichtsturm); Bilder neben der
Vorlage.

**Stufe 2 – Zustände, Regeln, Generator:** Abschnitt 3 und 4; Tests: Bresche
öffnet Weg für Infanterie, Schuttwall sperrt Fahrzeuge, Fachwerk brennt,
Besetzen von Palas und Bastion, Durchfahrt durch den Torbau, zweimal gleicher
Lauf ergibt gleichen Hash.

**Stufe 3 – Abschluss:** Bildrate über `spa_town_test` und hochgerechnet auf
eine Stadt von 700–900 Häusern (Prompt 140) in jeder Ansicht
(`docs/PERFORMANCE.md`), Gefechtsreihe als Bilder (Sturm auf die Burgruine),
Vorschaubilder für jedes neue Modell (`just thumbnails --only=…`),
`just units-web-sync`, `just catalog-doc`, `docs/ASSETS.md`, `docs/MAPS.md`,
`docs/ARCHITECTURE.md`, `docs/SOURCES.md`. `just check`, `just selftest`.

## 6. Nicht Teil dieses Prompts

- Die Karte (Prompt 140).
- Eine bestimmte Burg lagegetreu; unterirdische Gänge, Kasematten, Keller.
- Sendemast, Sportplatz, Gewerbehallen und Kreisverkehre der Vorlage (nach 1945).
- Innenräume über das sichtbare Innere der Ruinen hinaus.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung |
|---|---|
| Burg aus Prompt 127 | nicht wiederverwendet: deren Teile sind eine intakte Burg (Zinnen, Schieferdächer, Torhaus mit Dach); die Ruine braucht gebrochene Kronen, Breschen, offene Hüllen. Neues Modul `kit/spa_town.py` mit den Hilfen des Baukastens (`House.wall` mit Fensterhöhlen „hole“, `_cut`, `_band` des Uhrturms) |
| Mauerwerk der Ruine | Slot `Rock` (gewachsener Fels aus 074: Risse, Streifen, Moos auf Simsen) statt Feldstein: Feldstein sah im ersten Bild wie frischer Beton aus. Bewuchs: Büsche (zwei gekreuzte Laubkarten) auf den Kronen; flache Efeu-Karten an den Wänden wirkten wie grüne Scheiben und wurden gestrichen |
| Ringmauer und Breschen | ein Stück 20 m lang, 2 m dick auf 3 m breitem Anlauf, Krone 5,8–8 m. „Breschen in zwei Varianten“ als Modellvarianten `Breach` (alte Bresche bis auf den Schuttkegel in der Mitte) und `BreachSide` (am +Y-Ende abgebrochen, dazu eine Kerbe); sie sperren nur Fahrzeuge (`objects.toml` je Variante, ein Kasten hat kein Loch: Infanterie kommt über das ganze Stück) |
| Regel „Bresche öffnet Weg“ | neues Feld `damaged_blocks` einer Zerstörungsklasse: eine beschädigte Mauer (frische Bresche) lässt Infanterie durch, Fahrzeuge nicht; der Stufenwechsel aktualisiert das Wegenetz wie eine Zerstörung. Zerstört ist sie ein Schuttwall (`ruin_blocks = "large"`, 30 % Höhe). Klassen ohne das Feld hashen wie vorher |
| Kleine Kaliber | einfachste Regel: `min_caliber_mm = 75` der Klasse (aus 135) für Ringmauer, Bastion, Torbau, Bergfried. Bunker haben keine Trefferpunkte (sie sind nicht zerstörbar), ihre Regel passt hier nicht |
| Trefferpunkte | Mauerstück 6 000 (wie Kirche), Bastion und Torbau 9 000, Bergfried 12 000 (das Doppelte), Palas-Hülle 7 000 (wie der Burgbau aus 127), Fachwerkhäuser 3 000 (Steinhaus 3 500), Villen 3 500 (wie das Backstein-Treppengiebelhaus), Kurhaus 9 000 (wie das große Stadthaus), Aussichtsturm 5 000 |
| Brand | Fachwerkhäuser in der Klasse der Scheune (höchste Stufe der Gebäude: 30 % je Treffer, 50 % Übergreifen, brennen ganz nieder); Villen und Kurhaus in der Mauerwerksklasse (Mauern bleiben stehen); Burgteile brennen nicht. Getestet |
| Besetzen | Palas-Hülle 30 Mann (Aussetzung 12 / 30 %), Bastion 20 (20 / 30 %: Deckung wie eine Sandsackstellung, die 80 % abfängt), Fachwerkhäuser 8–16 (15 / 40 % wie das Bauernhaus), Villen 14, Kurhaus 60. Nicht: Bergfried, Torbau, Aussichtsturm. Ein leichtes Geschütz auf der Bastion geht nicht (Gebäude sperren Fahrzeuge; neue Regelart, offener Punkt) |
| Torbau-Durchfahrt | 10 m breit (zwei Türme 4 m, Füße wie die Bahnhofshalle aus 137): mit 8 m kamen Fahrzeuge nur längs der Rasterachsen durch (Test bei 30° scheiterte), mit 10 m bei 0°, 30° und 45°. Breiter als echte Burgtore, im Katalog vermerkt |
| Fallregel | aus 137 nur über die Tabelle: Bergfried Band 28 × 20 m, Aussichtsturm 27 × 15 m, Stumpf das unterste Viertel; Darstellung in `world/tall_tower.gd` ohne Kamera-Ausblendung (die Türme sind niedrig) |
| Fachwerk als Textur | Shader-Muster auf den Putzwänden (`[surface]` `timber`, `timber_from`, `timber_storey` → `env_surface_c`): Schwellen/Rähme an den Geschosslinien, Brust- und Sturzriegel, Ständer alle 1,2 m, je Feld (Zufall je Haus) Fußstrebe, Andreaskreuz oder Geschossstrebe; feste Balkenbreite mit pixelbreiter Kante, in der Ferne 38 % Holzton. Erdgeschoss aus Bruchstein über den neuen `house`-Parameter `ground_wall`, Vorkragung über `jetty` (bestehende Häuser bauen unverändert) |
| Fachwerk-Varianten | vier Katalog-Ids (die Zerstörung tauscht feste Variantennamen): `env_house_timber` (drei Geschosse, dunkles Holz, Ziegel), `_b` (schmal, Zwerchgiebel zur Straße, Vorkragung, Ochsenblut, Schiefer), `_c` (Laden, Vorkragung, braun, Ziegel), `_corner` (Walmdach, Laden, Fenster ringsum). Traufe zur Straße: der Giebel zur Straße kommt über den Zwerchgiebel, `house` kann den First nur längs Y |
| Villa, Kurhaus | Villa: Hauptkörper aus `house` (Walmdach Schiefer, Steingewände, Gesimse), runder Turmerker mit Helm, Veranda; Putz- und Backsteinvariante. Kurhaus 70 × 18 m: Mittelbau drei Geschosse, zwei Flügel zwei Geschosse (aus `house`, zu einer Variante zusammengeführt), Wandelgang mit Terrasse zur Gartenseite (-X), Tür zur Straße (+X); kein Rotes Kreuz, keine Schilder |
| Budgets | Häuser 3 000, Villen 4 500 (wie das Eckreihenhaus), Palas 5 000 (wie der Burgbau aus 127), Kurhaus 12 000 (doppeltes Stadthaus), Mauer 2 000, übrige Burgteile und Turm 3 000; gebaut 420–11 750 |
| Skizzen-Tabellen | `[[castle_ruin]]` (Polygon der Ringmauer, Bastion an jeder Ecke, Mauerstücke zu 20 m mit Anteil Breschen und Schaden, Torbau in der Mitte von `gate_edge`, Bergfried und Palas an Punkten längs der nächsten Kante, Büsche und Steine im Hof); `[[town]] terrace = true` (geschlossene Zeilen ohne Lücken, 1 m hinter der Straße, gedrehte Häuser an Knicken halten Abstand zueinander und zu vorher gesetzten Objekten); `[[villas]]` (Grundstücke 25 × 40 m an jeder Straße im Polygon, Villa 5 m hinter dem Zaun, Lattenzaun/Hecke/Gartenmauer gemischt mit Tor, ein bis zwei Bäume). Je eigener Zufallsstrom; alle anderen Skizzenkarten Bit für Bit gleich (geprüft) |
| Ansichtskarte | `spa_town_test` 800 × 600 m: Burgruine (fünf Bastionen) auf bewaldeter Kuppe im Westen, Altstadt mit Markt, Kirche und Fachwerkzeilen, Villenhang im Nordosten, Kurhaus im Park im Südosten, Aussichtsturm auf dem höchsten Gipfel im Nordwesten |
| Golden Hash | ändert sich nur durch die gewachsenen Regeltabellen: Demo Seed 42 vorher/nachher, jede Einheit an derselben Stelle mit denselben Trefferpunkten (`0xf67c…46c7` → `0x3707…df91`); `economy_golden_hash` `0x1d4f…e7f9` → `0x2e72…6ef7` |
| Einsturz in Stockwerken (197) | nicht für Burgteile, Villen und Kurhaus (`NO_STOREY_COLLAPSE` in `map_objects.gd`): ihre Wände sind nicht in Geschosse von etwa 3 m geschnitten, der Einsturz zog Flächen zwischen gefallenem und stehendem Band zu einem Fächer (im ersten Gefechtsbild gesehen); sie werden sofort zur Ruine wie eine Mauer. Fachwerkhäuser stürzen weiter geschossweise |
| Gefechtsreihe | `just block-fight <dir> spa_town_test`: der Kampf von 078/134 erkennt den Palas (`RUIN_IDS`, Marker `castle`): ein Trupp besetzt die Palas-Hülle, zwei Panzer fahren durch das Tor in den Hof und schießen sie zur Ruine, die übrigen Einheiten folgen in den Hof. Erster Versuch mit Panzern vor der Burg traf nur die Ringmauer (der Palas blieb nach 1 000 Schritten heil) |
| Bildrate | über der Altstadt 120 / 102 / 86 FPS (35 / 110 / 350 m, hoch), Wald, Dorf, Übersicht 76–120; hochgerechnet auf 700–900 Häuser 75–95 FPS wie `clock_tower` mit 2 395 Häusern; nichts zusammengefasst (`docs/PERFORMANCE.md`) |

## Ergebnis (29.11.2026)

- 13 Modelle mit Katalog (Bautyp-Quellen), Vorschaubildern und Einheitenseite: Burgruine `env_ruin_wall` (`Breach`, `BreachSide`), `_bastion`, `_keep`, `_palas`, `_gate`; Fachwerkhäuser `env_house_timber`, `_b`, `_c`, `_corner`; `env_villa`, `env_villa_brick`, `env_spa_house`, `env_lookout_tower`. Neues Modul `kit/spa_town.py`, `house` mit `ground_wall` und `jetty`, Fachwerk als Shader-Muster (`[surface] timber`).
- Regeln: Burgmauerwerk ab 7,5 cm, Ringmauer 6 000 / Bergfried 12 000, `damaged_blocks` (Bresche für Infanterie), Schuttwall sperrt Fahrzeuge, Torbau-Durchfahrt 10 m, Fachwerk brennt wie die Scheune, Besetzen von Palas und Bastion, Fallregel für Bergfried und Aussichtsturm. Golden Hash `0x3707…df91`, Wirtschaft `0x2e72…6ef7`.
- Skizzen: `[[castle_ruin]]`, `[[town]] terrace = true`, `[[villas]]`; Karte `spa_town_test`; alle anderen Skizzenkarten Bit für Bit gleich.
- Tests: `crates/sim/tests/spa_town.rs` (Bresche, Schuttwall, kleine Kaliber, Tor bei 0/30/45°, Brand, Besetzen, Fall und gleicher Hash), `spa_town_test_has_its_buildings`, Karte im Zweimal-Test.
- Bilder: Vorschaublätter `build/preview/<id>/`, Karte `build/spa_town_test/stage1/` und `final/` (`compare_*.png`), Sturm auf die Burgruine `build/spa_town_test/fight/`.
- Offen: leichtes Geschütz auf der Bastion (Gebäude sperren Fahrzeuge; neue Regelart), Beobachter auf Türmen, Torbau-Durchfahrt breiter als echte Burgtore, Fachwerk-Giebel nur über den Zwerchgiebel (`house` kann den First nur längs Y), die Einheitenseite zeigt das Fachwerk nicht (flache Slotfarben).
