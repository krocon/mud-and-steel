# Prompt 146 – Karte nach Bildvorlage: Roter Canyon (Plateaus, Schluchten, vier Ebenen, zwölf Spieler)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Die Prompts
> 126 (Tafelberge: `[[mesa]]` mit Abbruchkanten und Rampen), 115 (lange Brücken:
> Stahlbogen um 140 m und 240 m) und 143 (sehr große Karten, zwölf Spieler;
> seine Empfehlung für Größe und Einheitengrenze gilt hier) sind erledigt
> (`prompts/done/…`). Empfohlen nach 132 oder 133 (Auffahrten entlang einer
> Weglinie, Fahrprobe als Test) und 129 (gestufte Höhen). Lies zuerst
> `CLAUDE.md`, dann diese Prompts und
> `prompts/done/088-karten-nach-bildvorlagen.md` ganz, in `docs/MAPS.md` „Maps from
> picture sketches (prompt 088)“ ganz (besonders `[[mesa]]`, `[[hill]]`,
> `[[river]]`, `[[crossing]]`, `[[shoal]]`, `[[road]]`, `[[scatter]]`),
> „Bridges“ (eine Brücke ist offen, was auch immer darunter liegt) und die neue
> Größengrenze; in `docs/ARCHITECTURE.md` **Sicht** („Seeing downhill“: weiter
> sehen nach unten, Sichtlinie über Kanten), indirektes Feuer, **Wegfindung an
> Hängen** (`max_grade_pct`, Steigungsfaktor) und Brücken; `data/terrain.toml`,
> `data/vision.toml`, `data/scale.toml` (`[range]`), `docs/TEAMS.md`,
> `data/map_sketches/mesa_desert.toml`, `crates/cli/src/gen_sketch.rs`,
> `docs/AI.md`, `docs/PERFORMANCE.md`.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/canyon/canyon.webp`. Genau ansehen. Ein mit KI erzeugtes,
> frei erfundenes Bild einer Canyonlandschaft. Der Titelkasten nennt 12 Spieler
> und 4 km × 4 km, das Bild ist aber breiter als hoch; der Maßstabsbalken ist
> unstimmig und wird ignoriert. Die Karte bekommt einen neutralen Namen; der
> Name aus dem Titelkasten erscheint nicht im Spiel.
>
> **Wunsch des Nutzers, wörtlich:** „Große Plateaus, tiefe Schluchten, mehrere
> Ebenen und mindestens zwei Panzerzufahrten zu jedem Plateau. Das würde eine
> ganz eigene Spielmechanik ermöglichen.“ Abschnitt 3 und 5 sind danach gebaut.
>
> **Dieser Prompt läuft in vier Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Karte `red_canyon` (im Spiel „Roter Canyon“ / „Red canyon“) für **zwölf
Spieler, 6 gegen 6** (Team West gegen Team Ost; auch kleinere Besetzungen): ein
Hochland aus rotem Fels, das eine **tiefe Schlucht mit Wildfluss** von Nord nach
Süd teilt. Die Schlucht gabelt sich um einen Inselberg in der Mitte. Vier hohe
Bogenbrücken sind die einzigen schnellen Wege hinüber. Das Gelände hat **vier
Ebenen**, und der Kampf entscheidet sich an Kanten, Auffahrten und Brücken.

Die Vorlage zeigt:

- eine **Schlucht mit türkisfarbenem Wildfluss**, Stromschnellen und
  Wasserfällen, von Norden nach Süden, die sich um einen **Inselberg** teilt
  und danach wieder vereint;
- **vier Bogenbrücken** hoch über dem Fluss: eine im Norden, je eine über den
  West- und den Ostarm am Inselberg, eine im Süden;
- **Tafelberge mit senkrechten, gebänderten Felswänden** auf beiden Seiten,
  dazwischen tiefer liegende Senken, durch die die Wege laufen;
- **zwölf Lager auf Tafeln** an den Rändern: sechs westlich, sechs östlich der
  Schlucht;
- **sieben Sterne**: Inselberg, je zwei Tafeln mit Ruinen auf jeder Seite, eine
  **Mine mit Förderturm** im Westen, ein **Werk mit Tanks und Hallen** im Osten;
- geschwungene Pisten von Lager zu Lager, zu den Brücken und auf die Tafeln;
- spärlichen Bewuchs: Büsche und niedrige Bäume auf den Flächen, sonst Fels und
  Sand.

Die Vorlage ist nur Vorbild für Anordnung und Wirkung.

## 2. Größe und Look

- **6,0 km × 4,0 km**, wenn Prompt 143 das trägt; sonst die dort empfohlene
  Größe (alle Maße aus Abschnitt 4 im gleichen Verhältnis verkleinern, nicht
  unter 4,0 km × 2,664 km). Die Höhen bleiben dabei gleich.
- Biom **`desert`** mit einem **Rotfels-Look nur für diese Karte** (roter und
  ockerfarbener Fels mit waagrechten Bändern, rötlicher Sand, graugrüne Büsche,
  türkisfarbenes Wasser): über das Look-Feld je Karte, falls es das schon gibt
  (Prompt 122 bzw. 124), sonst als kleines Preset; `mesa_desert` und die anderen
  Wüstenkarten bleiben, wie sie sind. Wetter klar.
- **Nicht symmetrisch**, aber beide Seiten bekommen dasselbe Inventar (Abschnitt
  4); Ausgleich über Fahrzeittabelle und Turnier.

## 3. Die vier Ebenen

Höhen über dem Fluss; die Session darf sie nach Sicht- und Fahrproben anpassen,
die Staffelung bleibt.

| Ebene | Höhe | Was | Wer kommt hin |
|---|---|---|---|
| **Grund** | 0–10 m | Fluss mit Kiesbänken und Stromschnellen am Boden der Schlucht | über wenige Abfahrten von den Terrassen; Fluss nur an Furten zu queren |
| **Terrasse** | 55–65 m | breite Felsbänke in der Schlucht, 60–150 m tief, auf beiden Seiten, nicht durchgehend | über Abfahrten von der Hochebene |
| **Hochebene** | 110 m | die Senken zwischen den Tafeln: hier laufen die Pisten, hier liegen Mine und Werk, hier setzen die Brücken an | überall verbunden |
| **Tafel** | 145–160 m | die Tafelberge: zwölf Lagertafeln, vier Ruinentafeln, die Kuppe des Inselbergs | nur über Auffahrten |

- **Schlucht:** Rand zu Rand 250–450 m, an den Brücken auf die Spannweite der
  Bogenbrücke aus 115 verengt (höchstens etwa 240 m; die genaue Länge aus 115
  ablesen). Wände senkrecht und für alle gesperrt, außer an Abfahrten.
- **Felswände** an Tafeln und Schlucht entstehen aus der Geländehöhe (Steigung
  über `max_grade_pct` sperrt von selbst) plus Felsoberfläche. Das Raster hat
  2 m: eine Wand von 40 m Höhe braucht mindestens zwei bis drei Zellen Breite,
  damit die Darstellung nicht verzerrt. Prüfen, wie 126 das gelöst hat, und es
  auf 110 m Wandhöhe übertragen (gestufte Wand mit schmalen Bändern wie in der
  Vorlage).
- **Generator:** `[[mesa]]` trägt die Tafeln. Für Schlucht und Terrassen eine
  neue Tabelle **`[[canyon]]`** (Mittellinie, Randbreite, Tiefe, Terrassen als
  Abschnitte mit Seite, Breite und Höhe, Engstellen) oder `[[mesa]]` mit
  negativer Höhe, was einfacher ist; in `docs/MAPS.md` beschreiben. Bestehende
  Skizzenkarten bleiben Bit für Bit gleich.

## 4. Aufbau

Richtwerte in Metern für 6 km × 4 km (x nach Osten, y nach Süden, Mitte 0/0),
aus der Vorlage abgegriffen. Die Session übernimmt die Werte und glättet sie
nach den Stufenbildern.

- **Schlucht** (Mittellinie des Flusses): Nordrand (160, −2000) → (200, −1480)
  → (40, −1000) → Gabelung (200, −720). **Westarm:** (−440, −240) → (−560, 80)
  → Vereinigung (40, 480). **Ostarm:** (840, −320) → (840, 160) → (40, 480).
  Weiter (−240, 880) → (−320, 1120) → (−120, 1600) → Südrand (−40, 2000).
  Fluss 40–60 m breit, schnell; ein **Wasserfall** (Stufe von 10–15 m im Grund)
  an der Vereinigung, Stromschnellen an den Engstellen (Wasserfall als Bild aus
  122, falls erledigt; sonst steile Stromschnelle und offener Punkt).
- **Vier Bogenbrücken** (`[[crossing]]`, Stahlbogen aus 115, alle West-Ost, auf
  Höhe der Hochebene): **Nord** bei (40, −1440), **West** über den Westarm bei
  (−360, 80), **Ost** über den Ostarm bei (740, 180), **Süd** bei (−300, 1140).
  Die Schlucht läuft an jeder Brücke Nord-Süd und ist dort verengt. Brücken sind
  in Teilen sprengbar (115).
- **Inselberg** zwischen den Armen um (240, −300), etwa 800 m × 900 m: ein
  **Sattel auf Höhe der Hochebene** im Süden, über den die Piste von der
  Westbrücke zur Ostbrücke läuft, und darüber eine **Kuppe als Tafel** (150 m,
  etwa 500 m × 400 m um (240, −500)) mit Ruinen, über **zwei Auffahrten** (von
  Südwesten und Südosten) erreichbar. Wer den Inselberg hält, hält zwei der vier
  Brücken.
- **Ruinentafeln** (je etwa 500 m × 400 m, Ruinen aus vorhandenen Wüstenbauten
  und Mauern): West-Nord (−790, −940), West-Süd (−1170, 640), Ost-Nord
  (1580, −1130), Ost-Süd (940, 640).
- **Mine** im Westen um (−1200, −100) und **Werk** im Osten um (1820, −80), beide
  auf der Hochebene in einer weiten Senke: Mine mit Förderturm, Halde, Schuppen
  und einer Feldbahn; Werk mit Hallen, zwei Wassertürmen bzw. Tanks, Rohrbrücke.
  Bauten aus vorhandenen Objekten (Stahlhalle, Lagerhaus, Depot, Schuppen); für
  **Förderturm** und **Wasserturm** je ein einfaches Modell aus dem Baukasten
  (`env_headframe`, `env_water_tower`), zerstörbar wie ein schwaches Gebäude,
  mit Vorschaubild; gibt es den Wasserturm schon (Prompt 133), ihn verwenden.
- **Lagertafeln** (je etwa 450 m × 350 m, Rand mit Felswand, oben eben):
  - **West:** (−720, −1760), (−2000, −1460), (−2650, −800), (−2650, 260),
    (−2350, 1380), (−980, 1420);
  - **Ost:** (1100, −1780), (2200, −1780), (2700, −840), (2700, 300),
    (2320, 1400), (1000, 1400).
- **Auffahrten: mindestens zwei Panzerzufahrten zu jeder Tafel.** Das gilt für
  alle zwölf Lagertafeln, die vier Ruinentafeln und die Kuppe des Inselbergs:
  - auf **verschiedenen Seiten**, über die Tafel verbunden, sodass man
    durchfahren kann und nie eingeschlossen ist;
  - für **alle Fahrzeuge**, auch den schwersten Panzer und Zugmittel mit
    gezogenem Geschütz: Steigung und Breite aus `data/terrain.toml` und der
    Wegfindung ablesen (nicht raten), mit Reserve; Fahrbahn mindestens 8 m, in
    Kehren breiter, sodass zwei Panzer aneinander vorbeikommen;
  - bei 40–50 m Höhenunterschied als **Serpentine** oder als **Rampe in einer
    Felsrinne** (Auffahrt entlang einer Weglinie aus 132/133, falls erledigt;
    sonst hier bauen: der Weg schneidet sich in den Hang, das Gelände wird
    längs der Linie auf gleichmäßige Steigung gebracht);
  - je Lagertafel eine Auffahrt zum Hinterland bzw. Nachbarlager und eine zur
    Front.
- **Abfahrten in die Schlucht:** je Ufer **drei** von der Hochebene auf die
  Terrassen (auch für Panzer) und von dort **zwei** in den Grund; der Inselberg
  hat je eine Abfahrt in jeden Arm. Im Grund **drei Furten** durch den Fluss
  (`[[shoal]]`, für Fahrzeuge langsam, für Infanterie gangbar): nördlich der
  Gabelung, südlich der Vereinigung, eine im Ostarm. Der Grund ist an den
  Brücken-Engstellen **nicht** durchgängig (dort füllt der Fluss die Klamm von
  Wand zu Wand): Er zerfällt in Abschnitte, jeder mit eigenen Abfahrten. Das
  hält die Regel einfach, dass nichts unter einer Brücke hindurchfährt; hat 115
  die Unterführung gebracht, darf der Grund durchgehen.
- **Pisten** auf der Hochebene: je Seite eine Längspiste von Nord nach Süd durch
  die Senken, die alle sechs Lager über ihre Auffahrten anbindet; Querpisten zu
  jeder Brücke; alles geschwungen. Felsblöcke, Büsche und niedrige Bäume
  (`[[scatter]]`) als Deckung auf Hochebene und Tafeln, dichter an
  Wasserstellen.

## 5. Spielmechanik: Höhe, Kante, Engstelle

Keine neuen Regeln; die Karte holt die Wirkung aus den vorhandenen (Sicht nach
unten, Sichtlinie über Kanten, Steigung, Brücken, indirektes Feuer). Jede der
folgenden Aussagen wird in Stufe 4 mit einem Bild oder Test belegt; trägt eine
Regel sie nicht, das als offenen Punkt melden statt die Regel hier zu ändern.

- **Tafel schlägt Hochebene:** Von der Kante sieht und schießt man weiter nach
  unten als von unten herauf; wer oben steht, ist nur über zwei Auffahrten zu
  erreichen und kann sie sperren. Dafür liegt er frei, und Artillerie von einer
  Nachbartafel erreicht ihn.
- **Die Kante verdeckt:** Wer von der Kante zurücktritt, ist von unten nicht zu
  sehen (Hinterhang auf der Tafel); wer dicht unter der Wand steht, ist von oben
  nur von der Kante aus zu sehen. Feuerstellungen für Geschütze liegen
  zurückgesetzt, Beobachter an der Kante.
- **Brücken sind Lebensadern:** vier Übergänge für zwölf Spieler. Wer eine
  sprengt, schützt sich und sperrt sich aus. Bleibt keine, führt der Weg durch
  die Schlucht.
- **Die Schlucht ist der gedeckte, langsame Weg:** vom Hochland aus kaum
  einzusehen, aber von jeder Kante und jeder Brücke darüber beherrscht; Abfahrt,
  Furt und Auffahrt kosten ein Vielfaches der Brückenfahrt. Die Terrassen sind
  Zwischenstellungen für Infanterie und leichte Geschütze mit Blick auf Furten
  und Brückenfüße.
- **Der Inselberg** ist die Mitte: zwei Brücken, eine Kuppe mit Rundumsicht,
  von beiden Seiten gleich weit.
- **Versorgungspunkte** (elf): Inselberg-Kuppe (240, −510), umkämpft; die vier
  Ruinentafeln; Mine (−1200, −100) und Werk (1820, −80); Nordbrücke West- und
  Ostkopf (−120, −1440) / (200, −1440); Südbrücke West- und Ostkopf
  (−460, 1140) / (−140, 1140). Damit hat jede Seite fünf eigene und die Mitte
  einen.
- **Starts:** die zwölf Lagertafeln; gerade Spielernummern Team West, ungerade
  Team Ost, in einer Reihenfolge, bei der kleinere Besetzungen gegenüberliegende
  Lager nutzen (1 gegen 1: West (−2650, 260) gegen Ost (2700, 300), usw.);
  Zuordnung als Tabelle in `docs/MAPS.md`. Andere Teilungen (4 × 3: Nordwest,
  Südwest, Nordost, Südost) beschreiben, soweit 143 sie trägt.
- **Einheitengrenze** je Spieler aus 143 übernehmen.

## 6. Stufen

**Stufe 1 – Relief:** `data/map_sketches/red_canyon.toml` mit Schlucht,
Terrassen, Hochebene, Tafeln und Fluss, erzeugt mit `just gen-sketch red_canyon`;
Höhenbild, Schnittbilder quer zur Schlucht (die vier Ebenen sichtbar),
Rotfels-Look; Erzeugungszeit und Ladezeit nennen.

**Stufe 2 – Wege:** Brücken, alle Auffahrten und Abfahrten, Furten, Pisten.
Gleich danach die Fahrprobe (Stufe 4, erster Punkt), bevor irgendetwas
verschönert wird.

**Stufe 3 – Bauten und Bewuchs:** Lager, Ruinen, Mine, Werk, Förderturm und
Wasserturm, Felsblöcke, Büsche, Wasserfall, Starts und Ziele.

**Stufe 4 – Prüfen und Abschluss:**

- **Fahrprobe, als Test:** Für **jede** der siebzehn Tafeln und **jede** ihrer
  Auffahrten einzeln findet die Wegsuche für den schwersten Panzer und für ein
  Zugmittel mit gezogenem Geschütz einen Weg vom nächsten Lager hinauf und
  zurück; mit einer gesperrten Auffahrt bleibt die Tafel über die andere
  erreichbar. Je Tafel fährt in einem kurzen Lauf der Simulation ein Panzer
  wirklich hinauf und auf der anderen Seite hinunter. Dasselbe für jede Abfahrt
  in die Schlucht und jede Furt. Fahrzeiten in `docs/MAPS.md`.
- **Brückenprobe:** Mit allen vier Brücken gesprengt erreicht jedes Team die
  andere Seite noch durch die Schlucht; Fahrzeit über die Brücke und durch die
  Schlucht nebeneinander (Ziel: die Schlucht kostet das Drei- bis Fünffache).
- `just map-check red_canyon`, `just map-reach red_canyon`: alle Starts und
  Ziele für Fahrzeuge erreichbar; Felswände für alle zu; kein Fahrzeug kann
  über eine Kante geraten (auch nicht geschoben oder rutschend).
- **Sichtprüfung** zu Abschnitt 5: Sichtfeld-Bilder von einer Tafelkante, von
  einem zurückgesetzten Punkt auf derselben Tafel, vom Fuß der Wand, von einer
  Terrasse, aus dem Grund, von einer Brückenmitte, von der Kuppe des Inselbergs.
- **Reichweitentabelle** (indirekt 1/8) in `docs/MAPS.md`: Was erreichen
  Geschütze von Tafel zu Tafel, über die Schlucht, in den Grund? Kein Lager in
  Reichweite eines gegnerischen Lagers.
- **Ausgleich:** Fahrzeit von jedem Lager zur nächsten Brücke, zum Inselberg und
  zum nächsten Ziel; Summe je Team höchstens 15 % verschieden, sonst Lager,
  Auffahrten oder Ziele verschieben.
- **Bildrate, Tick, Wegsuche und Sicht** in jeder Ansicht mit zwölf Spielern
  (`docs/PERFORMANCE.md`); die Sicht nach unten kostet mehr Strahlenschritte:
  das Sichtbudget je Tick prüfen (Rückstau in der Warteschlange bei 1500
  Einheiten messen).
- **KI-Turnier** 6 gegen 6, 3 gegen 3 und 1 gegen 1, auch mit vertauschten
  Seiten (Ziel höchstens 60 % für eine Seite), Ergebnis in `docs/AI.md`: Findet
  die KI Auffahrten, Brücken und den Weg durch die Schlucht, besetzt sie Kanten,
  staut sie sich an Engstellen, endet es im Stillstand? Probleme als offene
  Punkte; die KI nicht umbauen.
- `just selftest`, `just lan-selftest` (zwölf Plätze), Menüname und
  Übersetzung, Eintrag in der Tabelle der Skizzenkarten in `docs/MAPS.md`, Test
  wie bei den anderen Skizzenkarten (zweimal erzeugt, gleiche Dateien),
  Vorschaubilder der neuen Modelle, `just units-web-sync`, `just catalog-doc`.
  `just check`. Der Golden Hash ändert sich nur, wenn Förderturm und Wasserturm
  neue Einträge in den Regeltabellen brauchen; dann Ursache nennen, Hash neu
  setzen und im Commit sagen. Sonst bleibt er.

## 7. Nicht Teil dieses Prompts

- Neue Regeln für Höhe (Reichweitenbonus, Sturzschaden, Abstürzen von Kanten,
  Steinschlag), Seilbahnen, Hängebrücken für Infanterie, Klettern.
- Fahren unter Brücken, wenn 115 es nicht gebracht hat; Boote auf dem Wildfluss.
- KI-Verbesserungen für Engstellen und Höhenstellungen.
- Eine lagegetreue Karte eines echten Canyons nach Geodaten.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | 6,0 × 4,0 km (nicht verkleinert), Biom `desert` mit neuem Look `canyon` (`desert_canyon.tres`), klar | Prompt 143 trägt 6 × 4 km; die Bildrate liegt neben `test_huge` auf demselben Rechner (`docs/PERFORMANCE.md`). Ein Look-Feld je Karte gab es (Prompt 122); der Rotfels-Look ist ein eigenes Preset, `mesa_desert` und die anderen Wüstenkarten bleiben unverändert. |
| 2 | Neue Tabelle `[[canyon]]` (Äste mit Mittellinie, Sohlenbreite und -höhe je Punkt, Höhe der Hochebene; `[[canyon.terrace]]` je Seite und Abschnitt) statt `[[mesa]]` mit negativer Höhe | Eine Mesa addiert ihre Höhe zum Boden und kennt keine negative Höhe; Terrassen als überlappende Mesas hätten sich summiert. Die Schlucht als Profil quer zur Mittellinie gibt Gabelung, Engstellen, Terrassen und den Wasserfall (Stufe in `levels_m`) in einem Baustein; Äste werden über die tiefste Stelle vereint. Alle anderen Skizzenkarten Bit für Bit gleich. |
| 3 | Höhen: Sohle 20 m (Nord und Arme) bzw. 6,5–4 m (unterhalb des Wasserfalls), Fluss etwa 3 m darunter; Terrassen genau auf halber Höhe (74 / 66 m, also 54–61 m über der Sohle); Hochebene 128 m; Tafeln 38 m (Lager), 40 m (Ruinen), 34 m (Kuppe) darüber | Staffelung des Prompts (0–10 / 55–65 / 110 / 145–160 m über dem Fluss) mit einer Grundhöhe, damit nichts unter 0 m liegt (Werkzeuge zählen Grund ≤ 0 m als Wasser). |
| 4 | Wände gestuft: Schutt (höchstens 4 m), dann Bänder von höchstens 20 m, die in einer S-Kurve mit 210 % (steilste 315 %) ansteigen und in schmale Simse auslaufen; 110 m Wand auf etwa 62 m | Prompt (gestufte Wand mit schmalen Bändern). 126 hatte 180 % ohne Bänder; scharfe Knicke zwischen Steilwand und Sims zeigten auf dem 2-m-Raster Sägezähne (Stufe-1-Bilder), die S-Kurve glättet sie. Jede 2-m-Probe steigt mehr als 60 %: für alle gesperrt (Test). |
| 5 | Brücken: je ein Stahlbogen `Arch244` (neue Übergangsart `steel_arch`), Schlucht an den Brücken auf etwa 190 m Rand zu Rand verengt, der Fluss füllt dort die Sohle (70 m) von Wand zu Wand; Bogen über der Fahrbahn (Modell aus 115), nicht darunter wie in der Vorlage; jede Brücke ein einziges sprengbares Teil | Das Modell aus 115 ist ein Stabbogen (Waalbrücke); ein Bogen unter der Fahrbahn wäre ein neues Modell. Vorlandstücke auf 19-m-Pfeilern hätten in der 110 m tiefen Schlucht in der Luft gehangen. Die Brücke liegt mit beiden Enden auf der Hochebene (Deck auf Bodenhöhe). |
| 6 | Auffahrten auf die Tafeln und Abfahrten in die Schlucht als **Simse**: der Weg schneidet sich längs der Wand in den Fels, die Außenkante folgt der Wand in Höhe der Fahrbahn (vom Entwurfsskript mit Profil und Rauschen gesetzt), nur ein schmaler Schüttstreifen darunter (`[[canyon_ramp]]`, `[[mesa]] ledges`); 14 %, Fahrbahn 18 m | „Rampe in einer Felsrinne“ des Prompts als in den Hang geschnittener Weg. Mit der Schüttung der bisherigen Rampen (50 % breit über die untere Ebene) goss ein Sims hoch in der Wand einen Schuttkegel bis in die Schlucht und brach am Rand der Reichweite ab (Sprung von 20 m, Fahrprobe). 14 % liegen weit unter 60 % (schräg zum Raster 20 %), Tempo bergauf 72 %; 18 m lassen zwei Panzer aneinander vorbei. |
| 7 | Je Ufer drei Abfahrten von der Hochebene auf Terrassen (Westarm nördlich der Westbrücke, Südstamm südlich der Südbrücke, Westarm unterhalb der Westbrücke; Ost entsprechend), zwei davon weiter in den Grund; der Inselberg je eine in jeden Arm (Terrasse und Grund); Furten nördlich der Gabelung, im Ostarm nördlich der Ostbrücke, im Südstamm südlich der Südbrücke | Prompt. Der Grund zerfällt an den Brücken und am Wasserfall in Abschnitte; Abfahrten in den Grund gibt es in den beiden Abschnitten mit Furten (zwischen Nordbrücke und den Armbrücken, südlich der Südbrücke), die dritte Terrasse je Ufer ist eine Zwischenstellung über dem Fuß der Armbrücke ohne Weg in den Grund. Die südliche Furt liegt südlich der Südbrücke (ebenfalls „südlich der Vereinigung“), weil zwischen Wasserfall und Südbrücke kein Platz für zwei Abfahrten war. |
| 8 | Furten als `[[crossing]] kind = "ford"` (14 m flaches Wasser quer zum Fluss) statt `[[shoal]]` | `[[shoal]]` wirkt nur im Meer und in `[[lake]] kind = "river"`; der Wildfluss ist ein `[[river]]`, dessen Furt die Übergangsart `ford` ist (für Fahrzeuge 30 % Tempo, Infanterie geht). |
| 9 | Mittellinien mit Bögen von 450 m Halbmesser | Auf der Innenseite engerer Bögen springt der nächste Punkt der Mittellinie und mit ihm die Terrasse: Wände mit Sprüngen (Fahrprobe). |
| 10 | Wasserturm neues Modell `env_water_tower` (Turm und Bodentank als Varianten, zerstörbar wie ein kleines Haus); Förderturm = vorhandenes `env_mine_headframe` (Prompt 202); Rohrbrücke weggelassen | Prompt (Förderturm vorhanden → verwenden). Eine Rohrbrücke wäre ein weiteres Modell [offen]. Neue Regeleinträge ändern die Golden Hashes (Begründung im Commit). |
| 11 | Hallen des Werks aus `env_mine_hall` und `env_warehouse`, Schornstein `env_chimney_tall`; keine Stahlhalle/kein Depot | `env_steel_hall` und `env_depot` sind Bauten des Basisbaus ohne Kartenregeln. |
| 12 | Niedrige Bäume = junge Olivenbäume (im Wüstenlook graugrün) als Stellvertreter für Wacholder, dazu Kameldorn, Agaven, Steine (`[[wood]] kind = "canyon"`, 27 m, auf der Sohle 16 m) | Kein Wacholdermodell im Bestand. |
| 13 | Zehn plus sieben Felsmassive ohne Auffahrt zwischen den Pisten (Kulisse) | Die Vorlage zeigt das Hochland fast ganz aus Tafelbergen; ohne sie war die Hochebene eine leere orange Fläche (Stufe-1-Bilder). |
| 14 | Lager auf den Tafeln als `[[camp]]` (Zelte, Baracken, Lager, Lkw), freie Gassen (`[[lane]]`) von jedem Sims zur Mitte | Zelte und Baracken versperrten sonst den Ausgang eines Simses (Ausgleichsfahrt blieb stecken). |
| 15 | Spielerreihenfolge 0/1 West (−2650, 260) / Ost (2700, 300), 2/3 (−2650, −800) / (2700, −840), 4/5 (−2350, 1380) / (2320, 1400), 6/7 (−2000, −1460) / (2200, −1780), 8/9 (−980, 1420) / (1000, 1400), 10/11 (−720, −1760) / (1100, −1780) | Prompt (1 gegen 1 West gegen Ost an den Rändern, kleinere Besetzungen gegenüberliegend); 4 × 3 nach `p % 4` ergibt Südwest (0, 4, 8), Südost (1, 5, 9), Nordwest (2, 6, 10), Nordost (3, 7, 11). |
| 16 | Ruinentafel Ost-Süd nach (1130, 860) statt (940, 640) | Am Richtwert lag sie in der Terrasse über dem Fuß der Ostbrücke. |
| 17 | KI-Turnier 6 gegen 6 und 3 gegen 3 nur mit de und su (je 10 Spiele), 1 gegen 1 mit allen vier Fraktionen (je 20) | Eine Serie 6 gegen 6 oder 3 gegen 3 belegt die Maschine sechs Minuten unter der gemeinsamen Sperre der drei parallelen Sessions; alle deutschen Spiele beider Größen liefen in den Zeitablauf, us/uk hätten weitere Zeitabläufe statt Aussagen zum Ausgleich gebracht [offen]. |

## Ergebnis (29.11.2026)

- **Karte** `red_canyon` („Roter Canyon“ / „Red canyon“), 6,0 × 4,0 km, Wüste mit dem neuen Look `canyon`, klar, zwölf Spieler (6 gegen 6 West gegen Ost, auch alle kleineren geraden Besetzungen; 4 × 3 nach `p % 4` ergibt Südwest, Südost, Nordwest, Nordost), Skizze `data/map_sketches/red_canyon.toml`, geschrieben vom Entwurfsskript der Session (`build/red_canyon/design/`, nicht im Repo). Schlucht von Nord nach Süd, die sich um den Inselberg gabelt und über einem 12-m-Wasserfall wieder vereint; vier Ebenen (Grund mit Wildfluss, Terrassen auf halber Höhe an acht Abschnitten, Hochebene 128 m, Tafeln 34–40 m darüber); vier Stahlbögen von 244 m über Engstellen von etwa 190 m; drei Furten; 14 Abfahrten als in die Wand geschnittene Simse; zwölf Lagertafeln, vier Ruinentafeln, die Kuppe des Inselbergs, jede mit zwei Auffahrten auf verschiedenen Seiten; 17 Felsmassive ohne Auffahrt; Lager, Ruinen, Mine mit Förderturm, Werk mit zwei Wassertürmen und zwei Tanks; Olivenbäume, Kameldorn, Agaven; elf Versorgungspunkte.
- **Generator:** `[[canyon]]` (gestufte Wände, Terrassen, Gabelungen, Wasserfall als Stufe), `[[canyon_ramp]]` (Simse mit schmaler Schüttung), `[[crossing]] kind = "steel_arch"`, `[[mesa]] ledges`, `[[wood]] kind = "canyon"`; alle anderen 32 Skizzenkarten Bit für Bit gleich (mit der CLI neu erzeugt, keine Datei geändert). Look `canyon` mit neuem Preset-Feld `strata_tint` (Shader), sonst unverändert für alle Looks. `map-sight` sieht von `view_deck_*` aus 2 m über dem Brückendeck.
- **Neues Modell** `env_water_tower` („Wasserturm“, Turm auf vier Beinen und Bodentank als Variante, je beschädigt und Ruine), Regeln in `data/objects.toml` und `data/destruction.toml`; der Förderturm ist das vorhandene `env_mine_headframe` (Prompt 202). **Golden Hashes geändert** (determinism, economy): nur durch die neuen Regeleinträge des Wasserturms (Gegenprobe: mit den alten zwei Regeldateien kommt der alte Hash; `cli run --verbose` gleich bis auf den Hash).
- **Tests:** `red_canyon_every_ramp_alone`, `red_canyon_drive_test`, `red_canyon_towing_drive`, `red_canyon_without_bridges`, `red_canyon_drive_times_of_both_teams`, `red_canyon_has_its_buildings_and_ways`, `red_canyon_ranges`, Karte im Zweimal-Test; Wandprofil-Test `walls_rise_in_bands_steeper_than_the_grade_limit`.
- **Fahrprobe** (Stufe 2 und 4): die Wegsuche findet für Jagdtiger und Sd.Kfz. 251 auf jede der 17 Tafeln über beide Auffahrten und über jede allein (die andere gesperrt) einen Weg vom nächsten fremden Lager hinauf und zurück, durch jede Abfahrt hinunter und wieder hinauf, über jede Furt (unter 140 m). In der Simulation fährt ein Jagdtiger auf jeder Tafel die erste Auffahrt hinauf (Lager 59–61 s, Ruinen 63–64 s, Kuppe 53 s), über die Tafel und die zweite hinunter (40–48 s), jede Abfahrt hinunter und hinauf (Hochebene → Terrasse 62–72 s, Terrasse → Grund 78–88 s, zurück 83–96 / 106–117 s), jede Furt hin und zurück (38–43 s); ein Sd.Kfz. 251 mit leFH 18 über eine Lagertafel und durch die Abfahrten bis in den Grund und zurück. Zwanzig Panzer, die sich am Schluchtrand drängen, bleiben alle oben.
- **Brückenprobe:** ohne Brücken erreicht jedes Lager jedes gegnerische Lager durch die Schlucht (Panzer und Infanterie). Panzer IV Brückenkopf West → Ost über die Nordbrücke 31 s, durch die Schlucht 910 s (29-fach); Lager 0 → 1 (West- zu Ostrand) 1 125 / 1 847 s (1,6-fach); Lager 10 → 11 (Nordwest → Nordost) 485 / 1 177 s (2,4-fach). Das Drei- bis Fünffache des Prompts liegt dazwischen: wo die Brücke das Ziel ist, kostet die Schlucht weit mehr, auf langen Wegen quer über die Karte weniger.
- **Ausgleich:** Panzer IV von jedem Lager zum eigenen Ende der nächsten Brücke, zur Kuppe und zum nächsten Versorgungspunkt: West 8 326 s, Ost 8 440 s (1,4 %); nichts verschoben.
- **Sicht** (`map-sight`, Bild `build/red_canyon/sight/sight_views.png`): Tafelkante 15,6 ha, davon 8,9 ha 20 m tiefer; 74 m zurückgesetzt 10,2 ha, nichts darunter; Fuß der Wand 11,3 ha, von der Tafel nur die Kante; Terrasse 6,3 ha; Grund 12,1 ha; Mitte der Nordbrücke 21,4 ha, 11,6 ha davon in der Klamm; Rand der Hochebene 12,5 ha, 1,7 ha in der Schlucht; Mitte der Kuppe nur 5,3 ha (ihre Fläche), ihr Nordrand 10,0 ha, davon 5,2 ha tiefer. Die Regeln tragen Abschnitt 5 (Kante sieht hinab, Rücktritt verdeckt, Fuß der Wand nur von der Kante gesehen).
- **Reichweiten** (indirekt 1/8, Tabelle in `docs/MAPS.md`): von der Kuppe erreichen leichte Haubitzen West- und Ostbrücke und die Furten Nord und Ost, eine Hummel alle vier Brücken; kein Lager in Reichweite eines gegnerischen (nächste 1 820 m, weiteste Divisionswaffe 1 666 m).
- **Messungen** (Mac mini M1, direkt nach `test_huge`, `docs/PERFORMANCE.md`): Bildrate in jeder Ansicht mindestens so hoch wie `test_huge` (Schluchtgrund 22, Nordbrücke 23, sonst 24–28 FPS gegen 15–26); Tick mit zwölf schweren KIs und 1 524 Einheiten 7,42 ms (p99 10,5) wie `test_huge` (7,44 / 9,7); Wegsuche 106 000 Knoten je Anfrage (1,5-fach), alle Wege nach 75 s statt 25 s; Sprengung je Brücke 26–40 ms in einem Tick; Sicht bei 1 500 Einheiten 12 % mehr Strahlenschritte, Warteschlange höchstens 909 statt 689 Einheiten, im Budget. Laden: `Sim::new` 0,4 / 1,2 s (Schlacht / Basisbau), Erzeugung etwa 40 s.
- **KI-Turnier** (`docs/AI.md`, „Red canyon“; normal gegen normal, 30 Minuten, Seiten abwechselnd, gleiche Fraktionen; West / Ost / Zeitablauf): 6 gegen 6 de 0 / 0 / 10, su 1 / 0 / 9; 3 gegen 3 de 0 / 0 / 10, su 5 / 1 / 4; 1 gegen 1 de 7 / 6 / 7, su 6 / 2 / 12, us 14 / 1 / 5, uk 9 / 5 / 6, also **72 % West** der 50 entschiedenen Spiele (über den 60 % des Prompts). Die meisten Spiele enden im Zeitablauf (19 von 20, 14 von 20, 30 von 80): die Lager liegen an den Rändern einer 6-km-Karte, die Armeen brauchen 8–12 Minuten bis zum Inselberg (offener Punkt aus 143). Im 6 gegen 6 greift jede KI das nächste gegnerische Lager an (die inneren an der Schlucht), die Teamhälften treffen sich an Nord- und Südbrücke und stehen dort; die äußeren Lager werden nie angegriffen. Der Westvorteil im 1 gegen 1 (verfolgtes Spiel us, Seed 1472): die östliche Kolonne kommt ihr Sims langsamer hinunter (etwa 170 s gegen 110 s, Simse punktgespiegelt und frei), der erste Aufklärungsflug nach sieben Minuten findet die östliche Armee noch beim Lager, die westliche schon fort; der Westen wartet auf dem Inselberg und gewinnt 9 zu 1 Panzer. Die KI findet Simse, alle vier Brücken, Abfahrten und Furten (87 Einheiten am Ende der sowjetischen 6-gegen-6-Spiele im Grund), besetzt aber keine Kanten, Tafeln oder die Kuppe; Kämpfe an den Brücken und auf dem Inselberg, viele Spiele enden mit beiden Resten an einem Brückenkopf. KI 35–54 µs je Tick für zwölf. Karte und KI nicht verändert.
- **Selbsttests:** `just selftest` grün (nur die bekannten Meldungen „Invalid polygon data“ aus `hud_icons.gd`); `LAN_MAP=red_canyon LAN_CLIENTS=3 LAN_COMPUTERS=8 LAN_MISSION= just lan-selftest` bestanden (vier Instanzen, zwölf Spieler, erster Tick etwa 7 s nach dem Start in der Lobby; `docs/LAN.md`); `just check` grün (883 Tests).
- **Bilder** (nicht im Repo): `build/red_canyon/stage1/`, `stage2/`, `stage3/` (Stufenbilder, `relief.png`, `sections.svg`, `reach.png`), `build/red_canyon/final/` (alle Ansichten, Vorlage neben Spiel: `compare_top.png`, `compare_oblique.png`, `compare_island.png`, `compare_south.png`), `build/red_canyon/sight/sight_views.png`; Messungen und Turnierlogs in `build/red_canyon/perf/`.
- **Offen:** die meisten KI-Spiele unentschieden nach 30 Minuten (Zielwahl und langsame Bereitstellung auf 6 km); 1 gegen 1 72 % West (langsamere östliche Sims-Abfahrt, Ursache nicht gefunden); 6 gegen 6 und 3 gegen 3 mit us und uk nicht gespielt; die KI besetzt weder Kuppe noch Kanten; Rohrbrücke fehlt (Modell); Bogen über statt unter der Fahrbahn; Brückensprengung 26–40 ms in einem Tick; Wege stehen dreimal so spät wie auf `test_huge`; die Schlucht kostet je nach Weg das 1,6- bis 29-Fache statt des Drei- bis Fünffachen; Bildrate nur auf dem M1 gemessen; Abstand zur gemalten Vorlage (Wände glatter und gleichmäßiger, weniger Bewuchs, Brücken schlanker).
