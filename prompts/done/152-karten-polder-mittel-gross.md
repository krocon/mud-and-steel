# Prompt 152 – Polderkarten mittel und groß (acht und zwölf Spieler)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Die Prompts
> 151 (Polder-Bausteine `[[canal]]`, `[[dike]]`, `[[polder]]`, Windmühle,
> Giebelhaus, Polderhof, Schleuse, Wehr, Brückenregeln, Karte `polder_small`)
> und 143 (mehr als sechs Plätze in der Lobby, zwölf Spieler; seine Empfehlung
> für die Einheitengrenze gilt hier) sind erledigt (`prompts/done/…`).
> Empfohlen nach 115 (lange Brücken) und 137 (Schornstein, Fabrikbauten). Lies
> zuerst `CLAUDE.md`, dann `prompts/done/151-*` ganz (Entscheidungen, was die
> kleine Karte gezeigt hat), `prompts/done/088-karten-nach-bildvorlagen.md`, in
> `docs/MAPS.md` „Maps from picture sketches (prompt 088)“ mit den
> Polder-Bausteinen, „Bridges“, `docs/TEAMS.md`,
> `data/map_sketches/polder_small.toml`, `data/scale.toml` (`[range]`),
> `docs/AI.md`, `docs/PERFORMANCE.md`.
>
> **Vorlage** (nicht im Repo, nur lesen): `docs/.vorlagen/polder/polder.webp`,
> das Blatt mit den drei Varianten; hier zählen die **große** (links) und die
> **mittlere** (rechts oben). Die Maßstabsbalken werden ignoriert, es gelten die
> Größen des Nutzers.
>
> **Vorgaben des Nutzers:** Groß – 4 × 4 km, 12 Spieler: große Panzerverbände,
> mehrere Fronten und weitläufige Deichsysteme. Mittel – 2 × 2 km, 8 Spieler:
> dichte Gefechte um Brücken, Dörfer und Kanalübergänge. Elemente wie in 151
> (Deiche, Brücken, Schleusen und Wehre, Windmühlen und Höfe, offene Felder,
> Kanäle). „Besonders interessant wäre eine Mechanik, bei der zerstörte Brücken
> den Vormarsch ganzer Panzerverbände unterbrechen.“
>
> **Dieser Prompt läuft in drei Stufen** (mittlere Karte, große Karte, Prüfen).
> Nach jeder Stufe Bilder aus dem Spiel neben der Vorlage zeigen und ohne Halt
> weiterarbeiten.

## 1. Gemeinsames

- Beide Karten sind **spiegelsymmetrisch** an der Nord-Süd-Achse (West gegen
  Ost), (x, y) → (−x, y), mit einem **Hauptkanal auf der Achse**, der sich um
  eine **Stadt auf einer Insel** in der Mitte teilt. Alle Wahrzeichen liegen auf
  der Achse oder paarweise. Biom `forest`, Wetter klar, Land eben (Polder
  0,5–1,5 m unter dem Kanalspiegel, Deiche 3–5 m).
- **Querkanäle** teilen jede Seite in mehrere Polder. Jeder Polder ist für sich
  eine Insel für Fahrzeuge: Verbündete sind untereinander nur über Brücken
  verbunden. So entstehen **mehrere Fronten**, und eine gesprengte Brücke
  trennt nicht nur den Gegner, sondern auch die eigenen Leute.
- **Brückenarten** (aus 151): Steinbrücken für alle Fahrzeuge, Holzbrücken mit
  Lastgrenze über Nebenkanäle, Schleusen und Wehre als schmale Notwege mit
  niedriger Lastgrenze. Über den Hauptkanal mit 115 lange Brücken, sonst
  verengt der Generator das Wasser an den Brücken (als Entscheidung
  festhalten).
- **Regel für jeden Polder:** mindestens **zwei Übergänge für schwere Panzer**
  in verschiedene Richtungen und mindestens ein Notweg (Schleuse, Wehr oder
  Holzbrücke). Kein Spieler ist mit einer einzigen Sprengung eingeschlossen.
  Das als Test (Abschnitt 4).
- **Deiche** an allen Hauptkanälen mit Weg auf der Krone, dazu **Binnendeiche**
  quer durch das Land als vorbereitete Linien; Polder mit langen Feldstreifen,
  Gräben, Höfen, Mühlen, Baumreihen an Straßen, Schilf in nassen Ecken. Kein
  Wald außer kleinen Gehölzen an Höfen.
- Koordinaten in Metern (x nach Osten, y nach Süden, Mitte 0/0); beschrieben
  ist die **Westhälfte** und die Achse, die Osthälfte ist das Spiegelbild. Die
  Session übernimmt die Werte und glättet sie nach den Stufenbildern.

## 2. Mittlere Karte `polder_medium` („Polder (mittel)“ / „Polder (medium)“)

**2,0 km × 2,0 km, acht Spieler, 4 gegen 4** (auch 3 gegen 3, 2 gegen 2).
Dichte Gefechte um Brücken, Dörfer und Kanalübergänge.

