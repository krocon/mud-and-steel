# Prompt 150 – Karte nach Bildvorlage: Schneepass (Hochgebirge mit Tunneln und Viadukten, zwölf Spieler)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Die Prompts
> 148 (Tunnel), 143 (sehr große Karten, zwölf Spieler; seine Empfehlung für
> Größe und Einheitengrenze gilt hier) und 115 (lange Brücken, für die Viadukte)
> sind erledigt (`prompts/done/…`). Empfohlen nach 149 (kleine Passkarte
> „Höhenstufen“: Erfahrungen mit Tunneln, Serpentinen, Fußwegen, Kamera im
> Gebirge), 132/133 (Auffahrten entlang einer Weglinie), 139 bzw. 141 (Burg- und
> Festungsteile, Bogenviadukt). Lies zuerst `CLAUDE.md`, dann diese Prompts und
> `prompts/done/088-karten-nach-bildvorlagen.md` ganz, in `docs/MAPS.md` „Maps from
> picture sketches (prompt 088)“ ganz, „Bridges“, die neue Größengrenze, die
> Winterkarten und `mountain_pass` (Relief bis 600 m, `--relief mountains`); in
> `docs/ARCHITECTURE.md` Sicht („Seeing downhill“), indirektes Feuer, Wegfindung
> an Hängen, Tunnel; `data/terrain.toml` (`max_grade_pct`, Schnee),
> `data/vision.toml`, `data/scale.toml` (`[range]`), `docs/TEAMS.md`,
> `crates/cli/src/gen_sketch.rs`, `docs/AI.md`, `docs/PERFORMANCE.md`.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/schneepass/schneepass.webp`. Genau ansehen. Ein mit KI
> erzeugtes, frei erfundenes Bild eines verschneiten Hochgebirges. Der
> Titelkasten nennt 12 Spieler und 4 km × 4 km, das Bild ist aber breiter als
> hoch; der Maßstabsbalken ist unstimmig und wird ignoriert. Der Nutzer dazu:
> **„Tunnel könnte interessant sein.“**
>
> **Dieser Prompt läuft in vier Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Winterkarte `snow_pass` (im Spiel „Schneepass“ / „Snow pass“) für **zwölf
Spieler, 6 gegen 6** (Team West gegen Team Ost; auch kleinere Besetzungen): ein
Hochgebirge, in dem fast alles Fels ist. Befahrbar sind nur ein Talkessel in
der Mitte, die Täler dorthin, Passstraßen in Serpentinen, **vier Tunnel** und
zwei **Viadukte** über die Schlucht eines Bergflusses. Wer von A nach B will,
wählt zwischen Tunnel (schnell, gedeckt, eng, zu sprengen), Pass (langsam,
offen, im Schnee) und Viadukt (schnell, ungeschützt, zu sprengen).

Die Vorlage zeigt:

- **Felsmassive mit Schnee** über die ganze Karte, Nadelwald in den Tälern und
  an den unteren Hängen;
- einen **Talkessel** in der Mitte mit einem **Dorf um eine Kirche** (mit
  Brandruinen);
- einen **Bergfluss** in einer Schlucht: von Nordosten herab am Dorf vorbei
  nach Südwesten, mit Stromschnellen und Wasserfällen;
- zwei **Bogenviadukte** über die Schlucht (nordöstlich und südöstlich des
  Dorfs), eine **Steinbrücke** im Südwesten und kleine Brücken am Rand;
- **Tunnelportale**: zwei im Westmassiv, eines am Nordviadukt, eines im
  Nordosten;
- ein **Kloster bzw. eine Burg** auf dem Nordgipfel, ein **Berghaus** auf dem
  Westberg, eine **Bergstation mit Kuppel** auf dem Ostberg, eine **Festung**
  auf einer Kuppe südlich des Dorfs, ein **Werk mit Schornstein** im Osten;
- **Serpentinenstraßen** über die Sättel;
- **zwölf Lager** auf Lichtungen: sechs im Westen, sechs im Osten; **acht
  Sterne**.

**Stand 1944:** Die Kuppel der Bergstation (Radar bzw. modernes Observatorium)
wird ein **Wetter- und Beobachtungshaus** aus Stein mit Antennenmast. Die
Vorlage ist nur Vorbild für Anordnung und Wirkung.

## 2. Größe und Relief

- **6,0 km × 4,0 km**, wenn Prompt 143 das trägt; sonst die dort empfohlene
  Größe (alle Maße aus Abschnitt 3 im gleichen Verhältnis verkleinern, nicht
  unter 4,0 km × 2,664 km). Biom Winter, Wetter klar.
- **Relief** (Höhen über dem Dorf): Talkessel 0 m, Flussschlucht −30 bis −50 m,
  Seitentäler und Lager +20 bis +80 m, Sättel der Passstraßen +120 bis +160 m,
  Kuppen mit Bauten +100 bis +180 m, Gipfel bis +400 m. **Kamera, Schatten,
  Sicht und Minikarte** bei solchen Höhen zuerst an `mountain_pass` und an der
  Karte aus 149 prüfen und messen; tragen sie 400 m nicht sauber, die Gipfel
  niedriger machen (das Bild der Felswände zählt, nicht die Zahl) und
  festhalten.
- **Befahrbar ist wenig:** Zielgröße 20–30 % der Fläche für Fahrzeuge, etwas
  mehr für Infanterie (`just map-reach` nennt die Anteile). Fels und Steilhang
  sperren von selbst (`max_grade_pct`); tiefer Schnee abseits der Straßen
  bremst.
- **Nicht symmetrisch**, aber beide Seiten bekommen dasselbe Inventar (je ein
  eigener Tunnel, ein Pass, drei Täler, gleich viele Ziele); Ausgleich über
  Fahrzeittabelle und Turnier.

## 3. Aufbau

Richtwerte in Metern für 6 km × 4 km (x nach Osten, y nach Süden, Mitte 0/0),
aus der Vorlage abgegriffen und um zwei Tunnel ergänzt. Die Session übernimmt
die Werte und glättet sie nach den Stufenbildern.

- **Talkessel** um das **Dorf** bei (−110, −100): etwa 1200 m × 800 m ebener
  Boden, Kirche, fünfzehn bis zwanzig Häuser, einige vorab beschädigt (falls
  134 das gebracht hat), Wiesen unter Schnee, Zäune, Heuschober.
- **Bergfluss** (`[[river]]`, 30–50 m breit, schnell, in einer Schlucht mit
  Felsufern, nicht zu durchwaten): Quelle im Nordosten bei (1200, −1100) →
  (880, −600) → (700, −200) → (560, 200) → (300, 600) → (−900, 900) →
  (−1700, 1350) → Südrand (−1900, 2000). Wasserfälle an zwei bis drei Stufen
  (Bild aus 122/146/149, falls vorhanden). Östlich des Dorfs trennt er den
  Kessel vom Ostteil der Karte.
- **Viadukte** (lange Bogenbrücken aus 115 bzw. Bogenviadukt aus 141, hoch über
  der Schlucht, in Teilen sprengbar): **Nordviadukt** bei (960, −470),
  **Südviadukt** bei (730, 260); beide West-Ost (der Fluss wird dort kurz
  Nord-Süd geführt). Dazu die **Steinbrücke** im Südwesten bei (−880, 860)
  (Nord-Süd), eine kleine Brücke bei (−1800, 1460) und eine im Nordosten bei
  (1120, −1040). Fünf Übergänge.
- **Vier Tunnel** (`[[tunnel]]`, Straße, einspurig; je unter einem gesperrten
  Felsmassiv, „eine Ebene je Ort“ aus 148 beachten):
  - **Westtunnel** unter dem Westmassiv: Portal (−1940, −240) ↔ Portal
    (−980, 120), etwa 1000 m; verbindet die westlichen Lager mit dem Talkessel;
  - **Osttunnel** unter dem Ostberg: (1150, −300) ↔ (2100, −500), etwa 970 m;
    verbindet die östlichen Lager mit dem Ostkopf des Nordviadukts;
  - **Nordtunnel** unter dem Klostergipfel: (−350, −800) ↔ (480, −680), etwa
    840 m; führt aus dem Kessel zum Westkopf des Nordviadukts;
  - **Südtunnel** unter der Festungskuppe: (−620, 560) ↔ (420, 640), etwa
    1050 m; führt aus dem Südwesten zum Westkopf des Südviadukts.
  West- und Osttunnel gehören je einer Seite, Nord- und Südtunnel sind
  umkämpft. Für jeden Tunnel gibt es **einen Weg außen herum** (Pass oder
  Tal), der zwei- bis viermal so lange dauert.
- **Passstraßen** (Serpentinen für alle Fahrzeuge, Fahrbahn mindestens 8 m,
  Steigung aus den Regeln abgelesen; Auffahrt entlang einer Weglinie aus
  132/133): **Westpass** über den Sattel bei (−1500, −650) als Umgehung des
  Westtunnels; **Nordpass** vom Lager Nordwest über (−700, −1150) am
  Klostergipfel vorbei in den Kessel; **Ostpass** über (1700, −900) als
  Umgehung des Osttunnels; **Südpass** über (−100, 1150) südlich der
  Festungskuppe vom Südwesten zum Südviadukt. Tiefer Schnee neben der Fahrbahn.
- **Höhenstellungen mit Bauten** (je eine ebene Kuppe mit **zwei Fahrwegen**
  hinauf und einem **Steig für Infanterie**):
  - **Kloster** auf dem Nordgipfel-Vorsprung um (−20, −1470): Kirche, Hofbau,
    Mauer (Burg- bzw. Klosterteile aus 139/141, sonst vorhandene Kirche,
    Steinhäuser, Mauern);
  - **Berghaus** auf dem Westberg um (−1380, −690): zwei bis drei Blockhäuser;
  - **Wetterhaus** auf dem Ostberg um (1590, −840);
  - **Festung** auf der Kuppe südlich des Dorfs um (−110, 720): Ringmauer,
    Bastionen, Geschützterrasse mit Blick auf Dorf und Südviadukt.
- **Werk** im Osten um (1910, 210) in einem Seitental: Hallen, Schornstein
  (aus 137, falls vorhanden), Lagerplatz, Bahnanschluss als Kulisse.
- **Lager** auf Lichtungen in Seitentälern, jedes mit **zwei Ausfahrten**:
  - **West:** (−2400, −1500), (−1380, −1680), (−2700, −540), (−2660, 420),
    (−2420, 1260), (−1360, 1320);
  - **Ost:** (2460, −1600), (1000, −1700), (2680, −580), (2720, 420),
    (2440, 1240), (1020, 1300).
- **Talstraßen** verbinden die Lager jeder Seite untereinander (eine
  Randstraße von Nord nach Süd je Seite) und führen zu Tunneln, Pässen und
  Brücken. **Fußwege** für Infanterie über zwei bis drei Scharten je Seite, die
  kein Fahrzeug nimmt (wie in 149 gelöst).
- **Wald:** Nadelwald in Tälern und an unteren Hängen, Baumgrenze bei etwa
  +150 m; darüber Fels und Schnee.

## 4. Spiel

- **Starts:** die zwölf Lager (60 m eben und frei); gerade Spielernummern Team
  West, ungerade Team Ost, in einer Reihenfolge, bei der kleinere Besetzungen
  gegenüberliegende Lager nutzen; Zuordnung als Tabelle in `docs/MAPS.md`.
- **Versorgungspunkte** (neun): Dorf (−110, −100), umkämpft; Nordviadukt
  (960, −470) und Südviadukt (730, 260), umkämpft; Kloster (−20, −1470);
  Festung (−110, 720); Berghaus (−1380, −690) und Wetterhaus (1590, −840);
  Werk (1910, 210) und als Gegenstück ein **Sägewerk** im Westen bei
  (−1900, 500). Das Dorf liegt westlich des Flusses: Der Osten muss über ein
  Viadukt, hat dafür Werk und Wetterhaus näher an den Viadukten. Ob das trägt,
  zeigt die Fahrzeittabelle; sonst Ziele verschieben.
- **Was die Karte erzwingt** (jede Aussage in Stufe 4 mit Bild oder Test
  belegen):
  - **Tunnel gegen Pass:** Der Tunnel spart Minuten und schützt vor Artillerie
    und Fliegern, lässt aber nur eine Kolonne durch, ist am Ausgang mit einem
    Geschütz zu sperren und mit einer Ladung zu verschütten. Der Pass ist
    breiter, langsam und von den Höhenstellungen einzusehen.
  - **Viadukte** sind die einzigen Fahrwege über die Schlucht auf zwei
    Kilometern; wer beide sprengt, teilt die Karte, bis auf die Übergänge an
    Quelle und Unterlauf.
  - **Höhenstellungen** sehen in Kessel und Täler; Geschütze stehen dahinter am
    Hinterhang.
  - **Infanterie** kommt über Scharten und Steige an Stellen, die kein Fahrzeug
    erreicht.
  - **Abgeschnitten:** Mit allen Tunneln verschüttet und allen Brücken
    gesprengt behält jeder Spieler mindestens zwei erreichbare Ziele (Test).
- **Reichweiten** (indirekt 1/8) als Tabelle in `docs/MAPS.md`: von jeder
  Höhenstellung auf Dorf, Viadukte, Tunnelportale; kein Lager in Reichweite
  eines gegnerischen Lagers.
- **Einheitengrenze** je Spieler aus 143 übernehmen.

## 5. Stufen

**Stufe 1 – Relief:** `data/map_sketches/snow_pass.toml` mit Massiven, Kessel,
Tälern, Schlucht und Fluss, erzeugt mit `just gen-sketch snow_pass`; Höhenbild,
Bild der befahrbaren Fläche (`just map-reach`), Kamera- und Schattenprobe.

**Stufe 2 – Wege:** Talstraßen, Pässe, Tunnel, Viadukte, Brücken, Fußwege;
gleich danach die Fahrprobe (Stufe 4, erster Punkt).

**Stufe 3 – Bauten und Bewuchs:** Dorf, Kloster, Festung, Berghaus, Wetterhaus,
Werk, Sägewerk, Lager, Wald, Wasserfälle, Starts und Ziele.

**Stufe 4 – Prüfen und Abschluss:**

- **Fahrprobe, als Test:** der schwerste Panzer und ein Zugmittel mit gezogenem
  Geschütz über jeden Pass, durch jeden Tunnel (sofern das Profil passt; sonst
  über den Pass, auch das als Test), über jedes Viadukt, auf jede
  Höhenstellung über beide Fahrwege; Fahrzeit Tunnel gegen Umgehung je Tunnel
  nebeneinander; Infanterie über jede Scharte. Zeiten in `docs/MAPS.md`.
- `just map-check snow_pass`, `just map-reach snow_pass` mit offenen und mit
  verschütteten Tunneln.
- **Ausgleich:** Fahrzeit von jedem Lager zum nächsten Ziel, zum Dorf und zum
  nächsten Viadukt; Summe je Team höchstens 15 % verschieden, sonst Wege oder
  Ziele verschieben.
- **Sichtprüfung:** Sichtfeld-Bilder von jeder Höhenstellung, vom Dorfplatz,
  von beiden Viadukten, vor jedem Tunnelportal, von einem Sattel.
- **Kamera und Darstellung:** Einheiten in tiefen Tälern und hinter Graten
  bleiben sichtbar und anwählbar, Marken der Einheiten im Tunnel lesbar auf
  Schnee; Bilder in jeder Zoomstufe.
- **Bildrate, Tick, Wegsuche und Sicht** in jeder Ansicht mit zwölf Spielern
  (`docs/PERFORMANCE.md`); die Sicht nach unten kostet mehr Strahlenschritte:
  Sichtbudget je Tick prüfen.
- **KI-Turnier** 6 gegen 6, 3 gegen 3 und 1 gegen 1, auch mit vertauschten
  Seiten (Ziel höchstens 60 % für eine Seite), Ergebnis in `docs/AI.md`: Nimmt
  die KI Tunnel und Pässe, staut sie sich in der Röhre, kommt sie über die
  Viadukte, endet es im Stillstand? Probleme als offene Punkte; die KI nicht
  umbauen.
- `just selftest`, `just lan-selftest` (zwölf Plätze), Menüname und Übersetzung,
  Eintrag in der Tabelle der Skizzenkarten in `docs/MAPS.md`, Test wie bei den
  anderen Skizzenkarten (zweimal erzeugt, gleiche Dateien). `just check`. Der
  Golden Hash ändert sich nicht (neue Karte; die Regeln kamen mit 148); wenn
  doch, Ursache finden.

## 6. Nicht Teil dieses Prompts

- Lawinen, Schneesturm, Glätte, Kälte als Regel; Seilbahnen und Bergbahnen.
- Bahntunnel mit Zügen, Kreuzungen im Berg, Straßen über Tunneln (wenn 148 sie
  nicht trägt).
- KI-Verbesserungen für Tunnel, Engstellen und Höhenstellungen.
- Eine lagegetreue Karte eines echten Passes nach Geodaten.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | 6,0 × 4,0 km, Biom Winter ohne eigenen Look (Bergoptik und Schneegrenze des Winterbioms setzen ab 120 m Relief von selbst ein), klar; Höhen ab dem Dorfboden (100 m auf der Karte), Gipfel bis +400 m; Reliefgrenze der Skizzenkarten 300 → 500 m | 143 trägt 6 km und zwölf Spieler; Kamera, Schatten, Sicht und Minikarte tragen die 472 m Relief (Stufenbilder, Kamera- und Sichtprüfung), die Gipfel mussten nicht niedriger werden. |
| 2 | Gelände als Täler, die in eine Hochfläche bei +170 m geschnitten sind (`[[canyon]]`-Äste mit Fels über einem Fuß aus Schnee: neue Felder `wall_grade`, `lower_wall`), darüber ein Gebirge aus Felskegeln (neu `[range]`: Kegel von 66–125 m alle 64 m, 18 große Gipfel) | Mit Hügeln, Graten oder Mesas war „fast alles Fels, befahrbar nur Kessel, Täler und Pässe“ nicht zu bauen; so liegt die befahrbare Fläche bei 23 % (Ziel 20–30 %) und jede Talwand ist gesperrt. |
| 3 | Viadukte als Stahlbögen `Arch120` (120 m) statt gemauerter Bogenviadukte | Das gemauerte Viadukt aus 141 ist Kulisse ohne Fahrbahn; ein Stahlbogen aus 115 trägt eine sprengbare Fahrbahn über die 70–90 m breite Schlucht. |
| 4 | Tunnel: West (−1930, −238) ↔ (−1028, 126), Nord (−334, −790) ↔ (451, −698) und Ost (1283, −376) ↔ (2075, −499) nahe der Vorlage; **Südtunnel südlich der Festungskuppe** (−477, 985) ↔ (728, 955) vom Tal der Steinbrücke ins Tal des Südviadukts; Portalhöhen aus dem Boden neben dem Portal | „Eine Ebene je Ort“ (148): unter der Festungskuppe (befahrbare Höhe) darf kein Tunnel liegen. Der Osttunnel beginnt am Ostkopf des Nordviadukts statt 130 m davor (Schlucht). Nichts steht über einer Röhre (Generator hält die Linie frei). |
| 5 | Serpentinen als Simse in den Talwänden (`[[canyon_ramp]]`, 12 %, 26 m breit, Schenkel 44–56 m auseinander, Kehren 22–28 m) | Im ersten Entwurf (34 m, 18 m breit) blieb der Jagdtiger an einer Kehre stehen (Fahrprobe). |
| 6 | Zwei Fahrwege je Höhe: Kloster über den Korridor vom Nordsattel und eine Serpentine von Nordosten; Festung über zwei Serpentinen aus dem Südosttal (nördlich und östlich des Südportals); Berghaus und Wetterhaus liegen auf ihrem Pass, ihre zwei Fahrwege sind die beiden Serpentinen des Passes | Das Ende des Südwesttals nehmen Südportal und Südpass ein; eine Serpentine von dort kreuzte das Portal (Überlappungsprüfung des Entwurfsskripts). |
| 7 | Steige für Infanterie als `[[canyon_ramp]] climb` (neu: Treppenweg in einer Talwand, 16–20 m Bett, Felsblockreihen an beiden Enden); vier Scharten (70 × 120 m eben im Gebirge, je ein Steig hinauf von beiden Seiten): West, Südwest, Ost, Südost | Wiederverwendung der Steige aus 149 in Canyonwänden; Fahrzeuge kommen auf keinen (Test). |
| 8 | Baumgrenze bei +90 m statt etwa +150 m; Nadelwald an den Hängen (`[[wood]] min_grade max_height_m`), Streifen an den Rändern breiter Talböden, einzelne Nadelbäume; auf dem Gebirge Felsen mit wenigen Krüppelkiefern | Wald bis +150 m stünde auf den Pässen (+110 … +140 m) und um die Höhenstellungen und nähme Sicht und Durchfahrt; Waldstreifen an engen Kreuzungen sperrten Talanschlüsse (Wegetest). |
| 9 | Wetterhaus aus vorhandenen Teilen: Steinhaus, Aussichtsturm, zwei Masten; kein neues Modell | Stand 1944 (Prompt); ein neues Modell bringt einen neuen Regeleintrag und neue Golden Hashes. |
| 10 | Ziele und Lager für den Ausgleich verschoben: Versorgungspunkt Dorf an den Dorfplatz (−290, −60) statt (−110, −100), Werk (1620, 220) statt (1910, 210), Sägewerk (−2220, 470) statt (−1900, 500), Berghaus (−1700, −690) statt (−1380, −690), die beiden inneren Ostlager auf x = 1380 statt 1000 / 1020 | Fluss und Viadukte liegen im Ostdrittel (Vorlage): Die Westlager brauchten zu den Viadukten 2 557 s gegen 1 479 s, die Summe West lag 29 % über Ost; danach 5 969 s gegen 5 217 s (14,4 %, Ziel höchstens 15 %). |
| 11 | Fluss tief bis an die Ränder (`[[river]] deep`, nicht zu durchwaten), Schluchtboden schmaler als der Fluss, vier Wasserfälle (36 m unter der Quellbrücke, 36 m über dem Nordviadukt, 5,5 m unter dem Südviadukt, 10 m am Schluchtausgang) | Sonst führen Panzer an den Ufern entlang durch die Schlucht und die Viadukte wären nicht „die einzigen Fahrwege über die Schlucht“. |
| 12 | Tunnel gegen Umgehung bleibt bei 3,6–7,1-fach (Portal zu Portal) statt zwei- bis vierfach | Kürzere Pässe hießen steilere Serpentinen (Jagdtiger) oder Pässe durch die Täler der Gegenseite; vom Lager aus ist der Unterschied kleiner. Offen notiert, Karte nicht verbogen. |
| 13 | Paarungen: 1 gegen 1 Spieler 0 gegen 1 (Randlager an Sägewerk und Werk), 2 gegen 2 dazu 2 und 3, 3 gegen 3 dazu 4 und 5 | Gegenüberliegende Lager mit gleichem Weg zu Dorf und Zielen. |
| 14 | Zwei Darstellungs- bzw. Leistungsfehler aus 148 mitbehoben: Kamera und Auswahl über Tunneln (Kamera fiel bis 230 m in den Fels, Einheiten im Tunnel nur tief unter ihrer Marke anwählbar) und die Sichtphase (Tunnel jedes Beobachters je Einheitenpaar nachgeschlagen: 18,8 ms je Tick bei 1 543 Einheiten) | Erst auf dieser Karte (tiefe Röhren, vier Tunnel, zwölf Armeen) sichtbar; beides ohne Regeländerung, gleiche Ergebnisse (Golden Hash und Bench-Hash gleich). |
| 15 | KI-Turnier im Kampfmodus, 30 Minuten, normal gegen normal, Seiten abwechselnd: 6 gegen 6 und 3 gegen 3 mit je zehn Spielen je Fraktion, 1 gegen 1 mit zwanzig Spielen je Fraktion, dazu sechs verfolgte Spiele (Lage der Einheiten in Tunneln, auf Pässen, Viadukten, Höhen) | Wie 146 auf `red_canyon`; die Ost-West-Lage wird berichtet, die Karte nicht dafür verbogen (Vorgabe des Nutzers). |

## Ergebnis (30.11.2026)

- **Karte** `snow_pass` („Schneepass“ / „Snow pass“), 6,0 × 4,0 km, Winter, klar, zwölf Spieler 6 gegen 6 West gegen Ost (gerade Nummern West; 1 gegen 1 Lager am Sägewerk gegen Lager am Werk), nach `docs/.vorlagen/schneepass/schneepass.webp`. Skizze `data/map_sketches/snow_pass.toml`, geschrieben vom Entwurfsskript der Session (`build/snow_pass/design/`, nicht im Repo). Relief 472 m (Gipfel bis +400 m über dem Dorf). **Täler** in eine Hochfläche bei +170 m geschnitten, Felswände über einem Fuß aus Schnee und Nadelwald, darüber ein **Gebirge aus Felskegeln**; befahrbar 23,2 % (Ziel 20–30 %), nur Infanterie 1,1 %. **Kessel** mit Dorf um die Kirche (20 Häuser und Scheunen, fünf beschädigt oder ausgebrannt), **Bergfluss** tief in einer Schlucht mit gebänderten Wänden und vier Wasserfällen, **zwei Viadukte** (Stahlbogen 120 m), Steinbrücke, kleine Brücke und Quellbrücke; **vier Straßentunnel** (790–1 205 m; West, Nord, Ost, Süd), **vier Pässe** in Serpentinen (12 %, 26 m, Schenkel 44–56 m), **Höhen**: Kloster (+165 m), Festung (+100 m, Geschützterrasse), Berghaus und Wetterhaus (Steinhaus mit Aussichtsturm und Masten) auf ihren Pässen, je zwei Fahrwege und ein Treppensteig; **vier Scharten** für Infanterie; Werk mit Schornstein, Sägewerk, zwölf Lager auf Lichtungen, neun Versorgungspunkte; Einheitengrenze 80 je Spieler (143).
- **Generator** (alle neuen Felder optional, alle 38 bisherigen Skizzenkarten Bit für Bit gleich): `[range]` (Gebirge aus Felskegeln über den Canyons), `[[canyon]] wall_grade lower_wall` (Felswand über einem flacheren Fuß), `[[canyon_ramp]] climb` (Treppensteige in Talwänden), `[[crossing]] variant = "Arch120"`, `[[river]] deep`, `[[wood]] max_height_m min_grade` (Baumgrenze), `[[scatter]]` mit `max_grade`/`max_height_m`; über einer Tunnelröhre steht nichts; Reliefgrenze 500 m.
- **Tests** (`gen_sketch::tests`, `map_sight`): `snow_pass_ways` (jeder Start erreicht jedes Ziel; mit allen Tunneln verschüttet und allen Brücken gesprengt erreicht jedes Lager acht der neun Ziele), `snow_pass_drive_test`, `snow_pass_tunnels_against_the_ways_round`, `snow_pass_towing_and_infantry`, `snow_pass_drive_times_of_both_teams`, `snow_pass_ranges`; Karte im Zweimal-Test (`gen_sketch::ALL`: 39). **Fahrprobe** (Jagdtiger, passt in die Röhren): jeder Pass und jede Höhe über beide Fahrwege 82–325 s, beide Viadukte 13–16 s, Sd.Kfz. 251 mit leFH 18 über den Westpass, durch den Westtunnel und auf die Festung; Schützengruppe über alle vier Scharten und alle vier Steige (321–422 s). **Tunnel gegen Umgehung** (Portal zu Portal): West 129 / 673 s (5,2-fach), Nord 94 / 669 s (7,1), Ost 104 / 530 s (5,1), Süd 133 / 484 s (3,6).
- **Ausgleich** (Panzer IV von jedem Lager zum nächsten Ziel, zum Dorf und zum eigenen Kopf des nächsten Viadukts): West 5 969 s, Ost 5 217 s (14,4 %, Ziel höchstens 15 %), nach Verschieben von Dorfziel, Werk, Sägewerk, Berghaus und den inneren Ostlagern (Entscheidung 10).
- **Prüfungen:** `map-check` 0 Fehler, 0 Warnungen; `map-reach` mit offenen und verschütteten Tunneln: alle Starts und Ziele im Hauptteil. **Sicht** (`map-sight`): vom Festungsrand 12–17 ha, davon 9 ha 20 m tiefer (Kessel, Schlucht, Südviadukt); Viaduktfahrbahnen 14–18 ha; Kloster, Berghaus und Wetterhaus sehen nur ihre Korridore, nicht in die Täler. **Reichweiten** (indirekt 1/8): keine Divisionswaffe erreicht ein gegnerisches Lager (nächste Lager 2 740 m auseinander); Tabelle in `docs/MAPS.md`.
- **Kamera:** eigene Einheiten in West- und Südtunnel, am Fuß der Westwand, im Sägewerkstal und im Südwesttal aus 30, 80, 220, 600 m und vier Drehungen: in allen 96 Ansichten anwählbar, Einheiten im Tunnel an ihrer Marke, die auf dem Schnee von 30 bis 600 m lesbar ist. Dabei behoben (Darstellung, aus 148): Die Kamera fiel über einer Tunnellinie bis 230 m in den Fels (ihr Boden war die Tunnelsohle), und Einheiten im Tunnel waren nur tief unter ihrer Marke anwählbar.
- **Leistung** (Mac mini M1, neben `red_canyon` auf demselben Rechner, `docs/PERFORMANCE.md`): Objektansichten hoch 20,8–30,3 FPS (red_canyon 22,2–29,3), mittel 27,6–40,7; zwölf Armeen stehend 18,8–25,9 FPS, Gefecht 13,8–20,7 FPS; Wegsuche 42 000 Knoten je Anfrage (red_canyon 106 000), Sichtbudget bei 1 500 Einheiten 16 % mehr Strahlenschritte, Tick bei 80 Einheiten je Spieler im Mittel 7,2 ms (p99 10,5). Dabei zwei Fehler gefunden und behoben: die Sichtphase schlug für jedes Einheitenpaar den Tunnel nach (18,8 ms je Tick bei 1 543 Einheiten, danach 0,6–0,9 ms; gleiche Ergebnisse, Golden Hash und Bench-Hash gleich), und der Schneestaub als dritter Emitter je Panzer brachte die GPU im Gefecht zum Stehen (0,5 FPS, „timeout waiting for fence“); Schnee zeigt jetzt die Staubfahne in Schneeweiß.
- **KI-Turnier** (`docs/AI.md`, normal gegen normal, 30 min, Seiten abwechselnd, West / Ost / Zeitablauf): 6 gegen 6 (je 10 Spiele de/su/us/uk) 1 / 1 / 38; 3 gegen 3 (je 10) 8 / 5 / 27 (62 % West); 1 gegen 1 (je 20) de 11 / 1 / 8, su 11 / 8 / 1, us 6 / 3 / 11, uk 8 / 6 / 6, zusammen **36 / 18 / 26 (67 % West)**. Die Gefechte selbst sind ausgeglichen (West 36, Ost 39 gewonnene Feldschlachten); alle 21 Zeitabläufe nach gewonnener Schlacht sind solche des Ostens: Die letzten beiden Schützengruppen des Westens stehen dann im Westtunnel (19 von 21), wo keine Sicht von außen hinreicht, und die Panzer des Ostens fahren bis zum Portal und zurück. Die KI nimmt alle vier Tunnel, Nord- und Südpass, den Klosterkorridor und das Südviadukt, kaum das Nordviadukt, nie West- und Ostpass und keine Höhe als Stellung; kein Stau an einem Portal gesehen. Karte und KI nicht verändert.
- **Selbsttests:** `just lan-selftest` mit zwölf Plätzen (vier Instanzen, acht Computer) bestanden, erster Tick 6,4 s nach dem Start in der Lobby; `just selftest` grün (nur die bekannten Meldungen „Invalid polygon data“ aus `hud_icons.gd`, hier 31); `just check` grün (914 Tests und die Python-Prüfungen). **Golden Hash unverändert** (keine Regeländerung; die Sicht liefert dieselben Ergebnisse).
- **Bilder** (nicht im Repo; Vorlage neben Spiel): Stufe 1 `build/snow_pass/stage1/compare_*.png` (`relief.png`, `reach.png`), Stufe 2 `build/snow_pass/stage2/compare_*.png`, Stufe 3 `build/snow_pass/stage3/compare_*.png`, Stufe 4 `build/snow_pass/stage4/compare_*.png` mit allen Ansichten `survey_snow_pass_*.png`, `reach.png`, Sicht `build/snow_pass/stage4/sight/sight.png`, Kamera `build/snow_pass/stage4/camera_spot*.jpg` (Einzelbilder `build/snow_pass/camera/`), Messungen `build/snow_pass/perf/`, Turnierlogs `build/snow_pass/ai/`.
- **Offen:** Tunnel gegen Umgehung 3,6–7,1-fach statt zwei- bis vierfach; Kloster, Berghaus und Wetterhaus sehen nicht in die Täler (die Höhen um sie und die Serpentinen-Einschnitte verdecken), nur der Festungsrand; Viadukte als Stahlbögen statt gemauerter Bögen; die KI nimmt West- und Ostpass, Höhen und das Nordviadukt kaum; Teamspiele fast alle Zeitablauf (143); 1 gegen 1 67 % West durch die im Westtunnel verborgenen letzten Gruppen (KI-Sache); warum der Schneestaub-Emitter die GPU des M1 anhält, ist nicht geklärt (Schnee jetzt mit der Staubfahne); Tick bei 1 500 Einheiten p99 13 ms (bei der Grenze von 80 je Spieler 10,5 ms); Bildrate nur auf dem M1 gemessen; aus der Ferne wirkt die Karte schematischer als die Vorlage (Talring und Kegelfeld statt dichter Wald- und Felslandschaft).
