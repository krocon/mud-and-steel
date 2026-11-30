# Prompt 145 – Karte nach Bildvorlage: Ockerstadt (sehr große Stadt am Flussbogen, zwölf Spieler)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Die Prompts
> 143 (sehr große Karten, zwölf Spieler; seine Empfehlung für Größe,
> Gebäudezahl und Einheiten gilt hier), 144 (Stadion, Mietshausblöcke
> „Südstadt“, Palazzine, Palazzo, Halle, Sportanlagen), 134 (`[[city_block]]`)
> und 120 (Mittelmeer-Biom) sind erledigt (`prompts/done/…`). Empfohlen nach 115
> (lange Brücken). Lies zuerst `CLAUDE.md`, dann diese Prompts und
> `prompts/done/088-karten-nach-bildvorlagen.md` ganz, in `docs/MAPS.md` „Maps from
> picture sketches (prompt 088)“ ganz, „Bridges“, die neue Größengrenze und die
> Zusammenstellungen aus 144; `river_city` als Muster; `docs/TEAMS.md`; in
> `docs/ARCHITECTURE.md` Sicht, Wegfindung, „Destruction“; `data/scale.toml`
> (`[range]`), `crates/cli/src/gen_sketch.rs`, `docs/AI.md`,
> `docs/PERFORMANCE.md`. Sind 136, 138 oder 142 (Stadtkarten) erledigt, auch
> deren Ergebnis: dort gefundene Lösungen übernehmen.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/ockerstadt/ockerstadt.webp`. Genau ansehen. Ein mit KI
> erzeugtes Bild, das ein Viertel einer südlichen Hauptstadt zum Thema hat, aber
> nicht lagegetreu ist. Der Titelkasten nennt 12 Spieler und 4 km × 4 km, das
> Bild ist aber breiter als hoch; der Maßstabsbalken ist unstimmig und wird
> ignoriert. Die Karte ist eine **frei erfundene Stadt** mit neutralem Namen;
> der Ortsname aus dem Titelkasten erscheint nicht in Karte, Markern oder Menüs.
>
> **Dieser Prompt läuft in vier Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Die größte Karte des Spiels: `ochre_city` (im Spiel „Ockerstadt“ / „Ochre city“)
für **zwölf Spieler, 6 gegen 6** (Team Nordwest gegen Team Südost; auch 4 × 3,
3 × 4 und kleinere Besetzungen): eine südliche Großstadt in Ocker und
Terrakotta, um die ein Fluss in einem großen Bogen läuft, mit acht Brücken,
einem Stadion, Hofbauten, Parks auf Hügeln, einem dichten Wohnviertel und
bewaldeten Hügeln ringsum, auf denen die zwölf Lager liegen.

Die Vorlage zeigt:

- einen **Fluss im großen C-Bogen**: von Süden herein, nach Westen ausholend,
  im Norden nach Osten zurück, dann in einer engen S-Schleife nach Nordosten
  und am Nordrand hinaus; Ufermauern, Uferstraßen mit Baumreihen;
- **acht Brücken**, darunter eine auf der Nord-Süd-Achse;
- die **Innenstadt im Bogen**: große Blöcke mit Innenhöfen, Hofbauten, ein
  Rondell mit Brunnen in der Mitte, ein kleines Stadion, eine breite
  **Nord-Süd-Achse** und Ringstraßen parallel zum Fluss;
- ein **großes ovales Stadion** am Westufer mit Hallen und einem Hofbau daneben;
- einen **runden Park auf einem Hügel** östlich der Innenstadt und einen Park im
  Norden; **Sportplätze** im Nordosten;
- ein **sehr dichtes Wohnviertel** aus kleinen Häusern im Südosten, weitere
  Viertel im Norden, Westen und Südwesten;
- eine **breite Querstraße** im Norden von Rand zu Rand (in der Vorlage eine
  Hochstraße mit Kleeblättern);
- **bewaldete Hügel** an allen Rändern mit **zwölf Lagern** auf Lichtungen: vier
  am Nordrand, vier am Südrand, je zwei am West- und Ostrand; **elf Sterne** als
  Ziele.

**Stand 1944:** Hochstraße, Kleeblattkreuzungen, Kreisverkehre und das überdachte
moderne Stadion gab es so nicht. Dafür: eine breite Allee mit Baumreihen auf
Geländehöhe, Plätze an den Kreuzungen, ein offenes Stadion der 1930er Jahre
(144).

Die Vorlage ist nur Vorbild für Anordnung und Wirkung.

## 2. Größe und Biom

- **6,0 km × 4,0 km**, wenn Prompt 143 das trägt; sonst die dort empfohlene
  Größe (alle Maße aus Abschnitt 3 im gleichen Verhältnis verkleinern, nicht
  unter 4,0 km × 2,664 km; darunter passen zwölf Lager nicht). Größe und
  Gebäudezahl nach der Empfehlung aus 143 festlegen und als Entscheidung
  festhalten.
- Biom **`mediterranean`** (120): helles Licht, trockener Boden, Pinien und
  Zypressen an Straßen und in Parks, Macchia und Steineichen an den Hängen.
  Wetter klar.
- **Relief** (Höhen über der Innenstadt): Innenstadt und Flussaue fast eben;
  Parkhügel 30 m; Hügel an den Rändern 40–80 m mit einzelnen Felsbändern, die
  Lager auf Schultern in 30–50 m Höhe.
- **Bewusst unsymmetrisch**, aber die Lager liegen punktsymmetrisch (Abschnitt
  4); Gleichgewicht über Ausgleich und Turnier.

## 3. Aufbau

Richtwerte in Metern für 6 km × 4 km (x nach Osten, y nach Süden, Mitte 0/0),
aus der Vorlage abgegriffen. Die Session übernimmt die Werte und glättet sie
nach den Stufenbildern.

- **Fluss** als `[[river]]`, etwa 110 m breit, nicht zu durchwaten: Südrand
  (−320, 2000) → (−600, 1280) → (−1280, 880) → (−1620, 400) → (−1600, 0) →
  (−1280, −400) → (−760, −660) → (400, −640) → (800, −360) → (1080, −140) →
  (1360, −240) → (1360, −680) → (1160, −1000) → (1320, −1240) → (2000, −1320)
  → (2360, −1480) → Nordrand (2360, −2000). **Ufermauern** in der Stadt,
  Uferstraßen mit Baumreihen; an den Rändern Auwald.
- **Acht Brücken** (`[[crossing]]`, achsparallel; schräge Strecken werden an der
  Brücke kurz gerade geführt): West-Ost bei (−1600, −40) und (−1560, 560);
  Nord-Süd bei (−700, −660) und, auf der Nord-Süd-Achse, bei (−120, −650);
  bei (740, −400); Nord-Süd bei (1200, −190); Nord-Süd bei (2060, −1340);
  West-Ost bei (−360, 1540). Mit Prompt 115 Brücken über die volle Breite,
  sonst verengt der Generator das Wasser wie bisher (als Entscheidung
  festhalten). Brücken sind sprengbar.
- **Innenstadt im Bogen** (Halbinsel, nach Südosten offen), etwa x −1450 … 500,
  y −550 … 1400:
  - **Nord-Süd-Achse** bei x ≈ −120 vom Nordrand über die Achsenbrücke bis zum
    Südrand, etwa 35 m breit, mit Baumreihen;
  - **Rondell** mit Brunnen bei (−240, 230); zwei **Ringstraßen** parallel zum
    Flussbogen; Radialstraßen zu den Brücken;
  - **Mietshausblöcke** (`[[city_block]]`, „Südstadt“), etwa 90–120 Blöcke von
    90–180 m Kantenlänge; drei **Palazzi** (Hofbauten) bei (−760, 300),
    (220, 320) und (−500, −150);
  - **kleines Stadion** bzw. Sportfeld mit Tribüne bei (−150, 580);
  - Plätze mit Brunnen an den Brückenköpfen.
- **Westufer:** das **Stadion** (`[[stadium]]`) bei (−2000, −340), Längsachse
  Nord-Süd, mit Vorplatz zur Brücke (−1600, −40); nördlich davon eine **Halle**
  und ein **Palazzo** um (−1650, −680); südlich ein Viertel aus Blöcken bis
  (−1900, 700).
- **Nordufer:** Blöcke und Palazzine zwischen Fluss und Nordallee; ein **Park**
  bei (780, −780).
- **Nordallee:** breite Allee (etwa 40 m, vier Baumreihen) von Westrand
  (−3000, −1200) über (−400, −1250) und (1300, −1050) zum Ostrand
  (3000, −1150), mit Plätzen an den Kreuzungen und einer eigenen **Brücke über
  die S-Schleife** bei (1160, −1000) (zählt nicht zu den acht; wenn das zu dicht
  an der Schleife liegt, die Allee über die Brücke (2060, −1340) führen und
  festhalten).
- **Parkhügel** östlich der Innenstadt: runder Park um (640, 80), etwa 500 m
  Durchmesser, 30 m hoch, Wege im Stern, Pinien, ein Aussichtsplatz in der
  Mitte.
- **Schleifenviertel** im Nordosten in der S-Schleife um (1050, −450): Blöcke
  und Palazzine; östlich davon die **Sportanlagen** (Spielfelder, Tennis, ein
  Umkleidebau) um (1760, −830).
- **Südostviertel:** das dichte Wohnviertel aus **Palazzine**
  (Palazzine-Viertel aus 144), etwa x 200 … 2800, y 250 … 1450, an leicht
  gebogenen Straßen, mit zwei Plätzen (bei (1680, 640) und (900, 900)) und einer
  Kirche mit Campanile. Größenordnung 1000–1500 Häuser, nach der Empfehlung aus
  143.
- **Weitere Viertel:** Nordwesten um (−1400, −1300), Norden um (0, −1500),
  Südwesten um (−1800, 1300), jeweils Palazzine und kleine Blöcke.
- **Hügel und Wald** an allen Rändern: Pinien- und Eichenwald, Macchia,
  einzelne Felsbänder; Serpentinenstraßen zu den Lagern, **jedes Lager mit zwei
  Zufahrten**.
- **Straßen:** außer Achse, Ringen und Nordallee eine **Südstraße** vom Westrand
  durch das Südwestviertel über die Brücke (−360, 1540) ins Südostviertel und
  zum Ostrand; Uferstraßen; Hauptstraßen 20–25 m, Nebenstraßen 10–14 m.

## 4. Spiel: zwölf Spieler

- **Starts** (60 m eben und frei, auf Lichtungen mit Baracken als Kulisse);
  jedes Lager hat sein Gegenstück unter (x, y) → (−x, −y):
  - **Team Nordwest:** Nord 1 (−1700, −1720), Nord 2 (−600, −1750), Nord 3
    (650, −1750), Nord 4 (1750, −1720), West 1 (−2650, −800), West 2
    (−2650, 300);
  - **Team Südost:** Süd 1 (1700, 1720), Süd 2 (600, 1750), Süd 3 (−650, 1750),
    Süd 4 (−1750, 1720), Ost 1 (2650, 800), Ost 2 (2650, −300).
  Lager, die danach auf dem Fluss oder am falschen Ufer lägen (Nord 4 an der
  Schleife, Süd 3 am Flusseintritt), um bis zu 200 m verschieben und das
  Gegenstück mitziehen. Gerade Spielernummern Team Nordwest, ungerade Team
  Südost, in der Reihenfolge so, dass kleinere Besetzungen sinnvolle Paare
  ergeben (1 gegen 1: West 1 gegen Ost 1; 2 gegen 2: dazu Nord 2 und Süd 2;
  3 gegen 3: dazu Nord 3 und Süd 3). Die Zuordnung als Tabelle in
  `docs/MAPS.md`.
- **Andere Teilungen** als Vorschlag in den Starts hinterlegt bzw. in
  `docs/MAPS.md` beschrieben: **4 × 3** (Nord, Ost, Süd, West: je drei
  benachbarte Lager) und **3 × 4**, soweit 143 mehr als zwei Teams in der Lobby
  gebracht hat.
- **Versorgungspunkte** (dreizehn): Rondell (−240, 230), umkämpft;
  Achsenbrücke Nord (−120, −650); Achse Süd (−250, 940); Stadion-Vorplatz
  (−1780, 10); Westbrücke Süd (−1360, 640); Nordwestufer (−1140, −620);
  Nordallee an der Achse (−370, −1240); Nordpark (780, −780); Sportanlagen
  (1760, −830); Parkhügel (640, 80); Brückenkopf Ost (1230, 10); Platz im
  Südostviertel (1680, 640); Platz Süd (900, 900). Die Verteilung auf beide
  Hälften prüfen und, wenn eine Seite deutlich näher an mehr Punkten liegt, zwei
  bis drei verschieben.
- **Aufbau des Kampfes:** Die Innenstadt im Bogen ist die Mitte; Team Nordwest
  kommt über die Nord- und Westbrücken hinein, Team Südost von Land über den
  offenen Südosten und über die Südbrücke. Dafür hat Nordwest das Stadion und
  die Nordallee (schnelle Querverbindung), Südost das dichte Wohnviertel
  (Deckung, aber enge Straßen) und den Parkhügel (Sicht über Innenstadt und
  Schleife).
- **Ausgleich prüfen:** Fahrzeit von jedem Lager zum nächsten Ziel, zum Rondell
  und zur nächsten Brücke als Tabelle (`docs/MAPS.md`); Summe je Team höchstens
  15 % verschieden, sonst Wege, Brücken oder Ziele verschieben. Mit allen
  Brücken gesprengt behält jeder Spieler mindestens zwei erreichbare Ziele.
- **Reichweiten** (indirekt 1/8): Tabelle wie in Prompt 123: Was erreichen
  Geschütze vom Parkhügel, vom Stadion, von der Nordallee, aus den Lagern? Ziel:
  kein Lager in Reichweite eines gegnerischen Lagers.
- **Einheitengrenze:** die Obergrenze je Spieler bei zwölf Spielern aus 143
  übernehmen (Karteneinstellung bzw. Vorgabe der Lobby), damit Tick und Bildrate
  im Budget bleiben.

## 5. Stufen

**Stufe 1 – Gelände, Fluss, Verkehr:** `data/map_sketches/ochre_city.toml` mit
Relief, Fluss, Brücken, Achse, Ringen, Allee, Hauptstraßen, Starts und Zielen,
erzeugt mit `just gen-sketch ochre_city`; Erzeugungszeit, Dateigröße und
Ladezeit nennen. Bestehende Skizzenkarten müssen Bit für Bit gleich bleiben.

**Stufe 2 – Innenstadt und Wahrzeichen:** Blöcke, Palazzi, Stadion, Hallen,
Parks, Sportanlagen, Plätze.

**Stufe 3 – Viertel und Hügel:** Palazzine-Viertel, Randviertel, Wald, Lager;
dabei laufend Bildrate und Tickzeit messen und die Dichte danach einstellen.

**Stufe 4 – Prüfen und Abschluss:**

- `just map-check ochre_city`, `just map-reach ochre_city`: alle zwölf Starts
  und alle Ziele für Fahrzeuge erreichbar, jedes Lager über zwei Zufahrten,
  keine zugebauten Straßen, keine Häuser im Wasser oder auf Straßen.
- **Sichtprüfung:** Sichtfeld-Bilder vom Parkhügel, vom Rondell, von der
  Achsenbrücke, vom Stadion-Vorplatz, aus einer Gasse des Südostviertels.
- **Zerstörungsprobe:** Beschuss eines Blockviertels, des Stadions und eines
  Stücks Palazzine-Viertel; Wege und Sicht stimmen danach, die Wegsuche bleibt
  im Zeitbudget.
- **Bildrate, Tick und Wegsuche** in jeder Ansicht mit zwölf Spielern und der
  Einheitengrenze (`docs/PERFORMANCE.md`), auch der schlechteste Tick in einem
  großen Gefecht. Reicht das Budget nicht: zuerst Palazzine ausdünnen, dann
  Randviertel durch Parks ersetzen, zuletzt die Karte verkleinern.
- **KI-Turnier** 6 gegen 6, 3 gegen 3 und 1 gegen 1, auch mit vertauschten
  Seiten (Ziel höchstens 60 % für eine Seite), Ergebnis in `docs/AI.md`:
  Arbeiten sechs KI-Spieler zusammen, kommen sie über die Brücken, verteilt sich
  der Kampf oder ballt er sich an einer Stelle, endet es im Stillstand? Dauer
  einer Partie nennen. Probleme als offene Punkte; die KI nicht umbauen.
- `just selftest`, `just lan-selftest` (Lobby mit zwölf Plätzen auf dieser
  Karte), Menüname und Übersetzung, Eintrag in der Tabelle der Skizzenkarten in
  `docs/MAPS.md` mit Zuordnungs-, Fahrzeit- und Reichweitentabelle, Test wie bei
  den anderen Skizzenkarten (zweimal erzeugt, gleiche Dateien). `just check`.
  Der Golden Hash ändert sich nicht (neue Karte; die Regeln kamen mit 134 und
  144); wenn doch, Ursache finden.

## 6. Nicht Teil dieses Prompts

- Antike Bauten und weitere Wahrzeichen; eine lagegetreue Karte der echten Stadt
  nach Geodaten (`tools/geo_import.py`, Muster Prompt 127).
- Straßenbahn, Bahnlinien, Boote auf dem Fluss (Prompt 119).
- KI-Verbesserungen für große Teams.
- Eine Mission oder ein geschichtliches Szenario; die Karte ist freies Gefecht.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | **6,0 × 4,0 km** (Grenze aus 143), Biom `mediterranean`, klar; etwa **6 000 Gebäude** (3 871 Häuser der Familie „Südstadt“ in 195 Blöcken, 2 039 Palazzine, 4 Palazzi, zwei Stadien, Halle, Kirche, Kleinbauten), 68 800 Bäume und 32 000 Macchia-Büsche; **Einheitengrenze 80 je Spieler** ohne Änderung | Empfehlung aus 143 (6 × 4 km, bis etwa 6 000 Gebäude, 80 Einheiten je Spieler). Die Grenze von 80 gilt im Basisbau schon (`max_units = 80` in `data/economy.toml`); der Gefechtsmodus stellt je Spieler die Demo-Armee (acht Panzer, zwei Trupps). Gemessen mit dem neuen Szenario `bench_ochre.toml` (zwölf Spieler × 80 Einheiten). |
| 2 | Acht **lange Steinbrücken** (`stone_long`, Wasser nicht verengt) und die Brücke der Nordallee über die S-Schleife; der Fluss läuft an jeder Brücke 130 m gerade quer zur Brückenachse, dazwischen Bögen von 110 m | Prompt 115 ist erledigt. Die Allee-Brücke liegt bei (1 180, −999) auf einem eigens geraden Nord-Süd-Stück der Schleife (an der Ecke (1 160, −1 000) hätte eine achsparallele Brücke schräg über das Wasser gemusst). Die Brücken haben die Fahrbahnbreite des Modells: die 35-m-Achse und die 40-m-Allee verengen sich an ihnen. |
| 3 | Fluss 110 m mit **Ufermauern** von südlich der Südbrücke bis hinter die Nordostbrücke, Uferstraßen 81 m von der Flussmitte; an den Rändern Ufer und Auwald (`through_hills`) | Prompt; die Uferstraße liegt hinter den Brückenrampen (Lehre aus 142). |
| 4 | Relief: Rücken knapp jenseits der Ränder (55–75 m über der Stadt) und unter **jedem Lager eine breite Kuppe** (Lager 25–34 m über der Stadt, oben fast eben); die Kuppen von Süd 3 und Nord 4 kleiner und vom Fluss weg | Erster Entwurf mit Lagern am Hang: das 40-m-Übergangsband des 60-m-Startplatzes schnitt auf 20 % Hang Wände von über 60 % (für alle gesperrt, kein Platz für den Basisbau, dessen Bauplätze höchstens 12 % Steigung haben). Lagen Fluss und Südbrücke auf der Kuppe von Süd 3, kletterte das Wasser den Hang hinauf und die Brücke endete an einer Stufe. |
| 5 | **Lager West 2 / Ost 2** bei (∓2 650, ±220) statt (∓2 650, ±300) | Der Abstand zum nächsten gegnerischen Lager (Süd 4 bzw. Nord 4) wächst von 1 681 auf 1 749 m, jenseits der Hummel (1 666 m, weitestes Divisionsgeschütz); nur die ML-20 des Korps reicht. |
| 6 | **Süd 3 und Süd 4 am Westufer** der Flussmündung (wie in der Vorlage), nicht verschoben | Keins der zwölf Lager liegt auf dem Fluss; Nord 4 liegt 450 m nördlich der Schleife. Das Team Südost hat damit zwei Lager auf dem Land des Nordwest-Teams, über die Südbrücke mit den übrigen verbunden (wie die Alpenstadt: Teams auf beiden Ufern). |
| 7 | Spielerreihenfolge 0 West 1, 1 Ost 1, 2 Nord 2, 3 Süd 2, 4 Nord 3, 5 Süd 3, 6 West 2, 7 Ost 2, 8 Nord 1, 9 Süd 1, 10 Nord 4, 11 Süd 4 | Prompt (gerade Nordwest, ungerade Südost; 1 gegen 1 West 1 gegen Ost 1, 2 gegen 2 dazu Nord 2 / Süd 2, 3 gegen 3 dazu Nord 3 / Süd 3); 4 gegen 4 und 5 gegen 5 nehmen die Gegenstücke dazu. |
| 8 | **4 × 3 und 3 × 4** nur als Vorschlag in `docs/MAPS.md` (Spielernummern je Team) | Die Lobby schlägt die Teams aus `[[start]] team` vor und erlaubt jede Aufteilung; Startvarianten (Prompt 182) ändern die Teams nicht. Das Turnier mit `--teams 4x3` legt Spieler p in Team p % 4 (auf dieser Karte keine Nachbarn), daher kein 4 × 3-Turnier. |
| 9 | Achse gerade bei x = −119 vom Nord- zum Südrand; **Rondell** (−240, 230) westlich der Achse; **kleines Stadion** bei (−290, 600) statt (−150, 580) | Wie in der Vorlage liegt das Rondell neben der Achse; das kleine Stadion lag mit seinen 136 × 120 m auf der Achse. |
| 10 | Versorgungspunkte wie im Prompt bis auf: **Westbrücke Süd** auf der Ostzufahrt der Brücke (−1 420, 561) statt (−1 360, 640), **Achse Süd** (−180, 935) auf dem Platz an der Achse, **Stadion-Vorplatz** (−1 790, −30) auf dem Vorplatz, **Achsenbrücke** auf dem Deck | Der Punkt (−1 360, 640) lag in einem Blockhof (für Fahrzeuge zu, `map-check`). Verteilung: sechs Punkte liegen näher am Team Nordwest, sieben näher am Team Südost; die drei nächsten je Lager zusammen 23,4 / 24,2 km Luftlinie: nichts verschoben. |
| 11 | Innenstadt: Straßenraster alle 170 m, zwei Ringstraßen, Radialen; Blöcke aus `[[city_quarter]] family = "south"` zwischen allen Straßen; Palazzi und das kleine Stadion je in einer eigenen Straße | Blöcke von 90–180 m (Prompt); mit 150 m entstanden 200 Blöcke und zu viele Häuser für die Grenze aus Entscheidung 1. Westufer, Nordwestufer und das Innere der Schleife bekamen nach den Stufe-3-Bildern mehr Blöcke (die Vorlage ist dort bebaut). |
| 12 | Südostviertel als **Gartenstadt**: 16 leicht gebogene Straßen 64 m auseinander (drei weitere nordöstlich des Parkhügels), Dichte 0,45 (etwa 1 470 Palazzine), östlich Olivenhaine und Höfe | Bei der Dichte der Vorlage wären es auf den 3 km² etwa 4 500 Häuser geworden; der Prompt nennt 1 000–1 500. |
| 13 | Brunnen, Kirche und Kioske stehen auf kleinen **ungepflasterten Flecken** der Plätze | Der Objekt-Platzierer setzt nichts auf Straßen und Pflaster; ohne die Flecken fehlten Brunnen, Kirche und Kioske. |
| 14 | **Felsbänder** als Reihen von Felsrippen (`env_rock_massif`) an den Außenhängen | Im Mittelmeer-Biom ist jede Waldart die Mischung aus Pinie, Steineiche, Olive und Zypresse (keine Fels-Wälder). |
| 15 | **Parkhügel**: eine breite Kuppe (31 m), oben ein offener Rasen (150 m) mit dem Aussichtsplatz, Wald an den Hängen | Vom Aussichtsplatz sieht man 4,7 ha, mit Bäumen bis zur Mitte ebenso viel und mit einem Rasen von 215 m auch: die Kuppe verdeckt ihre eigenen Hänge. Über Innenstadt und Schleife (300–1 000 m entfernt) reicht die Spielsicht (250 m, bergab bis 25 % mehr) ohnehin nicht; offen. |
| 16 | Plätze mit Kiosk an den Kreuzungen der Nordallee | Stand 1944 statt der Kleeblätter der Vorlage. |
| 17 | Ausgleich nach der Fahrzeit eines Panzer IV von jedem Lager zum **nach Weglänge** nächsten Versorgungspunkt, zum Rondell und zur nach Weglänge nächsten Brücke | Prompt („nächstes Ziel“, „nächste Brücke“); nach Luftlinie wählte Süd 2 eine Brücke jenseits des Flusses. |
| 18 | **Puffer der Shader-Instanzvariablen** `limits/global_shader_variables/buffer_size` 524 288 → 1 048 576 (wie vor Prompt 208) | Mit zwölf Spielern × 80 Einheiten auf der Stadt druckte `bench-view` 1 130-mal „Too many instances using shader instance variables“ (ohne Einheiten und auf `test_large` mit 504 Einheiten keinmal); Prompt 208 hatte den Puffer vorläufig halbiert. Nur Darstellung; der Puffer kostet 16 MB Grafikspeicher. |
| 19 | Messszenario `data/scenarios/bench_ochre.toml`: zwölf Spieler mit je 40 Panzern und 40 Trupps (80 Einheiten, die Grenze) 220 / 330 m vor den Lagern | Prompt (Tick und Bildrate mit zwölf Spielern und der Einheitengrenze); `bench_huge` stellt seine Armeen für `test_huge` auf. Vergleich: `bench_huge --units 960` auf `test_huge`. |
| 20 | KI-Turnier: gleiche KIs, gleiche Fraktionen, Seiten wechseln jedes Spiel, 30 Minuten; 6 gegen 6 und 3 gegen 3 normal (su, de), 6 gegen 6 schwer (su), 1 gegen 1 normal (su, de) und schwer (su), je 10 Spiele | Wie 142; weniger Spiele, weil eine 6-gegen-6-Partie über 30 Minuten auf einem Kern 1–2 min dauert. |
| 21 | **Baracken** der Lager (`env_barracks`) mit der Sichtweite der Häuser (unbegrenzt) statt der Vorgabe 300 m (`map_objects.gd`, `OBJECT_CLASSES`) | Die Baracken (seit Prompt 202 auf Karten) fielen in die Vorgabeklasse und verschwanden ab 300 m Kameraabstand: auf den Bildern der Lager fehlten sie. Nur Darstellung (auf dieser Karte 40 Baracken). |

## Ergebnis (30.11.2026)

Alle vier Stufen ausgeführt; gemessen auf dem Mac mini der Session (M1, 16 GB), Bildraten nur relativ zu Vergleichskarten auf derselben Maschine.

- **Karte** `ochre_city` („Ockerstadt“ / „Ochre city“), 6,0 × 4,0 km, Mittelmeer-Biom, klar, zwölf Spieler (6 gegen 6 Nordwest gegen Südost, gerade Spieler Nordwest; 1 gegen 1 bis 5 gegen 5 über die Spielerreihenfolge, 4 × 3 und 3 × 4 als Vorschlag in `docs/MAPS.md`); Skizze `data/map_sketches/ochre_city.toml`, geschrieben von einem Entwurfsskript der Session (`build/ochre_city/design/`, nicht im Repo; die Skizze ist wie jede andere von Hand änderbar). Fluss 110 m im C-Bogen mit S-Schleife (Ufermauern in der Stadt, Ufer und Auwald an den Rändern, keine Furt), acht lange Steinbrücken und die Brücke der Nordallee; Innenstadt mit Achse (35 m, Pinien), Rondell mit Brunnen, zwei Ringstraßen, Radialen, Raster alle 170 m, Blöcke der Familie „Südstadt“, drei Palazzi, kleines Stadion, Brunnenplätze an sechs Brückenköpfen; Westufer mit Stadion (250 × 190 m, Vorplatz zur Brücke), Halle, Palazzo und Blöcken; Nordufer, Nordwestufer und Schleifenviertel mit Blöcken und Palazzine, Nordpark, Parkhügel (31 m, Wald an den Hängen, Rasen oben), Sportanlagen; Gartenstadt aus Palazzine im Südosten mit zwei Plätzen und Kirche mit Campanile; Nordallee (40 m, vier Pinienreihen, Plätze mit Kiosk an den Kreuzungen) und Südstraße von Rand zu Rand; Palazzine-Viertel an den Rändern; bewaldete Rücken an allen Rändern, zwölf Lager auf Kuppen mit Lichtung, Baracken und je zwei Waldstraßen, Felsbänder. Baracken werden jetzt wie Häuser in jeder Entfernung gezeichnet (vorher ab 300 m ausgeblendet, Entscheidung 21). Etwa 6 000 Gebäude (3 871 Blockhäuser in 195 Blöcken, 2 039 Palazzine), 68 800 Bäume, 32 000 Macchia-Büsche, 121 000 Objekte. Generator unverändert (nur `gen_sketch::ALL`); alle anderen Skizzenkarten Bit für Bit gleich.
- **Prüfungen** (Tests in `crates/mapgen/src/gen_sketch/tests.rs` und `crates/cli/src/map_sight.rs`): `map-check` ohne Fehler und Warnung; `map-reach`: alle zwölf Lager und 13 Versorgungspunkte für Fahrzeuge und Infanterie im Hauptteil, beide Zufahrten jedes Lagers (`ochre_city_has_its_buildings_and_ways`); **Fahrzeiten** Panzer IV je Lager zum nach Weglänge nächsten Versorgungspunkt, zum Rondell und zur nächsten Brücke: Summe Nordwest 3 646 s, Südost 3 929 s (8 %, `ochre_city_drive_times`); mit allen neun Brücken gesprengt behält jedes Lager 4 bzw. 8 Versorgungspunkte (`ochre_city_without_bridges`); **Reichweiten**: kein Lager in Reichweite eines Divisionsgeschützes vom gegnerischen (nächste Paare 1 749 m, nur die ML-20 des Korps), vom Parkhügel erreicht eine leichte Haubitze Rondell, Achsenbrücke und Brückenkopf Ost (`ochre_city_ranges`, Tabelle in `docs/MAPS.md`); **Zerstörung**: Tribüne gesprengt → Infanterie durch die Bresche aufs Feld (155 m), Panzer über das Tor (298 m), Blockhaus und Palazzina gefallen, Straßen offen (`ochre_city_shelling`); **Sicht** (`just map-sight`): Rondell 4,3 ha, Achsenbrücke 8,8 ha, Stadion-Vorplatz 15,2 ha, Parkhügel 4,7 ha, Gasse im Südostviertel 2,6 ha (Bilder `build/ochre_city/sight/`); Karte im Zweimal-Test.
- **Messungen** (`docs/PERFORMANCE.md`, „Ochre city“): Laden bis zum ersten Bild 5,2 s (`test_huge_city` 4,7 s); Speicher wie `test_huge_city` (Weggitter 41,7 / 110,5 MB, Sicht zwölf Spieler 17,7 MB); Tick mit zwölf schweren KIs × 80 Einheiten (`bench_ochre.toml`, neu) im Mittel 8,1 ms (p99 11,9, Spitzen 103 ms im ersten Tick und 60 ms bei einer Wegsuche) gegen 6,8 ms auf `test_huge` mit gleich vielen Einheiten, Wegsuche jeden Tick am Budget; `path-bench` Planungsticks 5,0 ms wie `test_huge_city`, beschossen ebenso; Sprengung der Brückenbögen, die die Karte teilt: bis 104 ms in einem Tick (offen wie in 143); Bildrate in jeder Ansicht im Bereich von `test_huge_city` (Wald nah/mittel +13/+24 %, Übersicht +27 %, Palazzine 150 m −12 %), über den Blöcken wie `south_city_test`; mit zwölf Spielern × 80 Einheiten 17–25 FPS gegen 21–25 FPS von `bench_large` auf `test_large`; hochgerechnet auf den M1 Max etwa 75–90 FPS in der langsamsten Ansicht [nicht dort gemessen]. Nichts ausgedünnt. Der Puffer der Shader-Instanzvariablen lief mit zwölf Armeen über (1 130 Fehlermeldungen): wieder 1 048 576 (Entscheidung 18), danach keine Meldung.
- **KI-Turnier** (`docs/AI.md`): 6 gegen 6 normal 40 % Nordwest (10 entschieden), schwer 57 % (7), 3 gegen 3 normal 50 % (16), 1 gegen 1 normal 62 % (13), schwer 25 % (4 entschieden, 6 Zeitabläufe); Partien 17–26 min. Anders als auf `test_huge_city` (143) treffen sich die zwölf KIs: die Brücken führen beide Teams an dieselben Stellen; zwei mitgeschriebene 6-gegen-6-Partien: die Teams kommen über die Brücken, der Kampf sammelt sich in der Innenstadt und am Westufer, nicht an einer Brücke; Stillstand entsteht, wenn Armeen zu Hause warten oder Reste zwischen den fernen Lagern wandern (mit deutschen Armeen 8 von 10 Zeitabläufe); Karte nicht für den Ausgleich verändert.
- **LAN**: `LAN_MAP=ochre_city LAN_CLIENTS=3 LAN_COMPUTERS=8 LAN_MISSION= just lan-selftest`: Lobby mit zwölf Plätzen, vier Instanzen, bestanden (6,7–6,8 s vom Start in der Lobby bis zum ersten Tick).
- `just check` grün (887 Tests, 6 übersprungen, und die Python-Prüfungen) und `just selftest` grün (Flow, Fahrer, Geschützbedienungen, Boote; im Log nur der alte Fehler „Invalid polygon data“ aus `hud/state_marks.gd` → `hud_icons.gd`, 64-mal); **Golden Hash unverändert** (keine Regel geändert).
- **Bilder**: Stufe 1 `build/ochre_city/stage1/`, Stufe 2 `build/ochre_city/stage2/`, Stufe 3 `build/ochre_city/stage3/`, Abschluss `build/ochre_city/stage4/` (je `compare_*.png` neben der Vorlage, `compare_plan.png` Draufsicht aus den Kartendaten), Sicht `build/ochre_city/sight/`.
- **Offen**: 6 gegen 6 mit deutschen Armeen meist Zeitablauf (Reste finden die fernen Lager nicht; KI, nicht umgebaut); 1 gegen 1 normal 62 % Nordwest und schwer 25 % Nordwest bei kleinen Reihen (Ost-Vorteil seit 136 außerhalb der Karte, Karte nicht verbogen); Brückensprengung, die die Karte teilt (bis 104 ms in einem Tick, wie in 143); Wegsuche mit zwölf Spielern jeden Tick am Budget; Sicht vom Parkhügel durch die Kuppe und die Spielsicht begrenzt (über Innenstadt und Schleife sieht man nicht); Brücken schmaler als Achse (35 m) und Allee (40 m); von ganz oben (Übersichtsbild) blendet die Darstellung Bäume und Häuser aus, die Wälder sind dort nicht zu sehen; Bildrate nur auf dem M1 gemessen; Vorlage zeigt das Südostviertel dichter (Gartenstadt mit Dichte 0,45 wegen der Gebäudegrenze); Fehler in `tools/ensure-imported.sh` (Dateien mit zwei Endungen wie `.bptc.ctexarray`: die `.md5`-Datei wird nicht gefunden, das Skript bricht mit `set -e` ab, sobald ein Bild neuer ist als seine importierten Daten), hier nicht behoben.
