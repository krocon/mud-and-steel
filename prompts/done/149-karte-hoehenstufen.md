# Prompt 149 – Karte nach Bildvorlage: Höhenstufen (kleiner Alpenpass, drei Ebenen, Tunnel, vier Spieler)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Prompt 148
> (Tunnel: `[[tunnel]]`, Regeln, Portale) ist erledigt (`prompts/done/148-*`).
> Empfohlen nach 132 oder 133 (Auffahrten entlang einer Weglinie, Fahrprobe),
> 129 (gestufte Höhen) und 139 (Burg- und Ruinenteile). Lies zuerst `CLAUDE.md`,
> dann `prompts/done/148-*` und `prompts/done/088-karten-nach-bildvorlagen.md`
> ganz, in `docs/MAPS.md` „Maps from picture sketches (prompt 088)“ ganz
> (besonders `[[hill]]`, `[[mesa]]` falls vorhanden, `[[river]]`, `[[crossing]]`,
> `[[road]]`, `[[tunnel]]`, `[[village]]`, `[[wood]]`), „Bridges“, die
> Winterkarten `winter_town` und `winter_village` (Biom, Schnee als Gelände) und
> `mountain_pass` (Relief, Kamera und Sicht im Gebirge); in
> `docs/ARCHITECTURE.md` Sicht („Seeing downhill“), indirektes Feuer, Wegfindung
> an Hängen; `data/terrain.toml` (`max_grade_pct` 60 %, Steigungsfaktoren,
> Schnee), `data/vision.toml`, `data/scale.toml` (`[range]`),
> `crates/cli/src/gen_sketch.rs`, `docs/AI.md`, `docs/PERFORMANCE.md`.
>
> **Vorlage** (nicht im Repo, nur lesen):
> `docs/.vorlagen/hoehenstufen/hoehenstufen.webp`. **Der Nutzer legt das Bild
> dort ab**; fehlt es, nach der Beschreibung in Abschnitt 1 bis 3 bauen und das
> im Ergebnis sagen. Ein mit KI erzeugtes Bild „Alpenpass – Höhenstufen, 4
> Spieler“ mit Legende der drei Ebenen. Der Maßstabsbalken ist unstimmig und
> wird ignoriert.
>
> **Beschreibung des Nutzers** (gilt als Vorgabe): deutlich kompakter, **drei
> klar erkennbare Höhenebenen**. Ebene 1 – Tal: Hauptkampfzone mit Dorf,
> Versorgung und breiteren Panzerstraßen. Ebene 2 – Hochplateaus: zwei große
> seitliche Plateaus mit Ruinen und mehreren Zufahrten. Ebene 3 – Gipfel:
> zentrale Höhenstellung mit Festung und Artillerieposition. Vier Startbasen,
> jeweils in einer Ecke; Tunnel durch Felsmassive; mehrere Brücken und
> Wasserfälle; Serpentinen als Panzerzufahrten; alternative Fußwege für
> Infanterie; Höhenvorteile für Artillerie und Aufklärung. Etwa 1 × 1 km, für
> schnellere 4-Spieler-Gefechte.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine kleine Winterkarte `height_steps` (im Spiel „Höhenstufen“ / „Height
steps“) für **vier Spieler, 2 gegen 2** (Team West gegen Team Ost; auch 1 gegen
1): ein verschneiter Passkessel mit drei Ebenen, zwei Tunneln und einem
Bergbach mit Wasserfällen. Kurze Wege, schnelle Gefechte; wer höher steht,
sieht mehr, kommt aber nur über Serpentinen oder durch den Berg dorthin.

Die Vorlage zeigt:

- einen **Gipfel mit Festung** oben in der Mitte, von einer Straße in
  Serpentinen umrundet;
- zwei **Hochplateaus mit Ruinen** links und rechts, mit Felswänden zum Tal;
- im **Tal** in der Mitte ein **Dorf mit Kirche**, darunter auf einer niedrigen
  Kuppe eine **Mine mit Förderturm** und Schuppen;
- einen **Bergbach** mit mehreren **Wasserfällen**, zwei **Bogenbrücken** und
  einer kleinen Brücke;