- **Stadt auf der Insel:** rund, etwa 560 m Durchmesser, Kirche und Markt bei
  (0, 0), Giebelhäuser in Ringen und Radialgassen (sechzig bis achtzig Häuser),
  Kai ringsum. **Ringkanal** 35 m breit.
- **Hauptkanal** auf der Achse vom Nordrand zum Ring und vom Ring zum Südrand,
  40 m breit.
- **Querkanal West** (20 m) vom Ring bei (−300, 0) zum Westrand (−1000, 60):
  teilt die Westseite in **Nordpolder** und **Südpolder**.
- **Übergänge** (Westseite und Achse; zusammen vierzehn):
  - Insel: **Nordwestbrücke** (−295, −140) vom Nordpolder und
    **Südwestbrücke** (−295, 140) vom Südpolder auf die Insel (Stein);
  - Hauptkanal: **Nordbrücke** (0, −520) und **Südbrücke** (0, 520) (Stein, für
    alle), **Schleuse** (0, −850) und **Wehr** (0, 850) (Notwege);
  - Querkanal West: **Steinbrücke** bei (−520, 20) und **Holzbrücke** bei
    (−820, 50).
- **Dörfer:** je Seite ein Dorf im Nordpolder um (−560, −480) und eines im
  Südpolder um (−560, 500), je acht bis zwölf Häuser mit Kirche bzw. Kapelle;
  drei **Polderhöfe** und zwei **Windmühlen** je Seite (eine am Querkanal bei
  (−700, −60), eine am Hauptkanal bei (−120, 700)).
- **Deiche:** an Hauptkanal, Ring und Querkanal; ein **Binnendeich** von
  (−900, −300) nach (−350, −320) und gespiegelt im Süden.
- **Offene Felder:** je Polder ein großer Schlag ohne Gräben (etwa 400 m ×
  300 m) für Panzer.
- **Starts** (60 m eben und frei): Team West (−780, −780), (−860, −280),
  (−860, 300), (−780, 780); Team Ost gespiegelt. Zwei Lager je Polder. Gerade
  Spielernummern Team West, ungerade Team Ost; Reihenfolge so, dass kleinere
  Besetzungen gespiegelte Lager nutzen.
- **Versorgungspunkte** (neun): Markt (0, 0), umkämpft; Nordbrücke (0, −520)
  und Südbrücke (0, 520), umkämpft; Schleuse (0, −850) und Wehr (0, 850),
  umkämpft; Dorf Nord (−560, −480) und Dorf Süd (−560, 500), jeweils gespiegelt.

## 3. Große Karte `polder_large` („Polder (groß)“ / „Polder (large)“)

**4,0 km × 4,0 km** (die heutige Höchstgröße; sie braucht aus 143 nur die zwölf
Plätze), **zwölf Spieler, 6 gegen 6** (auch 4 × 3 und kleinere Besetzungen).
Große Panzerverbände, mehrere Fronten, weitläufige Deichsysteme.

- **Festungsstadt** in der Mitte: eine Stadt mit **Erdwällen und Bastionen im
  Sternform** und breitem **Festungsgraben**, wie die Vorlage sie zeigt. Die
  Wälle sind Deiche (`[[dike]]`, 5–6 m, begrünt, Wallweg auf der Krone), die
  sechs Bastionen ebene Plattformen für Geschütze; Durchmesser über die
  Bastionsspitzen etwa 900 m, Graben 40–50 m. Innen Markt und Kirche bei
  (0, 0), hundertzwanzig bis hundertsechzig Giebelhäuser in Zeilen, zwei
  Kasernenbauten, ein kleiner Hafen am Graben. **Zwei Tore** für Fahrzeuge:
  **Westtor** mit Brücke bei (−450, 0) und Osttor gespiegelt; **zwei Pforten**
  mit Stegen nur für Infanterie im Norden und Süden.
- **Hauptkanal** auf der Achse, 45 m breit, vom Nordrand zum Festungsgraben und
  vom Graben zum Südrand.
- **Zwei Querkanäle** (25 m) über die ganze Breite: **Nordkanal** bei y ≈ −900
  (vom Hauptkanal zum Westrand (−2000, −980)) und **Südkanal** bei y ≈ 900.
  Jede Seite hat damit **drei Polder**: Nord, Mitte, Süd.
- **Wahrzeichen auf der Achse:**
  - **Werk im Norden** um (0, −1500), auf beiden Ufern des Hauptkanals: Hallen,
    Schornstein (aus 137, falls vorhanden; sonst das Schöpfwerk aus 151 in
    groß), Lagerplatz, Kai, Werksbrücke;
  - **Schleusenanlage im Süden** um (0, 1500): Doppelschleuse und Wehr mit
    Schöpfwerk an einem **Sammelbecken** (See von etwa 500 m × 350 m südlich
    davon, mit Schilfufern), wie die Vorlage unten links.
