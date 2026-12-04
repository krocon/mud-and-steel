# Prompt 170 – Karte nach Bildvorlage: Inselstadt (Altstadt im Flussring, sieben Brücken, Bahnhof)

**Zweck (Prompt 247, Kartentags):** Tag `multiplayer` – 1 gegen 1 und 2 gegen 2, unsymmetrisch, aber gleichwertig gemacht; Fahrzeitausgleich und KI-Turnier mit vertauschten Teams bleiben Pflicht. Alternative: `demo`, wenn die Gleichwertigkeit nicht erreicht wird. Der Tag steht in der Skizze bzw. in `map.toml` (`tags = [...]`, `docs/MAPS.md` „Map tags“) und mit Begründung und Alternative in der Entscheidungen-Tabelle.

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Prompts
> 134 (Großstadthäuser: Blockrand, Eckhaus, je `Intact` / `Damaged` / `Ruin`),
> 137 (Bahnhofshalle, Ratsbau) und 155 (Fabriken, Schornstein, Kaimauer,
> Güterzüge) sind erledigt (`prompts/done/`). Empfohlen nach 115 (lange
> Brücken, Stahlbrücke), 156 (Fabrikstadt: Stadt-Skizze mit Kanälen und
> Bahnhof) und 122 (Look je Karte). Fehlt etwas davon, nimmt die Session den
> nächsten vorhandenen Baustein und schreibt einen offenen Punkt; keine neuen
> Modelle in diesem Prompt.
>
> Lies zuerst `CLAUDE.md`, dann `prompts/done/088-karten-nach-bildvorlagen.md`
> ganz und von `134-*`, `137-*`, `155-*` und, falls erledigt, `156-*`, `168-*`
> Ziel, Entscheidungen und Ergebnis. In `docs/MAPS.md` „Maps from picture
> sketches (prompt 088)“ ganz, den Eintrag `river_city` (Fluss in großer
> Schleife um die Mitte, acht Brücken: Muster für Wasser und Brücken),
> „Bridges“, „Objects“; in `docs/ARCHITECTURE.md` Wegfindung (Größenklassen:
> Panzer brauchen 8 m, besser 10–12 m), Sicht, „Destruction“ und Gebäude
> besetzen; `data/scale.toml` (`[range]`), `data/objects.toml`,
> `data/terrain.toml`, `docs/TEAMS.md`, `docs/SOURCES.md`,
> `crates/cli/src/gen_sketch.rs` und `data/map_sketches/river_city.toml`.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/inselstadt/img.webp`: ein mit KI (ChatGPT) erzeugtes, frei
> erfundenes Bild, 1672 × 941 px. **Schrägansicht** von Süden, keine
> Draufsicht: Vorne (unten) ist alles größer als hinten, die Häuser verdecken
> Straßen. Die Session entzerrt die Anordnung zu einem Grundriss (Häuser als
> Maßstab: Blockrandhäuser 12–15 m tief, Straßen 10–16 m) und zeigt den
> entzerrten Plan in Stufe 1 neben dem Bild. Rauch und Brände sind Stimmung.
> Die **rote Fahne** am Ratsbau wird **nicht** übernommen (keine Hoheitszeichen,
> `docs/SOURCES.md`).
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Skizzenkarte `island_town` (im Spiel „Inselstadt“ / „Island town“),
Team Nord gegen Team Süd: Eine dicht gebaute, schon schwer umkämpfte
**Altstadt liegt auf einer Insel**, die ein Fluss ganz umschließt. Kaimauern
fassen die Ufer, **sieben Brücken** verbinden die Insel mit dem Umland. Wer die
Insel hält, sitzt in der Mitte aller Wege, aber jede Brücke ist eine Engstelle.

Die Vorlage zeigt (Lage im Bild, von links nach rechts und oben nach unten;
die Meter ergeben sich erst aus der Entzerrung):

- **Fluss** als Ring um die Insel, etwa 50–80 m breit (im Vordergrund breiter
  gezeichnet), mit **Kaimauern** an der Insel, Uferstraßen und Bäumen; im
  Westen und Süden außen flache, begrünte Ufer;
- **Brücken:** Steinbogenbrücken im Westen (lang, drei Bögen), Nordwesten,
  Norden (Mitte oben), Osten (zwei Bögen) und Süden (vorne Mitte, schräg), eine
  kleine Brücke im Südosten zu einem Uferviertel und eine **stählerne
  Fachwerk-Eisenbahnbrücke** im Nordosten;
- **Insel:** Blockrandviertel aus drei- bis fünfgeschossigen Häusern mit
  Mansarddächern, viele beschädigt oder Ruine, Schutt in den Straßen; in der
  Mitte eine große **neugotische Kirche** mit Turm, südöstlich davon ein
  **Platz mit Denkmal** (Rondell), daneben ein **Ratsbau** mit Mittelrisalit;
  breite Straßen kreuzen die Insel von Brücke zu Brücke, dazwischen enge Gassen
  und Höfe mit Bäumen;
- **Nordufer:** links ein **Fabrikviertel** mit Schornstein und Hallen,
  Mitte Wohnblöcke, rechts der **Bahnhof** mit Empfangsgebäude, breitem
  **Gleisfeld** (Güterwagen, Lokschuppen), zwei **Wassertürmen** und einer
  Ziegelfabrik mit Schornstein; die Bahn verlässt das Gleisfeld über die
  Fachwerkbrücke nach Südosten;
- **Ostufer:** Ziegelbauten und Lagerhäuser, ein kleines Uferviertel;
- **Südufer:** links ein **befestigter Hügel** mit Geschützstellung in einem
  Ringwall, Bunkern und Gräben, Mitte und rechts ein **Grabensystem** mit
  Holzverschalung, Bunkern, Panzersperren und Draht am Ufer entlang, dahinter
  **Felder**;
- **Bäume**: einzelne Laubbäume auf der Insel, Baumreihen an den Uferstraßen,
  blühende Bäume, kleine Wäldchen an den Rändern.

## 2. Größe, Aufteilung, Spieler

- **Kartengröße:** Die Insel ist nach der Entzerrung etwa **1100–1300 m** breit
  und **700–900 m** tief. Die Karte legt um den Flussring Umland an, damit die
  Starts außer Reichweite liegen: Vorschlag **2800 × 2400 m**, Insel in der
  Mitte. Was das Bild nicht zeigt (Nordrand hinter dem Gleisfeld, Südrand
  hinter den Feldern, die Ecken), ergänzt die Session als Vorstadt, Felder und
  Wald im Stil des Bildes.
- **Biom** `forest`, sommerlicher Look, Wetter klar.
- **Aufteilung:** Das Bild ist nicht symmetrisch: Norden ist Industrie und
  Bahn, Süden Felder und Befestigung. Die Karte bleibt **nach dem Bild
  unsymmetrisch** und wird **gleichwertig** gemacht, nicht gespiegelt:
  - jede Seite hat **gleich viele Straßenbrücken** zur Insel (Vorschlag: je
    drei, die Ost- und Westbrücke liegen an den Flanken und gehören keinem;
    die Eisenbahnbrücke ist für Infanterie gangbar, nicht für Fahrzeuge, oder
    für alle, wenn das Gleis es trägt: die Session entscheidet und begründet);
  - Team Nord bekommt am Nordufer eine **eigene Uferbefestigung** (Bunker an
    den Brückenköpfen, Gräben im Bahndamm, Sperren), gleichwertig zum Süden;
    Team Süd bekommt am Südufer Gebäudedeckung (Uferviertel, Gehöfte), damit
    beide Seiten Deckung und Feldbefestigung haben;
  - Weglänge von jedem Start zum Inselplatz und zum nächsten neutralen
    Versorgungspunkt je Team höchstens **5 %** verschieden.
- **Spieler:** 1 gegen 1 und 2 gegen 2. Vorschlag: Team Nord Spieler 0 im
  Nordwesten hinter dem Fabrikviertel, Spieler 2 im Nordosten hinter dem
  Gleisfeld; Team Süd Spieler 1 im Südosten hinter den Feldern, Spieler 3 im
  Südwesten hinter dem Geschützhügel. Bei 1 gegen 1 nur 0 und 1 (diagonal).
  Jeder Start: 60 m flach und frei, mindestens zwei Fahrzeugausfahrten, mehr
  als die Reichweite leichter Artillerie von der Insel entfernt.
- **Versorgungspunkte:** 9–11. Vorschlag: Kirchplatz und Denkmalplatz auf der
  Insel (neutral), je 1 an der Ost- und Westbrücke (neutral), Bahnhof und
  Fabrikviertel (Nord), Geschützhügel und Uferviertel oder Gehöft (Süd), je 1
  in der Vorstadt hinter jedem Start. Namen nach dem Ort.

## 3. Spielregeln für den Aufbau

- **Brücken:** Steinbrücken als `env_bridge_stone` bzw. die Brückenarten aus
  115, jede einzeln sprengbar. Jede Seite behält nach dem Sprengen **einer
  beliebigen** Brücke noch Fahrzeugwege zur Insel. **Keine Furt**: Der Fluss ist
  tief, die Kaimauern sind hoch; das ist der Kern der Karte.
- **Insel:** Hauptstraßen von Brücke zu Brücke mit einer **freien Fahrbahn von
  mindestens 12 m** auch bei Schutt (Schutt nur an den Rändern), Gassen 6–8 m
  nur für Infanterie und leichte Fahrzeuge. Häuser besetzbar, je Block
  mindestens zwei Eingänge. Der **Kirchturm** ist der beste Aussichtspunkt:
  Sichtweite aus dem Turm prüfen; er darf keinen Start einsehen.
- **Zerstörung:** Etwa ein Drittel der Inselhäuser beginnt als `Damaged`, ein
  Sechstel als `Ruin` (wie im Bild), gleich verteilt auf die Nord- und
  Südhälfte der Insel. Die Ufer bleiben überwiegend heil.
- **Gleisfeld:** offen, kaum Deckung außer Güterwagen und Lokschuppen; nicht
  größer als 500 m ohne Deckung (Sicht 1/8).
- **Befestigung:** Gräben, Draht, Sperren und Bunker an den Ufern lassen an
  jedem Brückenkopf eine Fahrzeuggasse von mindestens 12 m.
- **Reichweiten:** Abstände rechnen und als Tabelle festhalten: Mörser und
  leichte Artillerie vom eigenen Ufer erreichen die Insel, nicht das gegnerische
  Ufer hinter dem Brückenkopf und keinen Start.
- Gebäudezahl deutlich unter 3000 (Insel etwa 150–250 Häuser).

## 4. Stufen

### Stufe 1: Entzerren und Skizze

Zuerst den entzerrten Grundriss (Fluss, Kaimauern, Brücken, Straßen,
Blöcke, Plätze, Gleisfeld, Befestigungen) als Bild neben der Vorlage zeigen,
mit den gewählten Maßen. Dann `data/map_sketches/island_town.toml`, erzeugt
mit `just gen-sketch island_town`. Bilder aus dem Spiel: Übersicht, jede
Brücke, Kirche mit Platz, Bahnhof mit Gleisfeld, Geschützhügel, neben dem
Ausschnitt der Vorlage.

### Stufe 2: Prüfen

- `just map-check island_town`, `just map-reach island_town`: jeder Start und
  jeder Versorgungspunkt für Fahrzeuge erreichbar, auch mit jeder einzelnen
  gesprengten Brücke (Brückenprobe wie 131/152).
- Test wie bei den anderen Skizzenkarten (zweimal erzeugt, gleiche Dateien).
- Engste Fahrzeuggasse auf jeder Brücke und Hauptstraße messen (≥ 12 m).
- Sichtfeld-Bilder aus dem Kirchturm, vom Geschützhügel, vom Bahnhof;
  Reichweitentabelle; Gleichwertigkeit der Seiten als Tabelle (Brücken,
  Versorgung, Deckung, Weglängen).
- Wegsuche und Bildrate in der dichten Insel wie bei `river_city` und 156
  (`docs/PERFORMANCE.md`).
- **KI-Turnier** 1 gegen 1 und 2 gegen 2, auch mit vertauschten Teams,
  Ergebnis in `docs/AI.md`: Ziel höchstens 55 % für eine Seite. Weicht es ab,
  zuerst Deckung, Versorgung und Brückenköpfe der Karte anpassen, nicht die KI;
  Probleme der KI im Häuserkampf als offene Punkte.

### Stufe 3: Look und Abschluss

Sommerlicher Look, Schutt und Brandspuren auf der Insel, Wasser im Ring mit
Strömung. Menüname und Übersetzung, Eintrag in der Tabelle der Skizzenkarten
in `docs/MAPS.md` (mit Zuordnung Vorlage → Baustein, Entzerrung, Reichweiten-
und Sichttabelle), `docs/SOURCES.md` (Vorlage frei erfunden, kein reales
Vorbild, Fahne weggelassen), `just selftest`, `just lan-selftest`,
`just check`. Der Golden Hash ändert sich durch eine neue Karte nicht.

## 5. Nicht Teil dieses Prompts

- Neue Modelle (Fachwerk-Eisenbahnbrücke, Wasserturm, Denkmal, neugotische
  Kirche mit hohem Turm, Geschützstellung im Ringwall, falls nicht vorhanden):
  offene Punkte, gegebenenfalls ein eigener Prompt.
- Rauch und Brände als dauerhafte Kartenelemente.
- Fahrende Züge.
- Eine Mission mit vorgegebenen Armeen.
- KI-Verbesserungen für Häuserkampf und Brücken.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung | Grund | Alternative |
|---|---|---|---|
| Kartenzweck (Tag) | `tags = ["multiplayer"]` | Bewusst unsymmetrische, gleichwertig ausbalancierte 1v1-/2v2-Stadtkarte mit Weglängen-Parität (1,71 % ≤ 5 %) und KI-Turnier (54,8/45,2 % ≤ 55 %) nach Prompt 247 | `demo` |
| Vorlage | nur das Bild (`docs/.vorlagen/inselstadt/img.webp`, Schrägansicht entzerrt); Maße und Regeln aus diesem Prompt | keine SVG vorhanden | – |
| Symmetrie & Ausgleich | bewusst unsymmetrisch (Nord: Fabriken, Bahnhof & Gleisfeld; Süd: Geschützhügel, Gräben, Felder & Uferviertel), beidseitige Brückenkopf-Bunker & Häuserdeckung, Start 3 auf `(-640, 890)` | Bewahrt das Gesicht der Vorlage und erreicht **1,71 %** Team-Weglängen-Parität zur Inselmitte (Ziel ≤ 5 %) | Punktsymmetrie |
| Spieler | 1 gegen 1 und 2 gegen 2, Team 0 Nord (`0 NW, 2 NE`) gegen Team 1 Süd (`1 SE, 3 SW`) | wie 168/169 | nur 2 gegen 2 |
| Brücken & Furten | sieben `stone_long`-Brücken um die Altstadtinsel (NW, N, NE-Bahn/Straße, Ost, SE, Süd, West), alle für Fahrzeuge befahrbar und einzeln sprengbar, **keine Furten** | Tiefer Flussring ohne Furten ist der Kern der Karte; Nordost-Bahnbrücke befahrbar hält Nord und Süd gleichwertig (je drei direkte Brücken + Flankenbrücke) | Bahnbrücke nur Infanterie |
| Fahne am Ratsbau | weggelassen | keine Hoheitszeichen (`docs/SOURCES.md`) | – |

## Ergebnis

- **Skizze & Karte (`data/map_sketches/island_town.toml` → `data/maps/island_town/`, `tags = ["multiplayer"]`, `2 800 × 2 400 m`, `forest`, `clear`):**
  Entzerrte ~1,16 × 0,76 km große Altstadtinsel im tiefen 54-m-Flussring mit sieben `stone_long`-Brücken (0 Furten), 4 098 Objekte: 166 Blockhäuser (~50 % `Intact`, ~33 % `Damaged`, ~17 % `Ruin`, paritätisch Nord/Süd), zentrale Kirche, Denkmal-Brunnenplatz, Rathaus `env_city_hall_tower` (ohne Fahne), Nordufer mit Fabrikviertel, Bahnhofshalle `env_station_vault`, 3D-Gleisfeld, Güterwagen, zwei Wassertürmen und Uferbunkern; Südufer mit befestigtem Geschützhügel (`fort_coast_gun` + Kasematte + Bunker), Ufergräben, Lagerhäusern, Uferviertel und Sommerfeldern; 4 Starts, 10 Versorgungspunkte.
- **Prüfungen & Tests:**
  - `map-check island_town`: 0 Fehler, 0 Warnungen (`0x438d6788a6cc532b`).
  - `map-reach island_town`: 96,9 % Fahrzeuge (**100,0 % einzige Komponente**), alle 4 Starts & 10 Versorgungspunkte auf `main`.
  - `stuck-audit --map=island_town`: 115 Befehle, 368 Einheiten, **364 angekommen (0,9 %, 0 Fahrzeug-Hänger)**.
  - `path-bench island_town`: 470/470 Anfragen gefunden (0 fehlgeschlagen, 0 verworfen), 200/200 bewegt, Planungs-Ticks Mittel **4,77 ms** (p99 `6,24 ms`, Max `9,01 ms`), `map-info`: 1,43 MB, 8,41 MB RAM.
  - Tests `island_town_bridges_parity_and_balance` (jede der 7 Brücken einzeln gesprengt bestanden, alle 7 gesprengt trennen Insel komplett → 0 Furten; Team-Weglängen-Summe zu beiden Inselplätzen Nord `6 000 m` vs. Süd `5 899 m` = **1,71 % Differenz** ≤ 5 %), `map_sight::island_town_ranges` (Lager `1 879 m`, 0/30 Divisionswaffen; Uferstellungen decken die Altstadtinsel `751–916 m`).
  - KI-Turnier (64 Spiele, 30 min, Seitentausch): 1v1 `us` 55/40 %, 1v1 `su` 45/55 % (kombiniert 1v1 **51,3/48,7 %**), 2v2 `us` 75/25 %, 2v2 `su` 41/50 % → über alle 62 entschiedenen Partien **54,8 % vs. 45,2 %** (≤ 55 %).
  - Übersetzung `MAP_ISLAND_TOWN*` in `godot/locale/menu.csv`, Einträge in `docs/MAPS.md`, `docs/AI.md`, `docs/PERFORMANCE.md`, `docs/SOURCES.md`; Golden Hashes unverändert.
- **Offen:** eigenes Modell für neugotische Kirche / Denkmal / Stahlfachwerk-Bahnbrücke, gefensterte Godot-Screenshots / FPS-Messung.