- **Tunnelportale** an beiden Plateaus (je eines talseitig, je eines zur
  Gipfelstraße hin);
- **vier Lager** auf Felskanzeln in den Ecken, ein Wachturm aus Holz;
- Felsmassive und Nadelwald im Schnee ringsum.

## 2. Größe, Symmetrie, Höhen

- **1,2 km × 1,0 km**, Biom Winter (wie `winter_town`), Wetter klar. Der Nutzer
  nennt etwa 1 × 1 km; die Vorlage ist breiter als hoch. Passen Serpentinen und
  Tunnel nicht in das Maß, bis 1,5 km × 1,0 km gehen und festhalten.
- **Spiegelsymmetrisch** an der Nord-Süd-Achse (West gegen Ost), (x, y) →
  (−x, y): Gipfel, Dorf, Mine und Bach liegen auf der Achse, die Plateaus und
  Lager links und rechts. Die Vorlage ist fast so gebaut (dort liegt der Bach
  rechts der Mitte; er wird auf die Achse gelegt).
- **Drei Ebenen**, klar gestuft und im Spiel auf einen Blick zu erkennen
  (Felswand zwischen den Ebenen, oben jeweils eben):

| Ebene | Höhe über dem Dorf | Was |
|---|---|---|
| 1 – Tal | 0 m (Bachbett bis −8 m) | Dorf, Mine, Brücken, breite Straßen (8–10 m, zwei Panzer nebeneinander) |
| 2 – Hochplateaus | +22 bis +26 m | je ein Plateau im Westen und Osten, etwa 300 m × 220 m, Ruinen |
| 3 – Gipfel | +45 bis +50 m | Kuppe etwa 200 m × 140 m mit Festung und Geschützstellung |

  Die Lager liegen auf Kanzeln bei etwa +12 m. Die Höhen sind so gewählt, dass
  Serpentinen mit reichlich Abstand zur Grenze von `max_grade_pct` auf die
  Fläche passen; die Session rechnet das nach (Länge der Auffahrt bei der
  gewählten Steigung) und passt Höhen oder Kartengröße an, nicht die Regel.
- **Felsmassive** zwischen und um die Ebenen sind unpassierbar; sie dürfen hoch
  sein (bis 80–100 m), soweit Kamera und Schatten das tragen (bei
  `mountain_pass` nachsehen und messen).

## 3. Aufbau

Richtwerte in Metern für 1,2 km × 1,0 km (x nach Osten, y nach Süden, Mitte
0/0). Beschrieben ist die **Westhälfte** und die Achse; die Osthälfte ist das
Spiegelbild. Die Session übernimmt die Werte und glättet sie nach den
Stufenbildern.

- **Gipfel** auf der Achse um (0, −360): Kuppe mit **Festung** (Ringmauer, Turm,
  zwei Bauten; Burgteile aus 139 bzw. 141, sonst vorhandene Steinhäuser und
  Mauern) und einer **Geschützstellung** davor auf einer ebenen Terrasse mit
  Blick ins Tal. **Zufahrten:** je eine **Serpentine für Panzer** von Westen
  (Fuß bei (−260, −330)) und gespiegelt von Osten; ein **Steig für Infanterie**
  aus dem Dorf die Südwand hinauf (Treppenweg, für Fahrzeuge zu schmal und zu
  steil).
- **Westplateau** um (−330, −120), etwa 300 m × 220 m, Felswand nach Osten und
  Süden zum Tal. Darauf **Ruinen** (Mauerreste, zwei Hüllen), Schnee, wenige
  Bäume. **Zufahrten:** eine **Serpentine vom Tal** (Fuß bei (−170, 40)), eine
  **Auffahrt vom Lager Nordwest** über den Nordrand, eine **Verbindung zur
  Gipfelstraße** im Norden; dazu ein **Fußweg** vom Dorf die Ostwand hinauf.
  Also drei Fahrwege und ein Fußweg.
