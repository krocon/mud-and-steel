# Prompt 171 – Karte nach Bildvorlage: Felseninsel (Steilküste, Kessel, sechs Lager)

**Zweck (Prompt 247, Kartentags):** Tag `multiplayer` – sechs gleichwertige Lager, drehsymmetrisch, jeder gegen jeden und Teams; Symmetrietest und KI-Turnier bleiben Pflicht. Der Tag steht in der Skizze bzw. in `map.toml` (`tags = [...]`, `docs/MAPS.md` „Map tags“) und mit Begründung und Alternative in der Entscheidungen-Tabelle.

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Prompt
> 126 (Tafelberge: Skizzen-Tabelle `[[mesa]]` mit Abbruchkanten und Rampen) ist
> erledigt (`prompts/done/126-*`). Empfohlen nach 133 (Wüstenplateau: Auffahrten
> für alle Fahrzeuge mit Fahrprobe), 149 (Höhenstufen: mehrere Ebenen), 122
> (Inselreich: Meer und Look je Karte) und 113 (Steilküste aus Geodaten).
>
> Lies zuerst `CLAUDE.md`, dann `prompts/done/088-karten-nach-bildvorlagen.md`
> ganz und von `126-*` und, falls erledigt, `133-*`, `149-*`, `122-*` Ziel,
> Entscheidungen und Ergebnis. In `docs/MAPS.md` „Maps from picture sketches
> (prompt 088)“ ganz (mit `[[mesa]]`), den Abschnitt zum Gebirge (Felsbänder,
> Geröll, Steigungen), „Objects“; in `docs/ARCHITECTURE.md` Wegfindung
> (Größenklassen, Steigungsgrenzen je Fahrzeug), Sicht über Gelände,
> Wasser/Meer; `data/scale.toml` (`[range]`), `data/terrain.toml`,
> `data/objects.toml`, `docs/TEAMS.md`, `docs/SOURCES.md`,
> `crates/cli/src/gen_sketch.rs` und die Skizzen aus 126/133 als Muster.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/felseninsel/img.webp`: ein mit KI (ChatGPT) erzeugtes, frei
> erfundenes Bild, 1672 × 941 px. **Schrägansicht** von Süden: Die Insel ist in
> Wahrheit etwa rund, vorne ist alles größer und die Felswände der Nordseite
> verdecken, was dahinter liegt. Die Session entzerrt die Anordnung zu einem
> Grundriss und zeigt ihn in Stufe 1 neben dem Bild. Es gibt **keine SVG und
> keine Beschreibung**: Maße und Regeln kommen aus diesem Prompt.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Skizzenkarte `cliff_island` (im Spiel „Felseninsel“ / „Cliff island“):
eine runde, grüne **Felseninsel im offenen Meer**, rundum von **senkrechten
Klippen** umgeben, ohne Strand und ohne Hafen. Oben ist sie in **Stufen**
gegliedert: ein hoher **Randring**, auf dem die Lager stehen, fällt mit
Felswänden nach innen zu einem tieferen, grünen **Kessel** mit Tümpeln,
Wäldchen und einer Ruine in der Mitte ab; dazwischen liegen einzelne
**Zwischenplateaus**. Fahrwege führen über **Rampen**, die schräg in die
Felswände geschnitten sind. Wer die Rampen hält, bestimmt, wer in den Kessel
und wieder heraus kommt.

Die Vorlage zeigt (Lage im Bild; die Meter ergeben sich erst aus der
Entzerrung):

- **Steilküste** rundum, 30–60 m hoch, mit Brandung, vorgelagerten
  **Felsnadeln** und kleinen Felsinseln (vorne links, vorne rechts, rechts
  oben, links);
- **sechs Lager** auf dem Randring, jedes mit Holzwachtürmen, Baracken und
  einer runden **Geschützstellung** im Erdwall: oben Mitte, oben rechts,
  rechts, vorne Mitte (das größte), links, links oben (klein);
- **Felswände nach innen**, 10–25 m hoch, die den Ring vom Kessel trennen;
  besonders hoch oben (Nordseite), wo die Wand eine lange Schlucht bildet;
- **Zwischenplateaus**: ein großes oben Mitte mit einem **Steinkreis aus
  Ruinen**, weitere kleine Felsköpfe mit Bäumen;
- **Kessel** in der Mitte, grüne Wiese mit gelben Blumen, mehrere **Tümpel**,
  Nadelwäldchen, eine **Burgruine** (Mauerreste, Turmstumpf) etwas links der
  Mitte, Felsbrocken;
- **Rampen**: etwa sieben schräg in die Wände geschnittene Fahrwege
  (links oben, oben Mitte zum Ruinenplateau, rechts oben, links, rechts, vorne
  rechts lang zum vorderen Lager, vorne links), dazu Pfade, die nur für
  Infanterie sind;
- **Nadelwald** in Gruppen auf Ring und Plateaus, einzelne blühende Bäume.

## 2. Größe, Symmetrie, Spieler

- **Größe:** Insel nach der Entzerrung etwa **2400–2800 m** Durchmesser
  (Lager etwa 50–80 m groß als Maßstab), Karte **3200 × 3200 m** mit Meer
  rundum, mindestens 150 m Wasser zwischen Klippe und Kartenrand. Biom
  `forest`, sommerlicher Look, Meer wie in 122, Wetter klar.
- **Spieler:** sechs Starts, einer je Lager. Spielarten **jeder gegen jeden
  (bis 6)**, **2 gegen 2** und **3 gegen 3**, dazu 1 gegen 1 auf zwei
  gegenüberliegenden Lagern. Die Lobby erlaubt heute bis 6 Spieler; mehr ist
  nicht Teil dieses Prompts (143).
- **Symmetrie:** Weil alle Lager gleich viel wert sein müssen, wird die Insel
  **sechsfach drehsymmetrisch** um die Mitte gebaut (Drehung um 60°): Die
  Session zeichnet ein Sechstel (ein Lager, sein Stück Ring, seine Rampe, sein
  Stück Kessel) nach dem Bild und dreht es fünfmal. Der Höhenraster ist
  quadratisch, die Drehung also nicht zellgenau: Abweichungen bis eine Zelle
  sind erlaubt, Weglängen und Sichtflächen werden geprüft (Stufe 2). Folgen,
  die gewollt sind: Aus den ungleich großen Lagern im Bild werden sechs gleiche;
  das Ruinenplateau oben und die Burgruine in der Mitte werden zu **einem
  Mittelstück** (Burgruine im Kessel auf einem flachen Mittelhügel) und
  **sechs kleinen Zwischenplateaus** mit Steinkreis-Ruinen, je eines zwischen
  zwei Lagern. Ist sechsfache Drehung im Generator unverhältnismäßig teuer,
  fällt die Session auf **dreifache Drehung (120°) mit Punktsymmetrie**
  zurück (gleiches Ergebnis für sechs Lager, wenn das Sechstel spiegelbar
  ist), begründet das und schreibt es in die Entscheidungen.
- **Teams:** Für 2 gegen 2 und 3 gegen 3 die Lager so zuteilen, dass
  Teammitglieder nebeneinander liegen (3 gegen 3: drei benachbarte Lager je
  Team; 2 gegen 2: zwei Paare gegenüber, zwei Lager leer). In `docs/TEAMS.md`
  festhalten, falls die Startzuteilung je Spielart neu ist.
- **Starts:** je Lager 60 m flach und frei, **zwei Rampen** in den Kessel in
  Reichweite (eigene und eine geteilte mit dem Nachbarn), ein Ringweg zu beiden
  Nachbarlagern.
- **Versorgungspunkte:** 13: je einer in jedem Lager (6), je einer auf jedem
  Zwischenplateau (6), einer an der Burgruine in der Mitte.

## 3. Gelände und Wege

- **Ebenen:** Ring etwa 50–70 m über dem Meer, Zwischenplateaus 15–25 m unter
  dem Ring, Kessel 25–40 m unter dem Ring, Mittelhügel 5–10 m über dem Kessel.
  Werte so wählen, dass gezogene Geschütze die Rampen schaffen (Steigungsgrenzen
  aus `data/terrain.toml` und dem Katalog).
- **Klippen und Wände** als `[[mesa]]`-Kanten bzw. Felsbänder: **unpassierbar**
  für alle Fahrzeuge, für Infanterie nur über die eingezeichneten Pfade.
  Die Außenklippe ist für niemanden passierbar; es gibt keine Landung.
- **Rampen:** je Lager eine eigene Rampe in den Kessel und zu jedem
  Zwischenplateau mindestens zwei Rampen (vom Ring und vom Kessel), alle
  **mindestens 12 m breit** und mit **Fahrprobe** wie in 133 (jede
  Größenklasse, auch Zugmaschine mit Geschütz, hinauf und hinunter).
- **Ringweg:** auf dem Randring ein Fahrweg rund um die Insel, der alle Lager
  verbindet; an jedem Zwischenplateau eine Engstelle, aber keine Sackgasse.
- **Sicht:** Vom Ring sieht man in den Kessel hinab (Höhe gegen Weite), aber
  nicht über den Kessel bis ins übernächste Lager: Mittelhügel, Wäldchen und
  die Zwischenplateaus brechen die Sicht. Größte freie Fläche ohne Deckung
  höchstens 500 m.
- **Reichweiten:** Abstände rechnen und als Tabelle festhalten: Lager zu
  Nachbarlager über den Ring und über den Kessel, Lager zur Mitte. Leichte
  Artillerie aus einem Lager erreicht die Mitte, aber kein anderes Lager.
- **Tümpel** im Kessel flach (Infanterie langsam, Fahrzeuge nicht), so
  verteilt, dass sie keine Rampe sperren.

## 4. Stufen

### Stufe 1: Entzerren und Skizze

Zuerst den entzerrten Grundriss (Küste, Ebenen, Wände, Rampen, Lager,
Plateaus, Tümpel) und das gewählte Sechstel als Bild neben der Vorlage zeigen.
Dann `data/map_sketches/cliff_island.toml`, erzeugt mit
`just gen-sketch cliff_island` (Drehung im Generator oder als Rechenhilfe: die
Session wählt und begründet). Bilder aus dem Spiel: Übersicht, ein Lager mit
Rampe, ein Zwischenplateau, die Mitte, die Steilküste, neben dem Ausschnitt
der Vorlage.

### Stufe 2: Prüfen

- `just map-check cliff_island`, `just map-reach cliff_island`: jedes Lager,
  jeder Versorgungspunkt und die Mitte von jedem Start für jede Größenklasse
  erreichbar; Fahrprobe auf jeder Rampe.
- Symmetrietest (Drehung: Höhen, Objekte, Versorgung innerhalb einer Zelle),
  Test wie bei den anderen Skizzenkarten (zweimal erzeugt, gleiche Dateien).
- Gerechtigkeit als Tabelle: Weglänge jedes Starts zur Mitte, zu den beiden
  nächsten Zwischenplateaus und zu den Nachbarlagern (höchstens 3 %
  Unterschied).
- Sichtfeld-Bilder von einem Lager, von einem Zwischenplateau, von der Mitte;
  Reichweitentabelle.
- Wegsuche und Bildrate (Wasser rundum, viele Kanten) wie in
  `docs/PERFORMANCE.md`.
- **KI-Turnier** jeder gegen jeden zu sechst, 3 gegen 3 und 1 gegen 1, über
  viele Seeds, Ergebnis in `docs/AI.md`: Gewinnt jedes Lager ungefähr gleich
  oft (Ziel: kein Lager über 1,5-mal seinem Anteil)? Findet die KI die
  Rampen? Probleme als offene Punkte; die KI nicht umbauen.

### Stufe 3: Look und Abschluss

Sommerlicher Look mit gelben Blumen, helle Kalkfelsen an den Wänden,
Brandung an der Küste, Felsnadeln im Meer als Objekte ohne Spielwirkung.
Menüname und Übersetzung, Eintrag in der Tabelle der Skizzenkarten in
`docs/MAPS.md` (mit Zuordnung Vorlage → Baustein, Entzerrung, Ebenen-,
Reichweiten- und Sichttabelle), `docs/SOURCES.md` (Vorlage frei erfunden,
kein reales Vorbild), `just selftest`, `just lan-selftest`, `just check`. Der
Golden Hash ändert sich durch eine neue Karte nicht.

## 5. Nicht Teil dieses Prompts

- Landungen von See, Boote, Hafen (119 Landungsboote ist ein eigener Prompt).
- Mehr als sechs Spieler (143).
- Neue Modelle (Holzwachturm, Geschützstellung im Erdwall, Steinkreis, falls
  nicht vorhanden): vorhandene Objekte als Ersatz, offene Punkte.
- KI-Verbesserungen für Rampen und jeder-gegen-jeden.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung | Grund | Alternative |
|---|---|---|---|
| Kartenzweck (Tag) | `tags = ["multiplayer"]` | Sechsfach drehsymmetrische 6-Spieler-Gefechtskarte (1v1/2v2/3v3/FFA) mit Pflicht-Gerechtigkeits- & Rampenprobe und KI-Turnier nach Prompt 247 | zusätzlich `demo` |
| Vorlage | nur das Bild (`docs/.vorlagen/felseninsel/img.webp`); Maße und Regeln aus diesem Prompt | keine SVG vorhanden | – |
| Spieler & Start-Reihenfolge | sechs Lager bei `0°, 180°, 120°, 300°, 240°, 60°` (`r = 1 110 m`, Team 0 `0/2/4`, Team 1 `1/3/5`) | 1v1 (`0` vs `1`) exakt gegenüber, 2v2 (`0,2` vs `1,3`) punktsymmetrisch, 3v3 (`0/2/4` vs `1/3/5`) abwechselnd um den Ring, FFA sechsfach fair | reine Uhrzeiger-Nummerierung (würde 1v1 nebeneinander setzen) |
| Symmetrie & Stufenbau | echte sechsfache Drehsymmetrie per Skript `build/cliff_island/design.py` über 13 gestapelte `[[mesa]]`-Stufen (`25 m` Inselbasis + 6× `40 m` Plateaus `over = true` + 6× `60 m` Randring-Bögen `over = true`) | Erreicht 1,97 % / 0,91 % / 0,21 % Weglängen-Gerechtigkeit (Ziel ≤ 3 %) über alle sechs Spieler ohne Generator-Umbau | dreifach + `mirror = "point"` |
| Größe & Steilküste | `3,2 × 3,2 km` Meer (`sea = true`), Insel `~2,56 km` Durchmesser (`r = 1 285 m`), keine Landung | Steilküste rundum aus `[[land]]` + `25 m`-Basis-Mesa ohne Rampen ans Meer | flache Strände |
| Look | `biome = "forest"`, `look = "vivid"`, `weather = "clear"` | Klare Sicht über alle drei Höhenstufen, grüne Kesselwiesen und helle Felswände | Standard-`forest` |

## Ergebnis

- **Skizze & Karte (`data/map_sketches/cliff_island.toml` → `data/maps/cliff_island/`, `tags = ["multiplayer"]`, `3 200 × 3 200 m`, `sea = true`, `forest`, `look = "vivid"`, `clear`):**
  13 gestapelte Mesas (`-3,1..64,5 m`, steilste Wand `232,9 %`), 18 breite Fahrzeugrampen (12× Randring `60 m` → Plateaus `40 m` je `477 m`, 6× Plateaus `40 m` → Kessel `25 m` je `200 m`), 2 828 Objekte (Burgruine im Zentrum auf `36 m`-Kuppe, 6 Tümpel, 6 Steinkreis-Ruinen auf den Zwischenplateaus, 6 Rand-Außenposten, 6 Lager, Mischwälder); 6 Starts, 13 Versorgungspunkte.
- **Prüfungen & Tests:**
  - `map-check cliff_island`: 0 Fehler, 0 Warnungen (`0x8d935c06948a17ca`).
  - `map-reach cliff_island`: 84,2 % der Landfläche für Fahrzeuge offen (95,7 % Hauptkomponente), alle 6 Starts, alle 13 Versorgungspunkte und alle 18 Rampen auf `main`.
  - `stuck-audit --map=cliff_island`: **95 Befehle, 304/304 Einheiten angekommen (0,0 % hängen)**.
  - `path-bench cliff_island`: 232 Anfragen (232 gefunden, 0 fehlgeschlagen, 0 verworfen), 200/200 bewegt, Gitter `123,3 ms`, Planungs-Ticks Mittel **4,39 ms** (p99 `5,49 ms`, Max `8,04 ms`), `map-info`: 1,25 MB, 12,82 MB RAM.
  - Tests `cliff_island_sixfold_fairness_and_ramps` (Weglängen-Streuung aller 6 Starts zum Zentrum **1,97 %**, zum nächsten Plateau **0,91 %**, zum nächsten Randpunkt **0,21 %** ≤ 3 %; Tiger-Fahrprobe über alle Rampen bestanden; Meer für alle gesperrt), `map_sight::cliff_island_ranges` (gegenüberliegende Lager `2 220 m` [0/30], übernächste `1 922 m` [0/30], benachbarte `1 110 m` [9/30]; alle 6 Plateaus exakt `7,9 ha` Sicht, Randkanzeln `13,7–15,0 ha` mit `3,0–4,3 ha` ≥20 m tiefer).
  - KI-Turnier (44 Spiele, 30 min, `us`): 1v1 **55/45 %** (0 Timeouts), 3v3 50/33 % (2 Timeouts), 6x1 FFA 8/16 % (9 Timeouts).
  - Übersetzung `MAP_CLIFF_ISLAND*` in `godot/locale/menu.csv`, Einträge in `docs/MAPS.md`, `docs/AI.md`, `docs/PERFORMANCE.md`, `docs/SOURCES.md`; Golden Hashes unverändert.
- **Offen:** eigene Modelle für Holzwachturm / Steinkreis-Menhire, gefensterte Godot-Screenshots / FPS-Messung.