- **Übergänge** (Westseite und Achse; zusammen etwa zwanzig):
  - Hauptkanal: Steinbrücken bei (0, −1150), (0, −650), (0, 650), (0, 1150); die
    **Werksbrücke** (0, −1520) und die **Schleusenanlage** (0, 1500) als Notwege
    mit niedriger Lastgrenze;
  - Festung: Westtor (−450, 0); Pforten Nord und Süd nur für Infanterie;
  - Nordkanal: Steinbrücke bei (−700, −920), Holzbrücke bei (−1500, −960);
    Südkanal ebenso bei (−700, 920) und (−1500, 960).
- **Deichsystem:** Deiche an allen Kanälen; ein **Binnendeich** je Seite von
  Nord nach Süd bei x ≈ −1100 durch alle drei Polder (alte Deichlinie, mit
  Straße auf der Krone und Durchlässen an den Querkanalbrücken); kurze
  **Schlafdeiche** quer in den Mittelpoldern. Die Deiche bilden gestaffelte
  Linien zwischen Lagern und Hauptkanal.
- **Dörfer und Höfe** (Westseite): Dorf im Nordpolder um (−1300, −1350), Dorf im
  Mittelpolder um (−1150, −450) am Binnendeich, Dorf im Südpolder um
  (−1300, 1300); acht bis zehn Polderhöfe; **Windmühlen** in einer Reihe von
  dreien am Südkanal um (−1100, 780) und einzeln bei (−1700, −300) und
  (−500, −1250).
- **Offene Felder:** je Polder ein Schlag von mindestens 700 m × 500 m ohne
  Gräben; im Mittelpolder der größte (bis 1000 m), vor der Festung. Schilf und
  Sumpf in den Außenecken.
- **Straßen:** auf den Deichkronen; je Seite eine Landstraße von Nord nach Süd
  über die Querkanalbrücken; je Polder eine Straße vom Rand zur
  Hauptkanalbrücke; Feldwege zu Höfen und Mühlen.
- **Starts** (60 m eben und frei), zwei je Polder: Team West (−1700, −1500),
  (−900, −1650), (−1800, −350), (−1800, 400), (−1700, 1500), (−900, 1650); Team
  Ost gespiegelt. Gerade Spielernummern Team West, ungerade Team Ost; Zuordnung
  und andere Teilungen (4 × 3: Nord, Mitte-West, Mitte-Ost, Süd über beide
  Seiten ist nicht sinnvoll; stattdessen Nordwest, Südwest, Nordost, Südost
  mit je drei Lagern, wozu die Mittellager geteilt werden) als Tabelle in
  `docs/MAPS.md`.
- **Versorgungspunkte** (elf): Markt der Festung (0, 0), umkämpft; Werk
  (0, −1500) und Schleusenanlage (0, 1500), umkämpft; je Seite Dorf Nord
  (−1300, −1350), Dorf Mitte (−1150, −450), Windmühlenreihe (−1100, 780), Dorf
  Süd (−1300, 1300).
- **Einheitengrenze** je Spieler aus 143 übernehmen.

## 4. Stufen

**Stufe 1 – Mittlere Karte:** `data/map_sketches/polder_medium.toml`, erzeugt
mit `just gen-sketch polder_medium`; prüfen wie unten; KI-Turnier.

**Stufe 2 – Große Karte:** `data/map_sketches/polder_large.toml`; zuerst
Kanäle, Deiche, Festungswälle, Brücken und Straßen (Fahrprobe), dann Polder,
Stadt, Dörfer, Werk, Schleusenanlage.

**Stufe 3 – Prüfen und Abschluss, für beide Karten:**

- `just map-check`, `just map-reach`: alle Starts und Ziele für Fahrzeuge
  erreichbar; jeder Polder für Fahrzeuge erreichbar.
- **Brückenprobe, als Test:** Für **jede einzelne Brücke**: ist sie gesprengt,
  bleibt jedes Lager mit jedem Ziel verbunden (für schwere Panzer über einen
  anderen Übergang). Für jeden Polder: mindestens zwei Übergänge für schwere
  Panzer und ein Notweg. Mit **allen** Steinbrücken gesprengt erreichen
  Infanterie und leichte Fahrzeuge über Schleusen, Wehre und Holzbrücken noch
  Ziele auf der anderen Seite. Dazu ein Lauf im Spiel: Eine Brücke fällt vor
  einem Panzerverband, Bilder vorher und nachher, Umweg in Sekunden.
- **Symmetrietest:** unter Spiegelung gleiche Höhen, Gelände, Weggitter,
  Objektklassen und Weglängen.
- **Sichtprüfung:** Sichtfeld-Bilder von Deichkrone, Bastion, Windmühle,
  Brückenmitte, aus dem offenen Feld und hinter einem Deich.
- **Reichweitentabelle** (indirekt 1/8) in `docs/MAPS.md`: Was erreichen
  Geschütze von den Bastionen, von den Binnendeichen, aus den Lagern? Kein
  Lager in Reichweite eines gegnerischen Lagers (auf der mittleren Karte so
  weit wie möglich; nennen, was nicht geht).