- **Tunnel West** (`[[tunnel]]`, Straße, einspurig) **unter dem Westplateau**:
  vom talseitigen Portal Südwest bei (−500, 20) zum Portal Nord bei
  (−210, −270) an der Gipfelstraße, etwa 410 m. Er verbindet das Lager Südwest
  und das Tal auf kurzem, gedecktem Weg mit der Gipfelstraße, am Plateau vorbei.
  Über dem Tunnel liegt Fels bzw. das Plateau: prüfen, dass 148 das zulässt
  (eine Ebene je Ort). Trägt 148 kein begehbares Gelände über dem Tunnel, den
  Tunnel so führen, dass er nur unter der gesperrten Felsflanke des Plateaus
  läuft (Plateau entsprechend schmaler), und das festhalten.
- **Tal:** **Dorf** auf der Achse um (0, 0): Kirche, zehn bis zwölf Häuser
  beiderseits des Bachs, ein Platz. **Mine** auf einer niedrigen Kuppe (+6 m) um
  (0, 250): Förderturm (Modell aus 146, falls vorhanden; sonst ein einfacher
  Holzturm aus dem Baukasten bzw. Stellvertreter), Schuppen, Halde. Breite
  **Talstraße** von Lager Südwest über die Dorfbrücke zu Lager Südost, eine
  zweite Querstraße über die Mine.
- **Bergbach** auf der Achse, 12–18 m breit, schnell, in einem Bett mit
  Felsufern: entspringt in einem **Wasserfall** am Gipfelfuß bei (0, −230),
  fällt in zwei weiteren Stufen (bei (0, −110) und (0, 90)) durch das Dorf,
  teilt sich vor der Mine und läuft in zwei Armen mit je einem Wasserfall nach
  Südwesten (Rand bei (−260, 500)) und Südosten. **Für Fahrzeuge nur über
  Brücken**, für Infanterie zusätzlich an zwei flachen Stellen (Trittsteine
  oberhalb des Dorfs und unterhalb der Mine). Wasserfälle als Geländestufe mit
  Wasserbild (aus 122 oder 146, falls erledigt; sonst steile Stromschnelle und
  offener Punkt).
- **Brücken** (vorhandene Steinbrücke, `[[crossing]]` `stone`): **obere Brücke**
  der Gipfelstraße bei (0, −200), **Dorfbrücke** bei (0, 10), je eine Brücke
  über die beiden Arme bei (−170, 330) und gespiegelt. Vier Fahrbrücken; ein
  Holzsteg für Infanterie bei (0, 150).
- **Lager** auf Felskanzeln: Nordwest (−470, −340), Südwest (−470, 300), jeweils
  mit **zwei Ausfahrten** (Nordwest: zur Gipfelstraße und hinab zum Westplateau;
  Südwest: zur Talstraße und zum Tunnelportal). Ein hölzerner Wachturm als
  Kulisse.
- **Wald und Fels:** Nadelwald im Schnee auf allen Hängen, die nicht Wand sind,
  Felsblöcke; tiefer Schnee abseits der Straßen (Gelände `snow`, langsamer).

## 4. Spiel

- **Starts** (60 m eben und frei; wenn 60 m auf der Kanzel nicht passen, das
  kleinste Maß der vorhandenen kleinen Karten nehmen und festhalten): Team West
  Nordwest (−470, −340) und Südwest (−470, 300); Team Ost gespiegelt.
  Spielerzuordnung wie bei den anderen Skizzenkarten (Team 0 West: Spieler 0,
  2; Team 1 Ost: 1, 3). 1 gegen 1 nutzt Südwest gegen Südost.
- **Versorgungspunkte** (fünf): Dorf (0, 0) und Mine (0, 250) im Tal;
  Westplateau (−330, −120) und Ostplateau (330, −120); Gipfelfestung (0, −360).
  Tal und Gipfel sind umkämpft, die Plateaus liegen näher am eigenen Team.
