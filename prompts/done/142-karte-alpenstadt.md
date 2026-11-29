# Prompt 142 – Karte nach Bildvorlage: Alpenstadt (Stadt am Bergfluss, 3 gegen 3)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Die Prompts
> 134 (Großstadthäuser, `[[city_block]]`) und 141 (Dom, Laubenhäuser,
> Bergfestung, `[[airfield]]`, `[[rail_yard]]`, Bogenviadukt) sind erledigt
> (`prompts/done/134-*`, `prompts/done/141-*`). Empfohlen nach 115 (lange
> Brücken), 132 (Serpentinen-Auffahrten, Fahrprobe) und 139 (Villenviertel mit
> Gärten). Lies zuerst `CLAUDE.md`, dann diese Prompts und
> `prompts/done/088-karten-nach-bildvorlagen.md` ganz, in `docs/MAPS.md` „Maps from
> picture sketches (prompt 088)“ ganz (besonders `[[river]]`, `[[crossing]]`,
> `[[hill]]`, `[[wood]]`, `[[road]]`, `[[rail]]`, `[[square]]`, `[[city_block]]`
> und die Zusammenstellungen aus 141), „Bridges“; die Karten `river_city` und
> `desert_lagoon` (sechs Starts) als Muster; in `docs/ARCHITECTURE.md` Sicht,
> indirektes Feuer, Wegfindung, „Destruction“; `data/scale.toml` (`[range]`),
> `crates/cli/src/gen_sketch.rs`, `docs/AI.md`, `docs/PERFORMANCE.md`. Sind die
> Prompts 136 oder 138 (Stadtkarten Eisenturm, Uhrturm) erledigt, auch deren
> Ergebnis: dort gefundene Lösungen (Boulevards, Ufermauern, Blockdichte,
> Bildrate) übernehmen.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/alpenstadt/alpenstadt.webp`. Genau ansehen. Ein mit KI erzeugtes
> Bild, das eine Stadt im Alpental zum Thema hat, aber nicht lagegetreu ist. Der
> Titelkasten nennt 6 Spieler und 4 km × 4 km, das Bild ist aber breiter als
> hoch; der Maßstabsbalken ist unstimmig und wird ignoriert. Die Karte ist eine
> **frei erfundene Stadt** mit neutralem Namen; der Ortsname aus dem Titelkasten
> erscheint nicht in Karte, Markern oder Menüs.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Karte `alpine_city` (im Spiel „Alpenstadt“ / „Alpine city“) für **sechs
Spieler, 3 gegen 3** (Team West gegen Team Ost; auch 2 gegen 2 und 1 gegen 1):
eine Stadt in einem Alpental, durch die ein schneller Bergfluss in einem großen
Bogen läuft, mit sieben Brücken, einer Festung auf einem Felshügel, einem
Flugplatz, einer Altstadt um einen Dom, einem Bahnhof mit Gleisfeld und Bergen
an den Rändern. **Bewusst unsymmetrisch**; das Gleichgewicht kommt aus Ausgleich
(wie Prompt 125 und 140).

Die Vorlage zeigt:

- einen **türkisfarbenen Bergfluss**: von Westen in der Südhälfte herein, dann
  schräg nach Nordosten durch die Mitte, dann am Nordrand nach Osten hinaus;
  Ufermauern in der Stadt, Baumreihen, weißes Wasser an den Brücken;
- **sieben Brücken**: zwei im Westen, drei auf der schrägen Mittelstrecke, zwei
  im Nordosten;
- eine **Festung mit Kirchturm** auf einem Felshügel in der Nordmitte, mit
  Serpentinenweg;
- **Schneeberge** in der Nordwestecke, bewaldete Berge mit Felsen am Südrand;
- einen **Flugplatz** im Westen (Rollbahn, Grasfläche, Halle, Turm);
- die **Altstadt** östlich der Mitte: dichte Blöcke mit roten Dächern um einen
  Platz mit einem **Dom mit zwei Türmen**;
- einen **Bahnhof mit breitem Gleisfeld** östlich der Altstadt, die Strecke
  läuft nach Süden und steigt über **Bogenviadukte** in die Berge;
- lockere Viertel und Parks auf beiden Ufern, Wald an den Hängen;
- **sechs Lager**: Nordwest, West, Südwest, Nordost, Ost, Südost; **acht
  Sterne** als Ziele.

**Stand 1944:** Stadion, Autobahnkreuz, Kreisverkehre und der moderne
Kontrollturm der Vorlage gab es so nicht. Dafür: Güterbahnhof mit Lagerhäusern
statt des Stadions, eine Bergstraße und die Bahnstrecke auf Viadukten statt der
Autobahn, Flugleitungsbau der 1930er Jahre.

Die Vorlage ist nur Vorbild für Anordnung und Wirkung.

## 2. Größe, Relief, Spielerzahl

- **4,0 km × 2,664 km** (Seitenverhältnis der Vorlage, Breite am Höchstmaß,
  Vielfache von 4 m), Biom `forest`, Wetter klar. Halten Bildrate oder Wegsuche
  das nicht im Budget (`docs/PERFORMANCE.md`), auf 3,6 km × 2,4 km verkleinern
  (alle Maße mit 0,9) und festhalten.
- **Relief** (Höhen über dem Domplatz): Talboden fast eben, leicht zum Fluss
  geneigt; Festungshügel 80 m; Berge am Nordwest- und Südrand 200 m und mehr,
  **unpassierbar** ab dem Hangfuß (Fels und Steilwald), mit hellen Schneekuppen
  in der Nordwestecke (Look aus Prompt 122 verwenden, falls erledigt; sonst
  heller Fels und als offener Punkt). Bewaldete Vorberge 30–60 m im Südwesten
  und Südosten, befahrbar über Waldstraßen.
- **Sechs Spieler:** Die Simulation trägt das (`desert_lagoon` hat sechs
  Starts). Prüfen, dass Menü, Lobby, LAN, KI-Turnier und Farben sechs Spieler
  auf dieser Karte anbieten; Lücken dort schließen, wo es eine Zeile ist, sonst
  als offenen Punkt melden.

## 3. Aufbau

Richtwerte in Metern (x nach Osten, y nach Süden, Mitte 0/0), aus der Vorlage
abgegriffen. Die Session übernimmt die Werte und glättet sie nach den
Stufenbildern.

- **Fluss** als `[[river]]`, etwa 100 m breit, schnell, **nirgends zu
  durchwaten**: Westrand (−2000, 150) → (−1600, 250) → (−700, 300) → (−350, 220)
  → (−230, 60) → (−50, −100) → (80, −220) → (220, −400) → (340, −560) →
  (560, −860) → (720, −940) → (1000, −940) → (1230, −810) → (1650, −680) →
  Ostrand (2000, −680). In der Stadt **Ufermauern** mit Uferstraßen und
  Baumreihen, außerhalb Kiesbänke und Auwald.
- **Sieben Brücken** (`[[crossing]]`, achsparallel; die schräge Mittelstrecke
  wird an jeder Brücke kurz gerade geführt): Nord-Süd bei (−1600, 250) und
  (−700, 300); West-Ost bei (−230, 60), (80, −220) und (340, −560); Nord-Süd
  bei (720, −940) und (1230, −810). Mit Prompt 115 Brücken über die volle
  Breite, sonst verengt der Generator das Wasser wie bisher (als Entscheidung
  festhalten). Brücken sind sprengbar; weil es keine Furten gibt, prüfen, dass
  nach dem Sprengen aller Brücken kein Spieler ohne Ziele dasteht (Abschnitt 4).
- **Zwei Landmassen:** das **Nordwestland** (nördlich und westlich des Flusses,
  dazu ein etwa 400 m tiefer Streifen am Nordrand bis zum Ostrand) und das
  **Südostland** (alles Übrige).
- **Festungshügel** in der Nordmitte um (−200, −1050), etwa 620 m × 440 m, 80 m,
  **Felswände nach Süden und Osten**, Wald nach Norden. Oben die **Bergfestung**
  (141) mit Ringmauer, Türmen, Wohnbau und Kapelle. Eine **Serpentinenstraße für
  alle Fahrzeuge** von Westen (Fuß bei (−550, −800)) durch den Torbau in den
  Hof und ein zweiter Fahrweg nach Norden hinunter, dazu ein Steig für
  Infanterie von Süden. Steigung und Breite aus den Regeln der Wegfindung
  ablesen (nicht raten); Auffahrt aus 132 verwenden, falls erledigt.
- **Flugplatz** (`[[airfield]]`) im Westen: Rollbahn West-Ost von (−1550, −230)
  bis (−500, −230), 50 m breit, Grasfläche darum etwa 1200 m × 350 m; Vorfeld,
  zwei Hallen, Flugleitungsbau und Baracken südlich davon um (−860, −60). Die
  größte offene Fläche der Karte.
- **Altstadt** östlich der Mitte, zwischen Mittelstrecke und Bahnhof: **Domplatz**
  bei (470, 30), **Dom** an seiner Westseite bei (340, −100), Laubenhäuser in
  geschlossenen Zeilen, Blöcke (`[[city_block]]`, Fassadenfamilie „Alpenstadt“,
  drei bis fünf Geschosse) auf etwa 900 m × 900 m, enge Gassen und drei breite
  Straßen zu den Mittelbrücken; ein großer Hofbau (Kloster oder Residenz) mit
  Garten bei (580, −230).
- **Flussbogen-Viertel** im Nordosten zwischen Nordstrecke und Altstadt: Blöcke
  um einen runden Park bei (800, −630).
- **Bahnhof** (`[[rail_yard]]`): Gleisfeld von (900, 450) nach (1450, −550),
  etwa 150 m breit, acht bis zehn Gleise, Bahnsteige mit Dächern, Empfangsgebäude
  zur Altstadt hin bei (1050, −150), Lokschuppen und Stellwerk am Nordende,
  **Güterbahnhof mit Lagerhäusern** am Südende um (1050, 400) (statt des
  Stadions). Straßen queren das Gleisfeld an zwei Stellen (eine Unterführung
  bzw. Brücke, ein Übergang).
- **Bahnstrecke und Bergstraße nach Süden:** Die Strecke verlässt den Bahnhof
  nach Süden, schwenkt nach Westen und steigt auf einem **Bogenviadukt** von
  etwa (900, 700) über (300, 900) zum Südrand bei (−50, 1332); ein zweiter Ast
  auf einem Viadukt von (700, 600) nach Osten zum Ostrand bei (2000, 250). Unter
  den Viadukten führen Straßen durch (benannte Durchfahrten). Eine Bergstraße
  vom Platz bei (670, 520) nach Süden zum Südrand.
- **Westviertel am Nordufer** zwischen Flugplatz, Festungshügel und Fluss:
  lockere Blöcke, Einzelhäuser und ein Park bei (−370, −540); ein Kasernen- oder
  Schulbau am Hangfuß.
- **Südwestviertel** am Südufer um (−1250, 470): Einzelhäuser und kleine Blöcke
  an einer Uferstraße; südlich davon Wald und Vorberge.
- **Südviertel** um einen Park bei (470, 630); **Nordostsiedlung** auf dem
  Nordstreifen um (1500, −1100) mit Gärten und Feldern; **Gewerbe** (Lagerhallen,
  Werkstätten) im Osten um (1550, 150).
- **Straßen:** Uferstraßen beiderseits; eine **Talstraße** am Nordufer vom
  Westrand über den Flugplatz und das Westviertel zur Brücke (720, −940) und
  weiter über den Nordstreifen zum Ostrand; eine **Südstraße** vom Westrand
  durch das Südwestviertel zur Altstadt und weiter am Güterbahnhof vorbei zum
  Ostrand; Querstraßen über jede Brücke; Waldstraßen zu den Lagern. Hauptstraßen
  etwa 20–25 m breit, Gassen 10–12 m.
- **Wald** an allen Hängen und um die Lager, Auwald am Fluss außerhalb der
  Stadt.

## 4. Spiel: 3 gegen 3, unsymmetrisch und ausgeglichen

- **Starts** (60 m eben und frei, auf Lichtungen bzw. Plätzen mit Baracken als
  Kulisse):
  - **Team West:** Nordwest (−1270, −940), West (−1780, −110), Südwest
    (−1480, 720);
  - **Team Ost:** Nordost (1520, −1120), Ost (1750, −190), Südost (1550, 720).
  Spieler 0, 2, 4 sind Team West, Spieler 1, 3, 5 Team Ost (nach dem Muster der
  anderen Skizzenkarten; Reihenfolge so, dass 1 gegen 1 West gegen Ost und 2
  gegen 2 West und Südwest gegen Ost und Südost ergibt).
- **Jedes Team steht auf beiden Ufern:** West hat zwei Lager im Nordwestland und
  eines (Südwest) im Südostland; Ost hat zwei im Südostland und eines (Nordost)
  auf dem Nordstreifen des Nordwestlands. Die Front läuft also nicht am Fluss
  entlang, sondern quer von der Festung über die Mittelbrücken zur Altstadt und
  nach Süden; der Fluss trennt die Verbündeten. Die Brücken im Westen und
  Nordosten sind Nachschubwege im eigenen Hinterland, die drei Mittelbrücken
  sind umkämpft.
- **Versorgungspunkte** (neun): Festung (−185, −1050); Park im Westviertel
  (−370, −540); Flugplatz (−860, −60); Mittelbrücke (−230, 60), umkämpft;
  Domplatz (470, 30); Park im Flussbogen (800, −630); Bahnhof (1290, −300);
  Südwestviertel (−1250, 470); Südpark (470, 630).
- **Was jede Seite hat:**
  - **West:** Flugplatz (offen, schnelle Wege, kaum Deckung), den kürzeren Weg
    zur Festung, weniger Häuser;
  - **Ost:** Altstadt, Dom und Bahnhof (viel Deckung, kurze Wege), dafür die
    Festung über sich und den Fluss im Rücken der Altstadt.
- **Ausgleich prüfen:** Fahrzeit vom nächsten Lager jedes Teams zur Festung, zur
  Mittelbrücke und zum Domplatz in einer Tabelle (`docs/MAPS.md`); weicht eine
  Seite um mehr als 20 % ab, Wege oder Ziele verschieben. Mit allen Brücken
  gesprengt behält jeder Spieler mindestens zwei erreichbare Ziele.
- **Reichweiten** (indirekt 1/8): Tabelle wie in Prompt 123: Was erreichen
  Geschütze von der Festung, vom Flugplatz, vom Bahnhof, aus den Lagern? Ziel:
  Von der Festung liegen Mittelbrücken und Domplatz in Reichweite leichter
  Haubitzen, kein Lager der Gegenseite.
- **KI-Turnier mit vertauschten Seiten**, Ziel höchstens 60 % für eine Seite.
  Stellschrauben: Lage der Ziele, zweite Zufahrt zur Festung, Deckung am
  Flugplatz (Splitterwälle, Baracken), Lage der Starts. Was verstellt wurde, in
  den Entscheidungen festhalten.

## 5. Stufen

**Stufe 1 – Gelände, Fluss, Verkehr:** `data/map_sketches/alpine_city.toml` mit
Relief, Bergen, Fluss, Brücken, Straßen, Bahn mit Viadukten, Flugplatz, Starts
und Zielen, erzeugt mit `just gen-sketch alpine_city`; Bilder aus dem Spiel.
Bestehende Skizzenkarten müssen Bit für Bit gleich bleiben.

**Stufe 2 – Bebauung:** Festung, Altstadt mit Dom, Blöcke, Bahnhof,
Güterbahnhof, Viertel, Parks, Wald.

**Stufe 3 – Prüfen und Abschluss:**

- `just map-check alpine_city`, `just map-reach alpine_city`: alle Starts und
  Ziele für Fahrzeuge erreichbar, Berge und Felswände für alle zu, keine Blöcke
  im Wasser, auf Straßen oder Gleisen.
- **Fahrprobe**, als Test: der schwerste Panzer und ein Zugmittel mit gezogenem
  Geschütz die Serpentine zur Festung hinauf und über den Nordweg hinunter;
  Durchfahrten unter den Viadukten; Querung des Gleisfelds.
- **Sichtprüfung:** Sichtfeld-Bilder von der Festung, vom Domplatz, von der
  Mittelbrücke, vom Flugplatz und vom Bahnhof.
- **Reichweitenprüfung** mit Test oder Werkzeug (aus 123, falls vorhanden).
- **Zerstörungsprobe:** Beschuss der Altstadt, des Doms und eines Viadukts;
  Wege und Sicht stimmen danach, die Wegsuche bleibt im Zeitbudget.
- **Bildrate und Wegsuche** in jeder Ansicht mit sechs Spielern
  (`docs/PERFORMANCE.md`); reicht das Budget nicht, Randviertel ausdünnen oder
  die Verkleinerung aus Abschnitt 2.
- **KI-Turnier** 3 gegen 3, 2 gegen 2 und 1 gegen 1, auch mit vertauschten
  Seiten, Ergebnis in `docs/AI.md`: Arbeiten die drei KI-Spieler eines Teams
  über den Fluss hinweg zusammen, kommen sie über die Brücken, kämpfen sie um
  Festung und Altstadt? Probleme als offene Punkte; die KI nicht umbauen.
- `just selftest`, `just lan-selftest` (Lobby mit sechs Plätzen auf dieser
  Karte), Menüname und Übersetzung, Eintrag in der Tabelle der Skizzenkarten in
  `docs/MAPS.md` mit Fahrzeit- und Reichweitentabelle, Test wie bei den anderen
  Skizzenkarten (zweimal erzeugt, gleiche Dateien). `just check`. Der Golden
  Hash ändert sich nicht (neue Karte; die Regeln kamen mit 134 und 141); wenn
  doch, Ursache finden.

## 6. Nicht Teil dieses Prompts

- Eine lagegetreue Karte der echten Stadt nach Geodaten (`tools/geo_import.py`,
  Muster Prompt 127); das wäre ein eigener Prompt.
- Flugplatz als Regel (Bonus für Luftunterstützung), startende Flugzeuge, Züge.
- Schnee im Tal, Wintervariante (über `base` in der Skizze nachzuholen), Föhn
  oder Nebel als Wetter.
- Eine Mission oder ein geschichtliches Szenario; die Karte ist freies Gefecht.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | 4,0 × 2,664 km (nicht verkleinert), Biom `forest` ohne Look, klar | Wegsuche im Budget (Planungsticks 4,4 ms wie `taunus_fever`), Bildrate auf dem Mac mini relativ zu `taunus_fever` vergleichbar (`docs/PERFORMANCE.md`). Ohne Look setzt der Berg-Look aus Prompt 060 Schnee über 80 % des Reliefs (hier 242 m): nur die Nordwestgipfel werden weiß. Der Look `vivid` aus 122 hätte mit seiner festen Schneegrenze (95 m) auch die Südberge und rote Dachtönung gebracht. |
| 2 | Generator: Relief einer Skizzenkarte bis 300 m (statt 250 m), eine Zeile; alle anderen Skizzenkarten Bit für Bit gleich | Schneegipfel über Bergen von 200 m: die Südberge (etwa 200 m über dem Tal) müssen unter 80 % des Reliefs bleiben, die Nordwestgipfel darüber (Relief 293 m, 5-mm-Höhenstufen). |
| 3 | Berge: Felswand-Mesa am Hangfuß (Nordwest 40 m, Süd 35 m; Schutt und 180-%-Fels, für alle zu), darüber breite Kuppen (`[[hill]]`) und Felsgipfel (`peak`); Nadelwald bis zur Baumgrenze bei etwa 205 m (aus den Höhen berechnet), darüber Fels und Schnee | Der erste Entwurf mit Mesa-Stufen (70/135/205 m) sah wie eine Treppe aus (Stufe-1-Bilder); Bäume standen auf den Schneegipfeln. |
| 4 | Fluss 100 m, drei Stücke: Stadtstrecke (x −1 470 … 1 480) mit Ufermauern, West- und Oststrecke mit Ufern, Sand, Weiden und Birken-Auwald; Ecken als Kreisbögen von 90 m, an jeder Brücke etwa 130 m gerade quer zur Brückenachse; Stromschnellen auf sechs Strecken | Prompt („Ufermauern in der Stadt, außerhalb Kiesbänke und Auwald“, „an jeder Brücke kurz gerade“); die schräge Mittelstrecke wird dadurch eine Treppe. |
| 5 | Sieben lange Steinbrücken (`stone_long`, je sechs Bögen), Wasser nicht verengt; in der Stadt Deck 0,5 m über der Kaimauer, Uferstraßen 76 m von der Flussmitte (19 m hinter der Mauer, Baumreihe auf der Promenade) | Prompt 115 ist erledigt. Bei 62 m schnitten die Rampen der Brücken die Uferstraße an jedem Brückenkopf; durch die Lücke berührte der Block dahinter das Wasser und wurde kein Block (alle Blöcke an Brückenköpfen fehlten). |
| 6 | Festungshügel: Plateau 280 × 160 m um (−190, −1 010), 80 m, Hang 36 % (`slope_grade`), Felswand über die ganze Höhe im Sektor Ostnordost bis Südsüdwest (`cliff_m = 80`: davor bleibt der Boden eben, dort stehen die Kaserne und die Stadt), Wald und Steinreihen (`stop_vehicles`) auf den offenen Hängen West und Nord | Mit 36 % (unter 60 % auch schräg zum Wegraster) braucht ein 80-m-Hügel 222 m Hang je Seite; die Felswand nimmt Süd und Ost keinen Platz weg. Der Hangfuß reicht im Norden bis 20 m an den Kartenrand. |
| 7 | Serpentine West: vier Schenkel entlang der Höhenlinien, drei Kehren 45 m auseinander, Bett 20 m, 722 m mit 11,1 %; Nordweg: drei Schenkel, 685 m mit 11,7 %, zum Nordrand und über die Nordrandstraße auf den Nordstreifen; Steig für Infanterie als Holzstufen über den offenen Südwesthang | Steigung aus `[slope]` (unter 60 % befahrbar, 2 % Tempo je 1 % Steigung), Bett und Kehrenabstand wie 132/140. Im ersten Entwurf endeten Serpentine und Nordweg in derselben Plateauecke; ihre Schnittwände sperrten beide, Panzer fuhren außen herum über den Nordweg (Fahrprobe). Der Nordweg ist die zweite Zufahrt (Nordostlager). |
| 8 | Festung: `[[castle_ruin]] intact`, Ring etwa 200 × 100 m (Vorlage größer), Tor in der Westmauer | Beide Fahrwege enden davor; das Plateau braucht rundum 35–50 m Platz für die Plateaustraße und die Aussicht. |
| 9 | Flugplatz: Rollbahn (−1 550, −230) – (−500, −230), Vorfeld (−860, −165) 300 × 70 m, zwei Hallen, Flugleitungsbau, sechs Baracken, Zaun 150 m von der Rollbahn; Versorgungspunkt (−860, −30) | Prompt; der Prompt-Punkt (−860, −60) liegt auf den Baracken. |
| 10 | Bahnhof: zehn Gleise, drei Inselbahnsteige; erstes Gleis (Bahnhofsseite) von (800, 420) bis (1 350, −580), etwa 70 m westlich der Prompt-Mittellinie, damit Gleise, Schuppen und Lagerhäuser zusammen etwa 150 m breit sind; Empfangsgebäude bei (1 120, −185); Stellwerk eigens am Nordende (die Zusammenstellung setzt es ans Güterende); beide Querungen ebenerdig | Eine Unterführung oder Brücke über Gleise wäre eine zweite Ebene je Wegzelle (offen wie das Straßenviadukt in 141); Gleise sind offenes Gelände. |
| 11 | Viadukte: Hauptstrecke über das Tal der Bergstraße (Senke 8–12 m) von (845, 790) bis (420, 905), Abzweig erst ebenerdig bis (1 340, 495), dann auf Bögen über ein Bachtal auf die Vorberge am Ostrand; Straßen kreuzen nur unter Bögen | Ein Bogen braucht mindestens 8,5 m unter dem Gleis; wo weniger, legt der Generator einen Damm (1:2), der schräg zum Wegraster für Fahrzeuge zu ist. Ein durchgehendes Viadukt über ebenem Boden wäre zur Hälfte Damm geworden. |
| 12 | Altstadt aus `[[city_quarter]]` (Gassen 11 m, drei Hauptstraßen 20 m), alle Blöcke um den Domplatz mit Laubengang auf allen Fronten; Dom auf dem gepflasterten Platz mit Front nach Osten; schmale Altstadthäuser (`env_house_arcade`) nicht verwendet | Häuser der Blöcke werden ohne Überlappungstest gesetzt: der Dom muss auf Pflaster stehen. Eine Zeile schmaler Häuser an der Hauptstraße wäre unter die Blöcke gefallen. |
| 13 | Versorgungspunkt Mittelbrücke auf dem Brückendeck (wie `clock_tower`) | Prompt. |
| 14 | Ausgleich nach der Summe der Fahrzeiten zu Festung, Mittelbrücke und Domplatz (Regel aus 088): West 688 s, Ost 801 s (16 %); je Ziel weichen die Seiten gewollt ab | Der Prompt gibt dem Westen den kürzeren Weg zur Festung und dem Osten die Altstadt; die Mittelbrücke liegt 1,6 km vom West- und 2,0 km vom Oststart. |
| 15 | Spielerreihenfolge 0 West, 1 Ost, 2 Südwest, 3 Südost, 4 Nordwest, 5 Nordost | 1 gegen 1 West gegen Ost, 2 gegen 2 mit Südwest und Südost, 3 gegen 3 mit den Nordlagern (Prompt). |
| 16 | LAN-Selbsttest: Variable `LAN_MAP` in `tools/lan-selftest.sh`, und `lan_self_test.gd` prüft im Teamspiel mindestens vier statt genau vier Spieler (je eine Zeile) | Menü (`MAX_PLAYERS = 6`), Lobby (ein Platz je Start), Steam, Turnier (`--teams 3v3`) und Farben (je Team) boten sechs Spieler schon; der LAN-Test kannte nur `twin_meadow` mit vier Spielern. Mit sechs Plätzen besteht `desert_lagoon`; auf `alpine_city` füllt sich die Lobby, beide laden, dann bricht die Verbindung ab („peer disconnected“), ebenso auf `battery_heights` (4 × 4 km, älter): offener Punkt (vermutlich das ENet-Zeitlimit von 3–10 s gegen das blockierende Laden großer Karten, nicht untersucht; `taunus_fever` mit 3,6 km besteht). |
| 17 | Wasser blau wie im Biom `forest`, nicht türkis | Eine türkise Farbe bräuchte einen eigenen Look (neues Preset); offener Punkt. |

## Ergebnis (29.11.2026)

- Karte `alpine_city` („Alpenstadt“ / „Alpine city“), 4,0 × 2,664 km, sechs Spieler (3 gegen 3, auch 2 gegen 2 und 1 gegen 1), Skizze `data/map_sketches/alpine_city.toml`, geschrieben von einem Entwurfsskript der Session (`build/alpine_city/design/`, nicht im Repo; die Skizze ist wie jede andere von Hand änderbar). Etwa 1 480 Stadthäuser der Alpenstadt-Familie in 85 Blöcken, 330 Villen, 55 600 Bäume.
- Generator: Relief einer Skizzenkarte bis 300 m (vorher 250 m); alle anderen Skizzenkarten Bit für Bit gleich (Zweimal-Test über alle Karten). Sonst nur die Tabellen aus 115, 129, 134, 139 und 141.
- Tests: `alpine_city_has_its_buildings_and_ways`, `alpine_city_drive_test` (Jagdtiger Serpentine 163 s / Nordweg 132 s, Sd.Kfz. 251 mit leFH 18 161 / 128 s, unter beiden Viadukten durch; Panzer IV vom nächsten Lager: Festung West 307 s / Ost 448 s, Mittelbrücke 157 / 207 s, Domplatz 224 / 146 s, Summe 688 / 801 s), `alpine_city_without_bridges` (jeder Start behält drei bzw. fünf Ziele), `alpine_city_shelling` (Viaduktbogen über der Bergstraße fällt, Domturm fällt, Brand in der Altstadt), `alpine_city_ranges`; Karte im Zweimal-Test. `just check` (866 Tests und die Python-Prüfungen) und `just selftest` grün auf dem Mac mini (im Selbsttest-Log 65-mal der alte Fehler „Invalid polygon data“ aus `hud/state_marks.gd` → `hud_icons.gd`, nicht aus diesem Prompt); Golden Hash unverändert (keine Regel geändert).
- Messungen auf dem Mac mini (M1) neben `taunus_fever` auf derselben Maschine: Bildrate in jeder Ansicht im selben Bereich (nah 20,0 gegen 20,3, Mitte 16,9 gegen 16,5, Übersicht 21,5 gegen 19,1 FPS); Wegsuche Planungsticks 4,4 ms (beschossen 4,5 ms) gegen 4,2 ms (`docs/PERFORMANCE.md`). KI-Turnier: 3v3 normal 38 % West (56 entschieden), 3v3 schwer 52 %, 2v2 normal 50 %, 1v1 normal 58 %, 1v1 schwer 29 %; Karte nicht verändert (`docs/AI.md`). `LAN_MAP=alpine_city LAN_COMPUTERS=4 just lan-selftest` (sechs Plätze): Lobby mit sechs Plätzen gefüllt, beide laden, dann „peer disconnected“ (auch auf `battery_heights`; `desert_lagoon` mit sechs Plätzen besteht).
- Bilder: Stufe 1 `build/alpine_city/stage1/` (noch mit den ersten, treppenförmigen Bergen), Stufe 2 `build/alpine_city/stage2/`, Abschluss `build/alpine_city/final/` (`compare_*.png` neben der Vorlage), `build/alpine_city/final_sheet.png`, Sicht `build/alpine_city/sight_sheet.png`.
- Offen: 3v3 normal ostlastig (62 % Ost, 2 Punkte über dem Ziel; der Nordostspieler zieht ohne Brücke am Nordufer zur Hauptarmee; nicht über die Karte ausgeglichen, weil nicht klar ist, ob es an der Karte oder an der KI liegt; Vorgabe: nur klar kartenbedingte Ungleichgewichte ändern) und 1v1 schwer ostlastig (wie 136/138/140, außerhalb der Karte); KI nimmt Festung, Serpentine und Höhen nicht; LAN-Selbsttest auf 4-km-Karten bricht nach dem Laden ab (auch `battery_heights`); Wasser blau statt türkis (eigener Look); Unterführung unter dem Gleisfeld und befahrbares Straßenviadukt (zwei Ebenen je Wegzelle); Sicht von der Festung durch die Spielsicht (250 m) begrenzt; Bildrate nur auf dem M1 gemessen; die Stufe-1-Bilder zeigen noch die ersten Treppenberge.