- **Ausgleich** ist durch die Spiegelung gegeben; zusätzlich die Fahrzeit von
  jedem Lager zur Stadt und zur nächsten Hauptkanalbrücke nennen, damit die
  Lager eines Teams nicht zu ungleich liegen (innerhalb eines Teams höchstens
  das Doppelte).
- **Bildrate, Tick und Wegsuche** in jeder Ansicht mit acht bzw. zwölf Spielern
  (`docs/PERFORMANCE.md`); viele Gräben und Feldstreifen sind viele kleine
  Flächen: messen und, wenn nötig, Streifen breiter machen.
- **KI-Turnier** mit voller Besetzung, halber Besetzung und 1 gegen 1, Ergebnis
  in `docs/AI.md`: Verteilt die KI ihre Kräfte auf mehrere Fronten, staut sie
  sich an Brücken, unterstützen sich Verbündete über die Querkanäle, endet es im
  Stillstand am Hauptkanal? Probleme als offene Punkte; die KI nicht umbauen.
- `just selftest`, `just lan-selftest` (acht und zwölf Plätze), Menünamen und
  Übersetzungen, Einträge in der Tabelle der Skizzenkarten in `docs/MAPS.md` mit
  Zuordnungs- und Reichweitentabelle, Test wie bei den anderen Skizzenkarten
  (zweimal erzeugt, gleiche Dateien). `just check`. Der Golden Hash ändert sich
  nicht (neue Karten; die Regeln kamen mit 151); wenn doch, Ursache finden.

## 5. Nicht Teil dieses Prompts

- Fluten von Poldern, Deichbrüche, bewegliche Brücken, Boote und Kähne (siehe
  151, Abschnitt 7).
- KI, die Brücken sprengt oder repariert, und KI-Verbesserungen für mehrere
  Fronten.