- **Was die Ebenen bedeuten** (jede Aussage in Stufe 3 mit Bild oder Test
  belegen; trägt eine Regel sie nicht, als offenen Punkt melden statt die Regel
  zu ändern):
  - **Tal:** die meisten Ziele, die breitesten Straßen, von überall einzusehen.
  - **Plateaus:** Flankenstellung über dem Dorf; Sicht ins Tal, Deckung in den
    Ruinen; mehrere Zufahrten, also schwer zu sperren.
  - **Gipfel:** sieht alles und ist mit Geschützen von dort aus der stärkste
    Punkt, hat aber nur zwei Serpentinen und einen Steig. Auf einer Karte dieser
    Größe reicht fast jedes Geschütz überall hin; der Vorteil der Höhe ist die
    **Sicht** (Aufklärung für indirektes Feuer), nicht die Reichweite. Das mit
    der Reichweitentabelle zeigen.
  - **Tunnel:** der schnelle, gedeckte Weg vom Tal zur Gipfelstraße; einspurig,
    zu sprengen, mit einem Geschütz am Ausgang zu sperren.
  - **Fußwege:** Infanterie erreicht Plateau und Gipfel auf kürzerem Weg als
    Fahrzeuge und an Stellen, die kein Panzer deckt.
- **Fußwege technisch:** Wege, die nur Infanterie nimmt. Zuerst prüfen, was die
  Regeln hergeben (Größenklasse `Small` kommt durch schmale Lücken zwischen
  Felsen; gibt es je Bewegungsart verschiedene Steigungsgrenzen?), und den Steig
  damit bauen (schmale Rinne zwischen Felsblöcken, Stufen). Keine neue Regel.

## 5. Stufen

**Stufe 1 – Relief und Wege:** `data/map_sketches/height_steps.toml` mit den
drei Ebenen, Felsmassiven, Bach, Brücken, Straßen, Serpentinen, Fußwegen,
Tunneln, Starts und Zielen, erzeugt mit `just gen-sketch height_steps`;
Höhenbild und ein Schnitt West–Ost durch Plateaus und Tal sowie Nord–Süd durch
Gipfel, Dorf und Mine. Gleich danach die Fahrprobe (Stufe 3, erster Punkt).

**Stufe 2 – Bauten und Bewuchs:** Festung, Ruinen, Dorf, Mine, Lager, Wald,
Wasserfälle, Schnee.

**Stufe 3 – Prüfen und Abschluss:**

- **Fahrprobe, als Test:** Der schwerste Panzer und ein Zugmittel mit gezogenem
  Geschütz fahren jede Serpentine und jede Auffahrt hinauf und hinunter und
  durch beide Tunnel (sofern das Fahrzeug durch das Tunnelprofil passt; sonst
  nimmt es den Pass, auch das als Test); mit je einem gesperrten Weg bleibt
  jedes Ziel erreichbar; mit beiden Tunneln verschüttet ebenfalls. Infanterie
  nimmt jeden Fußweg, Fahrzeuge keinen. Fahr- und Gehzeiten in `docs/MAPS.md`.
- `just map-check height_steps`, `just map-reach height_steps`.
- **Symmetrietest:** unter Spiegelung gleiche Höhen, Gelände, Weggitter,
  Objektklassen, Tunnel und Weglängen.
- **Sichtprüfung:** Sichtfeld-Bilder vom Gipfel (Geschützstellung), von beiden
  Plateaukanten, vom Dorfplatz, von einem Tunnelportal, aus einem Lager.
- **Reichweitentabelle** (indirekt 1/8) in `docs/MAPS.md`.
- **Kamera und Darstellung:** Auf engem Raum stehen hohe Felsen neben tiefem
  Tal; prüfen, dass Einheiten im Tal und hinter Felsen sichtbar und anwählbar
  bleiben (Regel für verdeckte Einheiten), in jeder Zoomstufe und Drehung;
  Bilder.
- **Bildrate und Wegsuche** in jeder Ansicht (`docs/PERFORMANCE.md`).
- **KI-Turnier** 2 gegen 2 und 1 gegen 1, Ergebnis in `docs/AI.md`: Nimmt die KI
  Tunnel, Serpentinen und Fußwege, besetzt sie Gipfel und Plateaus, wie lange
  dauert eine Partie (Ziel: deutlich kürzer als auf den 2-km-Karten)? Probleme
  als offene Punkte; die KI nicht umbauen.
- Menüname und Übersetzung, Eintrag in der Tabelle der Skizzenkarten in
  `docs/MAPS.md`, Test wie bei den anderen Skizzenkarten (zweimal erzeugt,
  gleiche Dateien). `just check`, `just selftest`. Der Golden Hash ändert sich
  nicht (neue Karte); wenn doch, Ursache finden.

## 6. Nicht Teil dieses Prompts