- Eine lagegetreue Karte einer echten Festungsstadt nach Geodaten.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | Mittlere Karte: Insel als abgerundetes Achteck (Mitte des Ringkanals 298 m vom Markt, West- und Ostseite gerade), nicht als Kreis; Nordwest- und Südwestbrücke bei (−297, −131) / (−297, 133) | Brücken liegen auf den Achsen des Weggitters (ns oder we); über einen schräg laufenden Ring wird das Wasser entlang der Achse breiter, als ein Steinbogen (30 m) spannt. Aus der Ferne liest sich das Achteck als runde Insel. |
| 2 | Mittlere Karte: vierzehn Übergänge = die zwölf genannten und je Seite eine Holzbrücke auf die Nordseite der Insel (−75, −298) | Der Prompt nennt „zusammen vierzehn“, zählt aber zwölf auf; so hat auch die Insel einen Notweg wie jeder Polder (Test). |
| 3 | Brücken über den Hauptkanal als lange Steinbrücken (`stone_long`, drei Bögen `ArchHigh`, 60 m, Fahrbahn von Deichkrone zu Deichkrone, `rise_m` 0,3 / 1,0, `reach_m` 50); alle anderen Brücken verengen das Wasser (Steinbogen auf 21 m, Holz auf 7 m, Schleuse 12 m, Wehr 20 m) | Vorgabe; `reach_m` 50 hält die Wassermessung der langen Brücke bei ihrem Kanal (Gräben in 150 m Abstand zählten sonst mit). |
| 4 | Stadt der mittleren Karte: 70 Giebelhäuser in Reihen (innere Ringgasse, Gassen am Markt), dazu etwa 330 Treppengiebelhäuser an den drei Ringgassen, Radialgassen und am Kai (Baustein `[[town]]`, 6 m hinter der Straße), Höfe und Gärten; große Karte 158 Giebelhäuser und etwa 340 Treppengiebelhäuser | Mit 60–80 Häusern allein wirkte die Insel von 560 m leer (Stufenbild; 151: „lockeres Städtchen“). Die Zahl der Giebelhäuser bleibt im Rahmen des Prompts, die übrigen sind ebenfalls holländische Giebelhäuser (Prompt 224). 6 m Rücksprung: der Platzierer prüft das umschließende Rechteck, an schrägen Gassen stieß es sonst auf die Straße. |
| 5 | Feldflur in Blöcken (36 bzw. 117 Blöcke von 170–260 bzw. 200–300 m) mit je eigener Streifenrichtung, Streifen 24–42 bzw. 26–46 × 90–240 m, weniger Wiese, mehr Kopfweiden (2,2–3 je 100 m Graben), Gehölze an Blockecken, Baumreihen an Blockrändern | Gegen das schematische Bild von 151 (lange gleichförmige Streifen): die Vorlage zeigt ein Mosaik kleiner Schläge in vielen Farben mit Baumreihen. |
| 6 | Offene Felder als Parzellen ohne Gräben (`[[patchwork]]`, 120 × 75 bzw. 150 × 90 m, 6 m Gras dazwischen) statt einer einfarbigen Fläche; die Landstraße und die Torstraße der großen Karte führen hindurch, die Mühle (−500, −1250) steht im nördlichen Feld | Offen für Panzer (keine Gräben) und doch wie die Vorlage gegliedert. |
| 7 | Querkanäle S-förmig, an den Brücken auf je etwa 40 m gerade (West–Ost) | Wie die geschwungenen Kanäle der Vorlage; Brücken bleiben rechtwinklig. |
| 8 | Mittlere Karte: Ecklager (−850, ∓800) statt (−780, ∓780); Binnendeich ab (−770, −306) statt (−900, −300); Schilfecken (−912, ∓912) | Die Ecklager lagen 1 562 m auseinander, in Reichweite der Hummel (1 666 m); jetzt liegt kein Lager in Reichweite einer Divisionswaffe aus einem gegnerischen Lager (Test). Die genannte Deichlinie lief durch das Lager (−860, −280). Schilfwasser am Rand ließ die Umgebung jenseits der Karte als See zeichnen (151, Entscheidung 18). |
| 9 | Dörfer der mittleren Karte: beide mit der Dorfkirche `env_church` (keine eigene Kapelle) | Es gibt kein Kapellenmodell; kein neues Modell für diesen Prompt. |
| 10 | Festung: der Wall ist der Deich an der Innenseite des Grabens (`[[canal]]` mit `dikes = "right"`, 6 m, Krone 10 m mit Wallweg), jede Bastion eine Plattform von 6 m (ein `[[dike]]` mit 96 m breiter Krone, Rampe von der Stadtstraße); Bastionsspitzen 455 m vom Markt (Durchmesser 910 m), Schultern 400 m bei ±12°, Flankenenden 360 m bei ±18°; Westtor bei (−395, 1) statt (−450, 0) | Kein neuer Baustein nötig; Rampen entstehen von selbst, wo eine Straße den Deich quert. Mit 900 m über die Spitzen liegt die Kurtine näher an der Mitte als −450; im ersten Entwurf (Spitzen 470 m, Kurtinen 325 m) las sich die Festung als sechszackiger Stern. |
| 11 | Tore: die Straße führt über die Wallkrone durch ein Torhaus (`env_fortress_gate`, 10 m Durchfahrt), nicht durch einen Einschnitt | Die Deichflanken fallen entlang kreuzender Wege mit 12 %: ein Einschnitt würde zur Rampe; ein echter Durchlass bräuchte einen neuen Baustein. |
| 12 | Vier Pforten (Nordwest, Südwest und ihre Bilder) als lange Fußgängerbrücken (`stone_long` `infantry_only`, Igel an beiden Enden) über den Graben | Spiegelsymmetrie: auf der Achse liegen die Nord- und Südbastion mit dem Hauptkanal, dort ist keine Kurtine; „im Norden und Süden“ also je eine Pforte je Seite. |
| 13 | Werksbrücke als Holzbrücke (16 t; der Hauptkanal dort auf 7 m verengt), Schleusenanlage als Schleuse (1, 1461) und Wehr (1, 1529) hintereinander, Sammelbecken als breites Kanalwasser auf Kanalspiegel (etwa 560 × 460 m, niedrige Ufer mit Schilf und Bäumen) | Schleuse und Wehr sind einspurige Übergänge; eine Doppelschleuse nebeneinander kennt der Baukasten nicht. Ein `[[lake]]` läge unter dem Polder, tiefer als der Kanal, und wäre vom Kanal getrennt. |
| 14 | Werk: je Ufer der Kraftwerksblock aus 137 mit Schornstein (gespiegelt, also zwei Schornsteine), Betonhallen, Lager, Wasserturm, Hof | Spiegelsymmetrie; der Schornstein aus 137 ist vorhanden. |
| 15 | Kasernen: die Festungshalle `env_fortress_hall` (32 × 14 m, „1944 als Kaserne genutzt“), eine je Seite | Die Baracke `env_barracks` ist eine Holzhütte von 12 × 8 m. |
| 16 | Hafen am Graben: Lagerhäuser und Stapel am Außenufer des Grabens nordwestlich der Nordbastion | Innen liegt hinter dem Graben überall der Wall. |
| 17 | Schlafdeiche: je Seite zwei nord–süd bei x ≈ −1 405 im Mittelpolder und zwei kurze west–ost bei (−700 … −560, ∓770) nördlich und südlich des großen Feldes | „Gestaffelte Linien zwischen Lagern und Hauptkanal“: Lager (x ≈ −1 800), Schlafdeich (−1 405), alter Deich (−1 100), Festung. |
| 18 | Die Holzbrücken der Querkanäle bleiben bei (−1 499, ∓958); der alte Deich bei x ≈ −1 100 hat dort, wo die Querkanäle ihn kreuzen, seine Durchlässe (der Kanal schneidet ihn), seine Kronenstraße trifft die Deichwege der Querkanäle | Die genannten Brückenorte bleiben; Brücken am Durchlass brächten 25 Übergänge. |
| 19 | Dorf Mitte bei (−1 235, −450) statt (−1 150, −450), Windmühlenreihe bei x = −1 330 … −1 160 statt um −1 100 | Neben dem alten Deich, nicht auf ihm (seine Krone liegt bei x ≈ −1 100). |
| 20 | Lager und Besetzungen: mittlere Karte 0/1 Nordpolder innen, 2/3 Südpolder innen, 4/5 Nordecke, 6/7 Südecke; große Karte 0/1 Mittelpolder Nord, 2/3 Nordpolder außen, 4/5 Südpolder außen, 6/7 Mittelpolder Süd, 8/9 Nordpolder innen, 10/11 Südpolder innen; 4 × 3 als Tabelle in `docs/MAPS.md` | Jede kleinere Besetzung nutzt gespiegelte Lager; ab 3 gegen 3 ist jeder Polder besetzt (mehrere Fronten). |
| 21 | Bewegung: die Ursache der in 151 offenen „kreisenden“ Einheiten gefunden, die naheliegende Regel (nur ein Wegpunkt nach dem ersten einer Route setzt die Zahl der Neuplanungen zurück) getestet und **nicht** übernommen | Zwei Trupps blockieren sich an der Rampe einer Allee, der abgedrängte plant neu, erreicht den ersten Wegpunkt der neuen Route und steht wieder: die Zählung beginnt jedes Mal von vorn. Die Regel beendete die Schleife (Golden Hashes gleich, alle Simulationstests grün), aber im Stuck-Audit aller Karten gaben 139 statt 82 Einheiten auf (auf 21 Karten schlechter): Neuplanen um ein Gedränge herum gelingt meist. Zurückgenommen (Commit „Revert the replan rule“), offen notiert; `path-bench --verbose` zeigt jetzt den Zustand der nicht ruhenden Einheiten. |
| 22 | KI-Turniere im Kampfmodus, 30 Minuten, normal gegen normal, gleiche Fraktionen, Seiten abwechselnd: volle Besetzung (4 gegen 4 / 6 gegen 6, je 10 Spiele je Fraktion), halbe (2 gegen 2 / 3 gegen 3, je 20), 1 gegen 1 (je 20), dazu vier verfolgte Spiele je Karte | Wie 150; die Ost-West-Lage wird berichtet, die Karte nicht dafür verbogen (Vorgabe). |
| 23 | Bildrate auf dem Mac mini (M1) neben vergleichbaren Karten derselben Sitzung: `omega_bend` (2 × 2 km) für die mittlere, `hedgerow_coast` (12 Spieler, Feld und Hecken) für die große, Armeen neben `red_canyon` (12 Spieler) | Vorgabe des Nutzers für diesen Rechner; nichts ausgedünnt. |