- Die große Passkarte für zwölf Spieler (Prompt 150).
- Neue Regeln für Höhe (Reichweitenbonus), Lawinen, Schneesturm, Glätte.
- Seilbahn, Bergbahn, Stollen in der Mine.
- KI-Verbesserungen für Tunnel und Höhenstellungen.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | Ohne Bildvorlage gebaut: `docs/.vorlagen/hoehenstufen/` war leer; Aufbau allein nach der Beschreibung des Nutzers und den Abschnitten 1–3; Stufenbilder nur aus dem Spiel | Prompt (fehlt das Bild, nach der Beschreibung bauen). |
| 2 | 1,2 × 1,0 km, Winter mit dem Look `rock` (neues Preset `winter_rock.tres`: Winter mit voller Berg-Optik, nur Darstellung), klar; spiegelsymmetrisch an x = 1 m (`mirror = "west"`) | Serpentinen, Tunnel und Rampen passen in das Maß; ohne Berg-Optik waren die Wände auf dem Schnee nur dünne graue Bänder (Stufe-1-Bilder). |
| 3 | Höhen über dem Talboden am Dorf: Tal 0 (Süden −3, Norden +5 über einen flachen Hang des Kessels), Plateaus +25, Gipfel +48, Lager +11 / +18 (12-m-Kanzeln), Rahmen 72 m mit Gipfeln bis etwa 110 m | Tabelle des Prompts; das Gefälle nach Süden lässt den Bach fließen und die Trittsteine unterhalb der Mine flach werden. Rampen 7,8–20 %, Serpentinen 9,3 %, Kanzelsimse 10–11 %: alle weit unter 60 %. |
| 4 | Felsmassive als ein einziger Rahmen-Mesa mit neuem Schalter `over` (Maximum statt Summe) | Zwei Felskanten, die sich am Fuß treffen, ließen eine Rinne zwischen sich; Plateaus und Kanzeln, die unter den Rahmen laufen, gaben Stufen auf seiner Oberseite (Stufe-1-Bilder). Mit `over` steht die Wand des Rahmens auf dem Plateau. |
| 5 | Tunnel unter der gesperrten Felsflanke statt unter dem Plateau: vom Portal Südwest (−478, 52) nach Norden unter der Rahmenwand, zwei Knicke von 45°, nach Osten unter dem Felsgrat nördlich des Plateaus zum Portal Nord (−215, −208), 509 m; Plateau entsprechend schmaler (245 × 160 m statt 300 × 220 m) | 148 erlaubt eine Ebene je Ort; der gerade Weg der Vorlage liefe unter dem Plateau. Ein 90°-Knick im 6-m-Rohr hielt den Jagdtiger an (Fahrprobe). Portal Nord zeigt nach Osten zur Gipfelstraße. |
| 6 | Drei Fahrwege je Plateau: Serpentine vom Tal (Südost), Rampe zur Gipfelstraße (Nordost), Rampe zur Tunnelstraße (Südwest); Fußweg = Kletterpfad die Ostwand hinauf; die „Auffahrt vom Lager Nordwest über den Nordrand“ entfällt | Der Nordrand trägt den Felsgrat über dem Tunnel; das Lager Nordwest erreicht das Plateau über die Gipfelstraße und die Nordost-Rampe. |
| 7 | Bach mit neuer Option `[[river]] levels_m` (Wasserspiegel je Punkt, Stufen = Wasserfälle); Quelle als Becken in der Gipfelwand | Ohne Stufen keine Wasserfälle; reicht das Becken nicht bis an die Wand, fahren Panzer auf der Geröllhalde um die Quelle herum (Wegetest). |
| 8 | Trittsteine als `[[crossing]] ford infantry_only` (Felsblockreihen auf beiden Ufern, Steine im Wasser), Holzsteg als `wood infantry_only` (Igel) | Keine neue Regel: Felsblöcke `Large` und Igel halten Fahrzeuge auf, nicht Infanterie. |
| 9 | Steig zum Gipfel als neue `[[mesa]] climb_paths_m` (gewundener Treppenweg, 22 %, 16 m Bett, Kehre 15 m, steiler Abbruch ohne Schulter, Blockreihen 28 m über dem Fuß und 12 m unter dem Gipfel); je Seite einer neben dem Wasserfall | Der gerade Kletterweg (`climbs_m`) hätte bei 48 m einen 50-m-Schuttkegel ins Tal geschüttet; ein Sims mit Schulter ließ Fahrzeuge an den Blockreihen vorbei; Reihen unten in der Halde ließen sie seitlich auffahren (Wegetest). Keine eigene Steigungsgrenze je Bewegungsart (eine Grenze 60 %; `Small` kommt durch schmale Lücken, große Felsblöcke sperren nur `Large`). |
| 10 | Kirche auf dem Westufer, Rathaus an ihrer Stelle auf dem Ostufer (`[[unmirrored]] kind = "objects"`, neu: nur die Objekte bleiben, der Boden wird gespiegelt) | Eine einzelne Kirche kann nicht auf der Achse stehen, dort fließt der Bach; zwei Kirchen lesen sich nicht als „Dorf mit Kirche“. |
| 11 | Festung `[[castle_ruin]] intact` mit zehn Rundtürmen, Tore West und Ost (Torkanten 67 m), Halle je Seite; Geschützstellung `[[works]] battery` auf der Südterrasse 36 m hinter dem Rand | Auf kürzeren Torkanten schlossen die 20-m-Mauerstücke den Durchgang. Die Stellung liegt gedeckt; die Sicht hat der Beobachter am Rand (Sichtprüfung). |
| 12 | Lager auf 12-m-Kanzeln, Start 60 m eben mit neuer Option `[[start]] blend_m` (4 m statt 40 m), Starts (−480, −355) / (−480, 315) | 60 m passen auf die Kanzel; mit 40 m Übergang wäre die Kanzelwand zu einem Hang verschliffen. |
| 13 | Wachturm aus Holz: Stellvertreter `env_tower_coast` (Stein) am Lager Nordwest | Ein neues Modell bringt einen neuen Regeleintrag und damit neue Golden Hashes; der Turm ist Kulisse. |
| 14 | Mine: `env_mine_headframe` (Prompt 202) auf der Achse, Halle, Halde und Schuppen je Seite | Förderturm vorhanden. |
| 15 | Tiefer Schnee (`snow`, 60 %) in Flecken abseits der Wege (`[[paint]]` mit Rauschen, 45 %); Winterverwehung auf gespiegelten Karten am Bild der Quellhälfte gelesen | Prompt; sonst war das Gelände an der Achse nicht symmetrisch (Symmetrietest). |
| 16 | KI-Turnier: gleiche Fraktionen beider Seiten (40 Spiele je Reihe) plus gemischte Reihen, normal und hart, Kampfmodus 20 min, Seiten abwechselnd; Vergleich der Spieldauer mit `pit_hill` und `kessel_lake` (gleiche Seeds und Fraktionen) | Trennt Seite und Fraktion; die Ost-West-Lage wird berichtet, die Karte nicht verbogen (Entscheidung des Nutzers). |