## Ergebnis (30.11.2026)

Alle drei Stufen ausgeführt; gemessen auf dem Mac mini (M1) der Session, Bildraten nur relativ zu Vergleichskarten auf demselben Rechner.

- **Mittlere Karte** `polder_medium` („Polder (mittel)“ / „Polder (medium)“), 2,0 × 2,0 km, Wald, klar, acht Spieler 4 gegen 4 West gegen Ost (auch 3 gegen 3, 2 gegen 2, 1 gegen 1 auf gespiegelten Lagern), spiegelsymmetrisch um x = 1 m, Skizze vom Entwurfsskript `build/polder_medium/design/` (nicht im Repo): Inselstadt als abgerundetes Achteck (Ringkanal 35 m) mit Backsteinkirche am Markt, 70 Giebelhäusern in Reihen, etwa 330 Treppengiebelhäusern an drei Ringgassen, Radialgassen und Kai, Höfen und Gärten; Hauptkanal 40 m, je Seite ein S-förmiger Querkanal 20 m: vier Polder; Deiche mit Kronenwegen und Baumreihen, Binnendeiche (3 m); vierzehn Übergänge (vier Stein- und zwei Holzbrücken auf die Insel, zwei lange Steinbrücken, Schleuse und Wehr über den Hauptkanal, je Querkanal eine Stein- und eine Holzbrücke); Feldflur in 36 Blöcken mit eigener Streifenrichtung, Gehölze, Baumreihen; je Polder ein offenes Feld aus Parzellen ohne Gräben; je Seite zwei Dörfer mit Kirche, drei Polderhöfe, zwei Windmühlen, Poldermühle, Schöpfwerk, Schilfecken; acht Lager, neun Versorgungspunkte.
- **Große Karte** `polder_large` („Polder (groß)“ / „Polder (large)“), 4,0 × 4,0 km, Wald, klar, zwölf Spieler 6 gegen 6 (4 × 3 und kleinere Besetzungen nach Tabelle in `docs/MAPS.md`), Skizze von `build/polder_large/design/`: Festungsstadt mit sechs Bastionen (Spitzen 455 m vom Markt), Wall als Deich von 6 m mit Wallweg, Bastionen als Plattformen von 6 m mit Rampen, Graben 45 m, West- und Osttor (Steinbrücke, Torhaus auf der Wallkrone), vier Pforten für Infanterie (lange Stege mit Igeln); innen Markt und Kirche, 158 Giebelhäuser in Reihen, etwa 340 Treppengiebelhäuser, Festungshalle als Kaserne je Seite, kleiner Hafen am Graben; Hauptkanal 45 m mit vier langen Steinbrücken, Werk im Norden auf beiden Ufern (Kraftwerksblöcke mit Schornstein, Hallen, Lager, Wasserturm, Werksbrücke aus Holz), Schleusenanlage im Süden (Schleuse, Wehr, Schöpfwerke) vor einem Sammelbecken von etwa 560 × 460 m; je Seite zwei Querkanäle (25 m) mit Stein- und Holzbrücke: drei Polder je Seite; alte Deichlinie nord–süd (3,5 m, Straße auf der Krone), Schlafdeiche; 117 Feldblöcke, drei große offene Felder (das mittlere 540 × 1 000 m vor der Festung), drei Dörfer je Seite, zehn Polderhöfe, Windmühlenreihe; zwölf Lager, elf Versorgungspunkte; 21 Übergänge. Einheitengrenze 80 je Spieler (143, unverändert).
- **Tests** (`gen_sketch::polder_maps_tests`, `gen_sketch::tests`, `map_sight`): Brückenprobe `polder_medium_ways` / `polder_large_ways` (jede einzelne der 16 bzw. 35 sprengbaren Brücken gesprengt: jedes Lager erreicht jeden Versorgungspunkt mit einem Tiger; jeder Polder hat schwere Übergänge in mindestens zwei andere Regionen und einen Notweg, die Insel ebenso, die Festung ihre zwei Tore und vier Pforten nur für Infanterie; alle Steinbrücken gesprengt: Panzer II und Infanterie erreichen noch 2 bzw. 4 Ziele der anderen Seite über Schleuse, Wehr und Holzbrücken), Fahrzeiten `*_drive_times` (innerhalb eines Teams höchstens 1,8- bzw. 1,9-fach), Kolonne vor gesprengter Brücke `*_column_before_a_blown_bridge` (Umweg 175 s bzw. 193 s), Fahrprobe der Festung `polder_large_drive_probe` (Tiger auf jede Bastion, durchs Westtor in 44 s auf die Nordwestbastion; Tore gesprengt: Infanterie kommt über die Pforten hinein, Panzer nicht), Symmetrie `*_is_mirror_symmetric`, Reichweiten `polder_*_ranges` (kein Lager in Reichweite einer Divisionswaffe aus einem gegnerischen Lager, auch auf der mittleren Karte nach Verlegen der Ecklager); beide Karten im Zweimal-Test (`gen_sketch::ALL`: 43). Brückenprobe im Spiel: Szene `polder_large_bridge` (acht Panzer IV vor der zweiten Hauptkanalbrücke, sie fällt vor der Spitze, die Kolonne dreht nach Norden zur ersten Brücke).
- **Prüfungen:** `map-check` 0 Fehler, 0 Warnungen; `map-reach`: befahrbar 92,0 % bzw. 95,1 %, alle Starts und Ziele im Hauptteil. Sicht (`map-sight`): Deichkrone 14,6 / 13,3 ha, hinter dem Deich 11,0 / 8,5 ha nur die eigene Seite, Brückenfahrbahn 17,2 / 16,2 ha, offenes Feld 19,2 ha, Binnendeich 16,4 / 19,2 ha, Bastion 9,9 ha, neben der Windmühle 7,2 / 14,2 ha. Reichweitentabellen und Zuordnungstabellen (Besetzungen, 4 × 3) in `docs/MAPS.md`.
- **Wegfindung und Stuck-Audit:** Die in 151 offenen „kreisenden“ Einheiten untersucht: zwei Trupps blockieren sich an der Rampe einer Allee; der abgedrängte plant neu, erreicht den ersten Wegpunkt der neuen Route (das setzt seine Neuplanungen zurück) und steht wieder vor dem blockierten Stück – ohne Ende. Die Gegenregel (nur ein späterer Wegpunkt setzt zurück) beendete die Schleife bei gleichem Golden Hash, ließ aber im Stuck-Audit aller 70 Karten 139 statt 82 Einheiten aufgeben (21 Karten schlechter); zurückgenommen, offen notiert; `path-bench --verbose` zeigt nun den Zustand nicht ruhender Einheiten. Auf `polder_large` hielt der Stuck-Audit zuerst 114 von 624 Einheiten an (Fahrzeuggruppen an den Baumreihen der langen Alleen, 6 m neben der Straßenmitte); mit 9 m Abstand 2 von 624 (mittel 1 von 528).
- **Leistung** (Mac mini M1, neben Vergleichskarten derselben Sitzung, `docs/PERFORMANCE.md`): mittel hoch 19,3–37,0 FPS (omega_bend 19,4–26,5), mittel‑Qualität 28,1–53,4; groß hoch 20,9–30,9 FPS (red_canyon 22,3–29,4), mittel‑Qualität 29,1–38,8; Armeen (8 bzw. 12 Spieler) stehend 19,3–27,2, Gefecht 16,9–20,9 FPS (red_canyon 22,1–24,6); Tick an der Einheitengrenze 6,8 ms (8 Spieler, 759 Einheiten) bzw. 7,0 ms (12 Spieler, 1 150 Einheiten, p99 10,9; red_canyon 6,2); Wegsuche 6 500 bzw. 32 400 Knoten je Anfrage, Planungsticks 4,3 bzw. 4,8 ms. Gräben und Feldstreifen kosten gegenüber den Vergleichskarten nichts Messbares, nichts ausgedünnt.
- **KI-Turniere** (`docs/AI.md`, Kampfmodus, 30 min, normal gegen normal, gleiche Fraktionen, West / Ost / Zeitablauf): mittel 4 gegen 4 16 / 15 / 9 (52 % West), 2 gegen 2 31 / 36 / 13 (46 %), 1 gegen 1 37 / 38 / 5 (49 %); groß 6 gegen 6 12 / 8 / 20 (60 %, die Hälfte Zeitablauf wie in 143/150), 3 gegen 3 15 / 22 / 43 (41 %), 1 gegen 1 18 / 41 / 21 (31 %; eine erste Serie auf dem Kartenstand vor dem Verbreitern der Alleen ergab 75 % West – die Seite schwankt, die Karte ist symmetrisch). Die KI verteilt sich auf mehrere Fronten (alle vier bzw. sechs Polder und die Insel), unterstützt Verbündete über die Steinbrücken der Querkanäle (große Karte deutlich, mittlere selten), staut sich nicht an Brücken (Ausnahme in einer ersten Serie: T-34 hielten zum Kämpfen 15 Minuten auf einer einspurigen Brücke), endet nicht im Stillstand am Hauptkanal; Schleuse, Wehr, Werksbrücke, Holzbrücken und Pforten nutzt sie nicht, die Festung betritt sie fast nur im 1 gegen 1.
- **Selbsttests:** `LAN_MAP=polder_medium LAN_CLIENTS=1 LAN_COMPUTERS=6 just lan-selftest` (acht Plätze, mit kooperativer Mission) und `LAN_MAP=polder_large LAN_CLIENTS=3 LAN_COMPUTERS=8 just lan-selftest` (zwölf Plätze, vier Instanzen) bestanden, erster Tick 2,5 s bzw. 5,6 s nach dem Start in der Lobby; `just selftest` bestanden (nur die bekannten Meldungen „Invalid polygon data“ aus `hud_icons.gd`, hier 66); `just check` grün (935 Tests, Formatierung, Clippy, Geodaten-, Klang-, Übersetzungs- und GLB-Prüfung). **Golden Hash unverändert** (keine Regeländerung; die erprobte und verworfene Bewegungsregel änderte ihn ebenfalls nicht).
- **Bilder** (nicht im Repo; Vorlage neben Spiel): Stufe 1 `build/polder_medium/stage1/compare_{top,oblique,town,west}.png`, `details.jpg`; Stufe 2 `build/polder_large/stage2/compare_{top,oblique,fortress,west}.png`, `details.jpg`; Stufe 3 (Endstand) `build/polder_medium/stage3/` und `build/polder_large/stage3/` (dieselben Vergleiche, `details.jpg`, Brückenprobe `bridge_test.jpg`, Sicht `sight/sight.png`, Erreichbarkeit `reach.png`); Messungen `build/polder_large/perf/`, Turnierlogs `build/polder_medium/ai/`, `build/polder_large/ai/`.
- **Offen:** Aus der Ferne wirken beide Karten geordneter als die Vorlage: mit den Maßen des Nutzers (Kanäle 20–45 m) sind die Kanäle viel schmaler als im Bild, die Feldflur überwiegt, es gibt weniger Bäume, der Werkskomplex ist kleiner, die Stadt bleibt lockerer als die gemalte; die Gräben der Polder zeichnet die Darstellung als erhabene helle Wasserflächen (wie in 151). Wegsuche: eine Schleife zweier sich blockierender Trupps (je ein Trupp im Benchmark der mittleren und der großen Karte) ohne Gegenregel; die KI nutzt Schleuse, Wehr, Werksbrücke, Holzbrücken und Pforten nicht, betritt die Festung kaum, hält Panzer zum Kämpfen auf einspurigen Brücken an; die Hälfte der 6‑gegen‑6- und 3‑gegen‑3‑Spiele endet im Zeitablauf (143); die Ost-West-Anteile schwanken zwischen Serien und Fraktionen (Karte nicht verbogen); Bildrate nur auf dem M1 gemessen; der Umgebung jenseits des Randes zeichnet am Ende des nördlichen Querkanals eine breite Wasserfläche (Darstellung).