## Ergebnis (30.11.2026)

- **Ohne Bildvorlage:** `docs/.vorlagen/hoehenstufen/` war leer; die Karte folgt der Beschreibung des Nutzers und den Abschnitten 1–3. Die Stufenbilder sind deshalb Spielbilder ohne Vorlagenhälfte (`just height-steps-shots` legt `compare_*.png` an, sobald `hoehenstufen.webp` da ist).
- **Karte** `height_steps` („Höhenstufen“ / „Height steps“), 1,2 × 1,0 km, Winter mit dem Look `rock` (neues Preset `godot/assets/biomes/winter_rock.tres`), klar, vier Spieler 2 gegen 2 West gegen Ost (1 gegen 1 Südwest gegen Südost), spiegelsymmetrisch an x = 1 m. Skizze `data/map_sketches/height_steps.toml`, geschrieben vom Entwurfsskript der Session (`build/height_steps/design/`, nicht im Repo). Drei Ebenen: **Tal** (0 m; Dorf mit Kirche auf dem Westufer und Rathaus auf dem Ostufer, Platz an der Dorfbrücke, Mine mit Förderturm auf einer 6-m-Kuppe zwischen den Bacharmen), **Plateaus** (+25 m, je 245 × 160 m, Ruinen; Serpentine vom Tal, Rampe zur Gipfelstraße, Rampe zur Tunnelstraße, Kletterpfad für Infanterie die Ostwand hinauf), **Gipfel** (+48 m; Festung mit zehn Rundtürmen und Toren nach West und Ost, Geschützstellung auf der Südterrasse, je Flanke eine Serpentine mit drei Schenkeln, 450 m bei 9,3 %, je Seite des Wasserfalls ein Treppensteig für Infanterie, 189 m bei 22 %). Felsrahmen 72 m mit Gipfeln bis etwa 110 m, Nadelwald und Felsen darauf; vier Lager auf 12-m-Felskanzeln mit je zwei Simsen; Bergbach auf der Achse mit vier Wasserfällen (Quelle aus der Gipfelwand etwa 45 m, zwei kleine Stufen im Dorf, je eine auf den Armen), vier Steinbrücken, Holzsteg mit Igeln, zwei Trittsteine; **zwei Straßentunnel** (509 m, unter der Felsflanke jedes Plateaus vom Tal neben dem Lager Südwest zur Gipfelstraße); tiefer Schnee in Flecken; fünf Versorgungspunkte (Dorfbrücke, Mine, beide Plateaus, Festungshof).
- **Generator** (alle neuen Felder optional, alle 37 bisherigen Skizzenkarten Bit für Bit gleich, mit der CLI neu erzeugt): `[[river]] levels_m` (Wasserspiegel je Punkt, Wasserfälle als Stufen), `[[mesa]] climb_paths_m` (gewundene Treppensteige für Infanterie mit steilem Abbruch und Blockreihen), `[[mesa]] over` (Felsrahmen als Maximum über den anderen Mesas: keine Rinnen am Fuß, keine Stufen auf dem Rahmen), `[[start]] blend_m`, `infantry_only` auch für Holzstege und Furten (Trittsteine), `[[unmirrored]] kind = "objects"`, Winterverwehung auf gespiegelten Karten symmetrisch.
- **Tests:** `height_steps_drive_test` (Simulation), `height_steps_ways` (Pfadgitter), `height_steps_is_mirror_symmetric`, Karte im Zweimal-Test (`gen_sketch::ALL`: 38). **Fahrprobe:** Jagdtiger die Westserpentine hinauf in den Festungshof (44 + 72 s) und die Ostserpentine hinab (102 s); am Westplateau jede Zufahrt hinauf und hinab (Serpentine 28 + 67 / 61 + 25 s, Nordost-Rampe 50 / 38 s, Südwest-Rampe 56 / 47 s); jedes Kanzelsims hinauf und hinab (33–48 s); durch den Westtunnel in beide Richtungen (53 / 51 s, Jagdtiger passt in das Profil 4,5 × 4,5 m), mit gesprengtem Tunnel außen herum 126 s; Sd.Kfz. 251 mit leFH 18 die Serpentine hinauf in die Festung, hinab, durch den Tunnel, die Plateauserpentine hinauf; Schützengruppe den Treppensteig (59 + 59 s) und den Kletterpfad (67 s) hinauf, über beide Trittsteine und den Steg. Pfadgitter: mit jedem einzelnen gesperrten Fahrweg (jede Serpentine, Rampe, jedes Sims, auch die Bilder), mit jedem und beiden verschütteten Tunneln und mit jeder einzelnen gesprengten Brücke erreicht jeder Start jeden Start und Versorgungspunkt; ohne die Fahrwege von Gipfel und Westplateau kommt kein Panzer hinauf, Infanterie schon; ohne Brücken und Gipfelserpentinen kein Panzer über den Bach, Infanterie über die Trittsteine.
- **Prüfungen:** `map-check` grün (0 Fehler, 0 Warnungen), `map-reach`: 66,7 % für Fahrzeuge und Infanterie, 7,9 % nur Infanterie, 23,4 % für niemanden, alles im Hauptteil, Weglängen beider Seiten gleich; Symmetrie (Höhen, Gelände, Objekte, Starts, Marker, Weggitter, Wegkosten, Tunnel).
- **Sicht** (`map-sight`): der Gipfelrand sieht 11,3 ha, davon 8,9 ha 20 m tiefer (am meisten von allen Punkten), die Plateauränder 7,7 / 10,8 ha (4,9 / 6,5 ha tiefer), der Dorfplatz 10,9 ha, das Tunnelportal 6,8 ha, ein Lager 4,9 ha; die Geschützstellung 36 m hinter dem Rand nur 1,6 ha (der flache Gipfel verdeckt den Hang): der Vorteil der Höhe ist die Sicht des Beobachters am Rand, die Regel trägt die Aussage „sieht alles“ nur dort. **Reichweiten** (indirekt 1/8): vom Gipfel liegt alles innerhalb 809 m (14 von 31 Waffen, ab Panzerwerfer 42), die weitesten Punkte der Karte (gegenüberliegende Lager) 1 172 m auseinander, jede Feldhaubitze (1 334–2 154 m) reicht überall hin; Höhe gibt keine Reichweite (keine Regel).
- **Kamera** (neues Werkzeug `just camera-check-shots`): eigene Einheiten unter der Plateauwand, vor dem Portal unter der 72-m-Rahmenwand, am Bachufer im Dorf, zwischen den Felsen am Rahmenfuß und unter der Westwand, je aus 30, 80, 220, 600 m und in vier Drehungen: in allen 80 Ansichten an ihrer gezeichneten Stelle anwählbar; unter Bäumen als Silhouette.
- **Bildrate** (Mac mini M1, neben vergleichbaren Karten auf demselben Rechner, `docs/PERFORMANCE.md`): hoch 18,6–30,2 FPS (Wald mitte bis kahl), jede Ansicht so schnell wie `winter_village` oder schneller und im Bereich von `pit_hill`; mittel 25,3–42,5 FPS; Wegsuche 12 000 Knoten je Anfrage, Planungsticks 4,1 ms.
- **KI-Turnier** (`docs/AI.md`, normal, 20 min, je 40 Spiele, Seiten abwechselnd): gleiche Fraktionen 1 gegen 1 West 74 / Ost 78 (49 % West), 2 gegen 2 West 89 / Ost 46 (**66 % West**, jede Fraktion 57–76 %); gemischte Fraktionen entscheidet die Fraktion, nicht die Seite. Partien dauern 4–9 Minuten, 17–47 % kürzer als auf `pit_hill` und `kessel_lake` (2 km) mit denselben Seeds. Die KI fährt über die Kanzelsimse und kämpft im Tal, nimmt den Tunnel nur, wenn er ihr kürzester Weg ist, besetzt weder Gipfel noch Plateaus (selten auf einem Plateau, im Basisbau auch auf dem Steig). Karte und KI nicht verändert.
- **Selbsttests:** `just check` grün (908 Tests und die Python-Prüfungen), `just selftest` grün (nur die bekannten 29 Meldungen „Invalid polygon data“ aus `hud_icons.gd`). **Golden Hash unverändert** (keine Regeländerung, keine neuen Objektregeln).
- **Bilder** (nicht im Repo): Stufe 1 `build/height_steps/stage1/` (`relief_big.png`, `sections.png`, `main_big.png`, Spielbilder `survey_height_steps_*.png`), Stufe 2 `build/height_steps/stage2/` (`top_s.jpg`, `obl_s.jpg`, `grid.jpg` und alle Ansichten), Sicht `build/height_steps/sight/sight_s.png`, Kamera `build/height_steps/camera/sheet_spot*.jpg`, Messungen und Turnierlogs `build/height_steps/perf/`, `build/height_steps/ai/`.
- **Offen:** Wachturm aus Holz nur als steinerner Stellvertreter (`env_tower_coast`; ein neues Modell ändert die Golden Hashes); Auffahrt vom Lager Nordwest über den Nordrand entfällt (Tunnelgrat); die Geschützstellung selbst sieht wenig, nur der Beobachter am Rand; die KI nimmt Gipfel und Plateaus nicht und nutzt den Tunnel kaum; 2 gegen 2 neigt nach West (66 %, außerhalb der Karte); Bildrate nur auf dem M1 gemessen; die Karte wirkt im Schnee aus der Ferne flach (die Höhen lesen sich an den Felswänden und Schatten, nicht an der Farbe).
