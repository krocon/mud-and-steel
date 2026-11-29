# Prompt 147 – Karte nach Bildvorlage: Heckenküste (Bocage, Dörfer, Strand mit Bunkern, zwölf Spieler)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Prompt 143
> (sehr große Karten, zwölf Spieler; seine Empfehlung für Größe und
> Einheitengrenze gilt hier) ist erledigt (`prompts/done/143-*`). Empfohlen nach
> 124 (Gräben, Draht, Trichter als Skizzen-Bausteine). Lies zuerst `CLAUDE.md`,
> dann `prompts/done/088-karten-nach-bildvorlagen.md` ganz, in `docs/MAPS.md`
> „Objects“ (Hecken und Mauern: für Panzer zu, für Infanterie offen), die Karte
> **`farms`** (Feldwege mit Hecken und Lücken für Panzer; Heckenabstände) und
> „Maps from picture sketches (prompt 088)“ ganz (besonders `[[field]]`,
> `[[patchwork]]`, `[[farm]]`, `[[village]]`, `[[wood]]`, `[[river]]`,
> `[[crossing]]`, `[[shoal]]`, `[[lake]]` mit Meer, `sea`), „Bridges“; in
> `docs/ARCHITECTURE.md` Sicht (Hecken sperren die Sicht bis zu ihrer
> Kataloghöhe, „bocage“), Wegfindung (Hindernisse für große Einheiten),
> „Destruction“ und die Regeln zum Niederwalzen
> (`prompts/done/093-panzer-mauern-ueberrollen-mg.md`);
> `data/destruction.toml` (`env_hedge`, Mauern, `crush_min_mass_kg`),
> `data/objects.toml`, `data/terrain.toml`, `data/scale.toml` (`[range]`),
> `docs/TEAMS.md`, `docs/SOURCES.md`, `crates/cli/src/gen_sketch.rs`,
> `docs/AI.md`, `docs/PERFORMANCE.md`.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/heckenkueste/heckenkueste.webp`. Genau ansehen. Ein mit KI
> erzeugtes, frei erfundenes Bild einer Heckenlandschaft an der Küste. Der
> Titelkasten nennt 12 Spieler und 4 km × 4 km, das Bild ist aber breiter als
> hoch; der Maßstabsbalken ist unstimmig und wird ignoriert. Die Karte bekommt
> einen neutralen Namen; die Landschaft der Normandie von 1944 ist das Vorbild
> und steht nur in `docs/MAPS.md` und `docs/SOURCES.md`.
>
> **Beschreibung des Nutzers** (gilt als Vorgabe): ausgelegt auf
> Infanteriekämpfe, Panzergefechte und taktische Hinterhalte. Küstenabschnitt mit
> Bunkern, Strandhindernissen und Verteidigungsstellungen; Bocage mit hohen
> Hecken und schmalen Durchfahrten; kleine Dörfer mit Kirchen, Bauernhöfen und
> Ruinen; zahlreiche Flussübergänge und Steinbrücken; offene Felder für
> Panzerverbände; Waldstücke und Hecken für Hinterhalte der Infanterie; zwölf
> Startpositionen und mehrere neutrale Kontrollpunkte. **„Panzer können nicht
> überall querfeldein fahren. Die wenigen Durchgänge durch die Hecken werden zu
> wichtigen taktischen Positionen.“**
>
> **Dieser Prompt läuft in vier Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Eine Karte `hedgerow_coast` (im Spiel „Heckenküste“ / „Hedgerow coast“) für
**zwölf Spieler, 6 gegen 6** (Team West gegen Team Ost; auch kleinere
Besetzungen): Bauernland aus kleinen Feldern, die von **Wallhecken** umschlossen
sind, mit Hohlwegen, Dörfern, Gehöften, Bächen mit Steinbrücken und einem
Strand mit Bunkern am Nordrand. **Fahrzeuge kommen nur durch die Durchfahrten
der Hecken**; Infanterie kommt überall durch, langsam und ungesehen.

Die Vorlage zeigt:

- **Meer und Strand** am Nordrand: Brandung, Sandstrand mit Tschechenigeln und
  Pfählen, **Bunker** am Dünenrand, Landungsstege bzw. Wracks im Wasser, vier
  bis fünf Wege vom Strand ins Land;
- ein **Flickenmuster kleiner Felder** (Getreide, Stoppel mit Garben, Wiese,
  Gemüse, Obst), jedes von dunklen Hecken mit Bäumen eingefasst;
- ein **Kirchdorf** in der Mitte an einer Kreuzung, mehrere **Weiler** und
  **Gehöfte**, zwei **Ruinen auf Kuppen** (eine Abtei im Nordwesten, eine
  befestigte Ruine im Nordosten), zerschossene Häuser mit Rauch;
- **Bäche** mit **Steinbrücken** im Westen und Osten;
- **Waldstücke** an den Rändern, Baumreihen an Straßen;
- geschwungene Landstraßen und Feldwege;
- **zwölf Lager**: vier hinter dem Strand, vier am Südrand, je zwei am West- und
  Ostrand; **neun Sterne**.

Die Vorlage ist nur Vorbild für Anordnung und Wirkung.

## 2. Größe und Symmetrie

- **6,0 km × 4,0 km**, wenn Prompt 143 das trägt; sonst die dort empfohlene
  Größe (alle Maße aus Abschnitt 4 im gleichen Verhältnis verkleinern, nicht
  unter 4,0 km × 2,664 km; die Feldgrößen bleiben gleich, es werden weniger
  Felder). Biom `forest`, Wetter klar.
- **Spiegelsymmetrisch** an der Nord-Süd-Achse (West gegen Ost), (x, y) →
  (−x, y): Die Lager der Vorlage liegen schon so. Gelände, Hecken mit ihren
  Durchfahrten, Bäche, Brücken, Dörfer, Starts und Ziele gespiegelt; das
  Kirchdorf und zwei weitere Orte liegen auf der Achse. Die Küste ist für beide
  Teams die Nordflanke. Hausvarianten, Feldfrüchte und Farben dürfen sich
  unterscheiden, solange Weggitter, Sicht und Objektklassen gespiegelt gleich
  sind (das prüft der Symmetrietest).

## 3. Wallhecken: der Kern der Karte

Das Spiel kennt Hecken (`env_hedge`: für Panzer zu, für Infanterie offen,
sperren die Sicht, 600 Trefferpunkte) und die Karte `farms` hat schon
Heckenwege mit Lücken. Zuerst dort nachsehen, was davon trägt, und nur ergänzen,
was fehlt.

- **Neues Objekt `env_hedge_bank`** (Wallhecke): ein Erdwall von etwa 1–1,5 m
  Höhe und 1,5–2 m Breite, darauf dichte Hecke und Bäume, zusammen 3–5 m hoch.
  Maße mit Quelle nach `docs/SOURCES.md` (Berichte und Vermessungen der
  Heckenlandschaft von 1944); Modell als Segment wie `env_hedge`, mit Varianten
  (mit Baum, mit Lücke im Bewuchs), Vorschaubild, `just units-web-sync`.
- **Regeln** (über `data/objects.toml` und `data/destruction.toml`, keine neue
  Regelart, wenn es geht):
  - **Fahrzeuge:** gesperrt für alle, **auch für schwere Panzer** (kein
    Niederwalzen: `crush_min_mass_kg = 0`). Das ist die Vorgabe des Nutzers.
  - **Infanterie:** kommt durch, deutlich langsamer als durch eine einfache
    Hecke (vorhandene Art von Verlangsamung an Objekten verwenden).
  - **Sicht und Feuer:** sperrt die Sicht bis zur Kataloghöhe, auch für
    Panzerkommandanten; stoppt flache Geschosse wie eine Mauer bis zur Wallhöhe,
    darüber wie Laub. Infanterie **an** der Hecke sieht hindurch und ist
    gedeckt, wenn es die Regel für besetzte Deckung an Objekten schon gibt;
    sonst offener Punkt.
  - **Zerstörung:** zäh (Richtgröße 2500–3500 Trefferpunkte je Segment, das
    Vier- bis Sechsfache der einfachen Hecke); Sprengwirkung schwerer Kaliber
    und Sprengladungen der Pioniere reißen eine **Lücke** (`gone`), durch die
    dann Fahrzeuge passen. Wer keine Durchfahrt hat, kann sich also eine
    sprengen: teuer, laut, langsam.
  - **Der Golden Hash ändert sich** (neue Klasse in den Regeltabellen);
    gewollter Regelzuwachs: Ursache prüfen, Hash neu setzen, im Commit nennen.
    Vergleichslauf auf `farms` zeigt gleiche Ergebnisse wie vorher.
- **Durchfahrten:** Lücken von 4–5 m (ein Panzer passt, zwei nicht) mit
  Feldgatter (vorhandener Zaun als Tor, überfahrbar). **Jedes Feld hat ein bis
  zwei Durchfahrten**, selten drei; sie liegen so, dass ein Panzerweg quer durch
  die Felder im Zickzack führt und nie geradeaus. Je Durchfahrt gibt es auf der
  anderen Feldseite eine Stelle, von der aus sie zu sehen ist (Stellung für
  Pak, Panzerfaust, MG).
- **Hohlwege:** Feldwege zwischen zwei Wallhecken, 1–2 m eingetieft, 4–6 m
  breit: schnelle, gedeckte Wege, in denen ein Wrack alles sperrt.
- **Skizzen-Baustein `[[bocage]]`** (in `docs/MAPS.md` beschreiben): ein Gebiet
  als Polygon; der Generator teilt es in unregelmäßige Felder von 120–280 m
  Kantenlänge (Vierecke, an Wegen und Bächen ausgerichtet, deterministisch aus
  dem Seed), setzt Wallhecken auf alle Feldgrenzen, Durchfahrten nach der Regel
  oben, Feldfrüchte je Feld (wie `[[patchwork]]`), Garben und Heuhaufen,
  einzelne Bäume. Schalter: Feldgröße, Durchfahrten je Feld, Anteil offener
  Grenzen (für die offenen Felder in Abschnitt 4). Mit `mirror = "x"` oder über
  die vorhandene Spiegelung erzeugt er beide Hälften gleich. Bestehende
  Skizzenkarten bleiben Bit für Bit gleich.

## 4. Aufbau

Richtwerte in Metern für 6 km × 4 km (x nach Osten, y nach Süden, Mitte 0/0).
Beschrieben ist die **Westhälfte** und die Achse; die Osthälfte ist das
Spiegelbild. Die Session übernimmt die Werte und glättet sie nach den
Stufenbildern.

- **Küste:** Meer (`sea`) am Nordrand bis y ≈ −1650; **Strand** 120–150 m breit
  bis y ≈ −1500, leicht gebogen; dahinter eine **Dünenstufe** von 8–12 m, für
  Fahrzeuge nur an **Strandausgängen** zu nehmen: auf der Achse (0, −1500), bei
  (−1250, −1500) und bei (−2350, −1500). Der Strand ist eine schnelle, offene
  Querverbindung von West nach Ost unter den Augen der Bunker.
- **Strandverteidigung** (gespiegelt, also für beide Teams gleich; sie gehört
  niemandem): Bunker (`fort_bunker_mg`) am Dünenrand bei (−350, −1480),
  (−1000, −1470), (−1800, −1480) mit Schussfeld über den Strand und auf die
  Ausgänge; Tschechenigel (`fort_hedgehog`), Höckerhindernisse und Stacheldraht
  in zwei Reihen auf dem Strand mit Gassen an den Ausgängen; Sandsackstellungen
  und Grabenstücke (`fort_trench_section`, mit 124 `[[trench]]`) auf der Düne;
  Wracks bzw. Pfähle im flachen Wasser als Kulisse aus vorhandenen Objekten.
  Geschützbunker und Landungsstege als eigene Modelle sind offene Punkte.
- **Kirchdorf** auf der Achse um (0, −200): Kirche, Platz, zwölf bis sechzehn
  Häuser an einer Kreuzung von vier Straßen, Mauern, ein paar Ruinen (vorab
  beschädigte Häuser, falls Prompt 134 das gebracht hat; sonst intakte).
- **Nordweiler** auf der Achse um (0, −850) und **Süddorf** auf der Achse um
  (0, 790), je sechs bis acht Häuser.
- **Abteiruine auf einer Kuppe** (15–20 m) um (−1500, −1000): Mauerreste,
  Ruinenhäuser, ein Ring aus Trockenmauern (Burg- bzw. Ruinenteile aus 139
  verwenden, falls erledigt; sonst vorhandene Mauern und Steinhäuser). Sicht
  über Strand und Hinterland.
- **Gehöfte** (`[[farm]]`): bei (−1180, −330), (−1300, 550), (−2100, −700),
  (−2000, 1000), (−450, 1300) und weitere verstreut; ein **Weiler am Bach** bei
  (−1750, 250).
- **Westbach:** vom Westrand (−3000, 900) → (−2000, 600) → Brücke (−1700, 130)
  → Brücke (−2200, −400) → (−2300, −1000) → Brücke der Küstenstraße
  (−2330, −1300) → Mündung am Strand (−2350, −1600). 12–18 m breit, flach:
  **Infanterie überall, Fahrzeuge nur über die drei Steinbrücken und eine Furt**
  (`[[shoal]]`) bei (−2100, 250). Ufer mit Bäumen und Büschen.
- **Südbach:** entspringt in einem Teich bei (−900, 420), fließt über die
  Brücke (−600, 800) nach (−150, 1150), trifft auf der Achse sein Spiegelbild
  und läuft nach Süden zum Rand (0, 2000), mit einer Brücke auf der Achse bei
  (0, 1500) (Bach dort kurz West-Ost geführt, Brücke Nord-Süd) und einer Furt.
  Zusammen **neun Steinbrücken** (vorhandene Steinbrücke, keine langen Brücken
  nötig) und vier Furten.
- **Heckenland** (`[[bocage]]`): alles zwischen Düne, Bächen, Dörfern und
  Wäldern, etwa zwei Drittel der Landfläche.
- **Offene Felder für Panzer:** zwei große Schläge ohne Hecken (nur niedrige
  Raine, Garben, einzelne Bäume): ein **Südfeld** beiderseits der Achse um
  (0, 250), etwa 1200 m × 500 m zwischen Kirchdorf und Süddorf, und je ein
  **Randfeld** um (−2300, 100), etwa 700 m × 500 m. Wer sie quert, ist schnell
  und von den Heckenrändern aus zu sehen.
- **Wald:** Stücke von 200–500 m am Rand bei (−2750, 0), (−2800, 1700),
  (−1600, 1750) und kleine Gehölze im Heckenland (je Seite fünf bis sechs),
  Baumreihen an den Landstraßen.
- **Straßen:** eine **Küstenstraße** hinter der Düne von Rand zu Rand
  (y ≈ −1300); eine **Mittelstraße** von Rand zu Rand durch das Kirchdorf
  (y ≈ −200, über die Brücke (−1700, 130) ausweichend); eine **Südstraße** durch
  das Süddorf (y ≈ 800 bis 1000); die **Achsenstraße** vom Strand durch
  Nordweiler, Kirchdorf und Süddorf zum Südrand; dazu Hohlwege und Feldwege zu
  jedem Gehöft und Lager. Landstraßen 8–10 m, alles geschwungen.
- **Relief:** sanft gewellt (Kuppen 10–20 m), Bachtäler 5–8 m eingetieft, zur
  Küste leicht abfallend.

## 5. Spiel

- **Starts** (60 m eben und frei, auf Wiesen mit Zelten als Kulisse, jedes Lager
  mit **zwei Ausfahrten** durch seine Hecken): Team West (−2400, −1400),
  (−780, −1400), (−2750, −530), (−2750, 560), (−2400, 1450), (−900, 1500);
  Team Ost gespiegelt. Die beiden Lagerpaare nahe der Achse stehen sich auf
  1,5 km gegenüber; prüfen, dass zwischen ihnen keine direkte Sicht und kein
  gerader Fahrweg ohne Durchfahrt liegt. Gerade Spielernummern Team West,
  ungerade Team Ost, in einer Reihenfolge, bei der kleinere Besetzungen
  gespiegelte Lager nutzen; Zuordnung als Tabelle in `docs/MAPS.md`.
- **Versorgungspunkte** (elf): Kirchdorf (0, −200), umkämpft; Nordweiler
  (0, −850) und Süddorf (0, 790), umkämpft; Abteiruine (−1500, −1000) und
  gespiegelt; Gehöft (−1180, −330) und gespiegelt; Weiler am Bach (−1750, 250)
  und gespiegelt; Strandbatterie (−1000, −1470) und gespiegelt.
- **Was die Karte erzwingt** (jede Aussage in Stufe 4 mit Bild oder Test
  belegen):
  - **Panzer** fahren von Durchfahrt zu Durchfahrt, über Hohlwege, Straßen und
    die offenen Felder; jede Durchfahrt ist ein Engpass und ein möglicher
    Hinterhalt. Der Weg durch drei Felder ist zwei- bis dreimal so lang wie die
    Luftlinie.
  - **Infanterie** geht quer durch, ungesehen, und erreicht jede Durchfahrt vor
    den Fahrzeugen; im Heckenland sieht man selten weiter als ein Feld.
  - **Sprengen** öffnet neue Wege (Pioniere, schwere Artillerie) und nimmt dem
    Gegner die Gewissheit, wo ein Panzer herkommt.
  - **Brücken** sperren Fahrzeuge, nicht Infanterie; die Furten sind der zweite
    Weg.
  - **Strand** und offene Felder sind schnell und tödlich.
- **Reichweiten** (indirekt 1/8, Sicht und direktes Feuer 1/4): Tabelle in
  `docs/MAPS.md` wie in Prompt 123; im Heckenland zählt weniger die Reichweite
  als die Sichtweite: mittlere und größte Sichtweite je Gebiet (Heckenland,
  offenes Feld, Strand, Kuppe) messen und nennen.
- **Einheitengrenze** je Spieler aus 143 übernehmen.

## 6. Stufen

**Stufe 1 – Wallhecke und Baustein:** Abschnitt 3: Modell, Regeln, `[[bocage]]`;
eine Ansichtskarte `bocage_test` (800 m × 800 m: zwölf Felder, zwei Hohlwege,
ein Gehöft, ein offenes Feld); Tests: Panzer kommt nicht durch die Hecke, wohl
durch die Durchfahrt; Infanterie kommt durch; Sicht endet an der Hecke;
Sprengladung und schweres Kaliber reißen eine Lücke, durch die ein Panzer passt;
ein Wrack im Hohlweg sperrt ihn.

**Stufe 2 – Gelände und Verkehr:** `data/map_sketches/hedgerow_coast.toml` mit
Küste, Düne, Relief, Bächen, Brücken, Furten, Straßen, Hohlwegen, Starts und
Zielen, erzeugt mit `just gen-sketch hedgerow_coast`.

**Stufe 3 – Heckenland und Orte:** `[[bocage]]`, offene Felder, Dörfer,
Gehöfte, Ruinen, Wald, Strandverteidigung.

**Stufe 4 – Prüfen und Abschluss:**

- `just map-check hedgerow_coast`, `just map-reach hedgerow_coast`: alle Starts
  und Ziele für Fahrzeuge erreichbar; **jedes Feld für Fahrzeuge erreichbar**
  (kein eingeschlossenes Feld); für Infanterie alles Land.
- **Durchfahrten-Probe:** Zahl der Durchfahrten je Feld als Verteilung; Fahrweg
  eines Panzers zwischen zehn Punktepaaren gegen die Luftlinie; mit je einer
  gesperrten Durchfahrt bleibt jedes Ziel erreichbar.
- **Symmetrietest:** unter Spiegelung gleiche Höhen, Gelände, Weggitter,
  Objektklassen und Weglängen.
- **Sichtprüfung:** Sichtfeld-Bilder aus einem Feld, an einer Hecke, an einer
  Durchfahrt, im Hohlweg, vom offenen Feld, von der Abteiruine, aus einem
  Strandbunker.
- **Bildrate, Tick, Wegsuche und Sicht** in jeder Ansicht mit zwölf Spielern
  (`docs/PERFORMANCE.md`): Die Karte hat sehr viele Heckensegmente
  (Größenordnung zehntausende); Objektindex, Sichtstrahlen und Darstellung
  (Instanzen, ferne Vereinfachung) messen und, wenn nötig, Segmente länger
  machen oder die Feldgröße anheben und festhalten.
- **KI-Turnier** 6 gegen 6, 3 gegen 3 und 1 gegen 1, auch mit vertauschten
  Seiten, Ergebnis in `docs/AI.md`: Findet die KI die Durchfahrten, stauen sich
  ihre Panzer, nutzt die Infanterie die Hecken, sprengt sie Lücken, endet es im
  Stillstand? Probleme als offene Punkte; die KI nicht umbauen.
- `just selftest`, `just lan-selftest` (zwölf Plätze), Menüname und Übersetzung,
  Eintrag in der Tabelle der Skizzenkarten in `docs/MAPS.md` mit Zuordnungs-,
  Sicht- und Reichweitentabelle, Test wie bei den anderen Skizzenkarten (zweimal
  erzeugt, gleiche Dateien), `just catalog-doc`, `docs/ARCHITECTURE.md`
  („Destruction“, Wallhecke), `docs/ASSETS.md`, `docs/SOURCES.md`. `just check`.

## 7. Nicht Teil dieses Prompts

- Heckenschneider an Panzern als Ausrüstung (wäre eine neue Regel und ein
  eigener Prompt; hier sprengen nur Pioniere und schwere Kaliber).
- Eine Landungsmission mit Booten (Prompt 119 und eine Mission nach dem Muster
  von 121), Geschützbunker, Landungsstege, Schiffe.
- KI-Verbesserungen für Engstellen und Hinterhalte.
- Eine lagegetreue Karte eines echten Küstenabschnitts nach Geodaten.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung (vorläufig) | Grund |
|---|---|---|
| Segmentlänge der Wallhecke | 8 m (`Short` 4 m für kurze Läufe), Stücke überlappen sich (höchstens 7,6 m Abstand) | Zehntausende Stücke bleiben halb so viele wie mit 3-m-Stücken; ein zerstörtes Stück lässt zwischen den überlappenden Nachbarn eine Lücke von etwa 7 m, durch die ein Panzer fährt (mit 3 m nicht: der Pfad braucht eine freie 4-m-Zelle). |
| Maße | Wall 1,2 m hoch, 2 m breit, mit Hecke 3,8 m; `Tree` 9 m, `Thin` 2,4 m | Quellen (Blumenson; Rhino tank; St-Lo): Wall 3–12 ft, im Mittel 4 ft; Hecke 1–4,6 m. |
| Verlangsamung der Infanterie | Neues Objektfeld `infantry_speed_pct` (15 %) in `data/objects.toml`, nach dem Muster des Trümmerbands (Prompt 135), solange der Wall steht | Keine neue Regelart, nur ein Feld; eine einfache Hecke bremst nicht, der Wall kostet etwa 3 s je Querung. |
| Geschosse „bis zur Wallhöhe wie Mauer, darüber wie Laub“ | Der Wall hält flache Geschosse bis zur vollen Höhe auf (wie Hecke, Baum, Mauer) | Das Geschossmodell kennt keinen Teilstopp durch Laub; eine Unterscheidung wäre eine neue Regel. Offen. |
| Infanterie an der Hecke sieht hindurch | Über die vorhandene Regel: die eigene 8-m-Sichtzelle sperrt nie; Deckung über die Deckungsplätze an Objekten, die Panzer sperren | Beide Regeln gibt es; „sieht immer hindurch, wenn sie an der Hecke steht“ wäre neu (offen). |
| Zerstörung | 3 000 Trefferpunkte, erst ab 10 cm (`min_caliber_mm`); 15 cm: zwei Treffer, 10,5 cm: drei; Panzerkanonen bis 8,8 cm nichts | Zäh wie verlangt (fünfmal die Hecke); Panzerfeuer über die Hecke zermürbt sie nicht. |
| Sprengladung der Pioniere | Neuer Befehl `DemolishObject` für Barrieren (Klassen mit `remains = "gone"`: Wallhecke, Hecke, Mauer, Geländer): 30 s Arbeit, Kosten, Ladung legen, 35 m zurück, 15 s Zünder, 15-cm-Explosion; Knopf „Sprengen“ (vorher „Brücke“) | Es gab nur Sprengen von Brücken und Tunneln; der Prompt verlangt Lücken durch Pioniere. Die KI nutzt den Befehl nicht (KI nicht umbauen). |
| Breite der Durchfahrten | 5–9 m (so breit wie nötig, damit eine 4-m-Pfadzelle quer durch frei wird; am Raster geprüft); ein Ort, an dem bis 12 m keine Zelle frei wird, wird nicht genommen; auf der Karte 5–10 m (Mittel 5,5 m, eine mit 10 m am Westbach) | 4–5 m reichen nur, wenn die Lücke genau auf dem Pfadraster liegt; schräge Hecken brauchen bis 8 m. Ein Panzer passt, zwei nebeneinander nicht. |
| Ein Feld ohne Durchfahrt | Zugelassen, wenn es erreichbar ist (eines je Seite, an einem Gehölz: der Generator hält den Waldrand für geschlossen, im Spiel kommt man daran vorbei); der Test prüft, dass jedes Feld erreichbar ist | Die Planung rechnet vorsichtig (Waldrand, Kartenrand, Wasser geschlossen), damit kein Feld abgeschnitten wird. |
| Gerader Weg zwischen den Lagern hinter dem Strand | Keine Sicht zwischen ihnen (Test); gefahren wird über die Küstenstraße, die der Prompt von Rand zu Rand verlangt (1 645 m für 1 562 m Luftlinie) | Die Küstenstraße hinter der Düne verbindet die beiden Lager zwangsläufig; jeder andere Weg führt durch Durchfahrten. |
| Sichtpunkte | Marker `view_field/hedge/gap/lane/open/bunker/beach_w/_e` für `just map-sight`; im Symmetrietest nur für Infanterie | Die Sichtbilder verlangen Punkte im Feld, an der Hecke, in der Lücke, im Hohlweg, hinter dem Bunker. |
| Hohlwege | 5-m-Weg, Wälle 13 m auseinander (Mitte 7,5 m neben dem Weg, bei Straßen 2,5 m neben dem Rand), 1,2 m eingetieft, Böschung unter 40 % | 4–6 m zwischen den Wällen ließen schräg verlaufenden Wegen keine zusammenhängende Pfadzellenkette; mit 11 m riss die Kette unter 45° an den Stoßstellen der Stücke (ein Stück der Mittelstraße war abgeschnitten); unter 60 % kommt Infanterie überall heraus. |
| Feldgröße | 120–260 m (Prompt: 120–280) | Echte Felder waren kleiner (Quellen: bis 91 m bzw. 200 × 400 yd); die Spielgrößen folgen dem Prompt. |
| Dünenstufe | Das ganze Hinterland als `[[mesa]]` 9 m über dem Strand, Hang 35 %, zwei Reihen Felsbrocken gegen Fahrzeuge, drei Rampen je Seite (Achse, ±1 250, ±2 250 statt ±2 350: neben der Bachmündung) | Vorhandene Bausteine (Prompt 129); Infanterie klettert überall. |
| Bachtäler | 9–13 m tief statt 5–8 m (`through_hills`: Bach auf Strandhöhe) | Der Bach muss durch die Dünenstufe ins Meer; ein Bach auf der Hochfläche stürzte an der Düne 9 m hinab. |
| Bäche | Flach (Infanterie watet überall), dichte Baumgürtel an beiden Ufern sperren Fahrzeuge außer an Brücken und Furten | Kein Gelände ist „für Infanterie offen, für Fahrzeuge zu“; dichte Bestände wirft kein Panzer um. |
| Südbäche auf der Achse | Treffen sich nicht; acht statt neun Steinbrücken | Ein Bach auf der Achse kreuzte die Achsenstraße, eine Nord-Süd-Brücke über einen West-Ost-Bach auf der Achse lässt sich nicht spiegelsymmetrisch bauen. |
| Lager hinter dem Strand | y = −1 360 statt −1 400 | Die 60-m-Ebene der Lager hätte sonst die Dünenkante eingeebnet. |
| Höckerhindernisse | `fort_dragon_teeth` als Kartenobjekt (sperrt Fahrzeuge, nicht zerstörbar), `[[row]] variant` | Gab es nur als Pionierwerk; kein neues Modell nötig. Goldener Hash bleibt dafür gleich (nur benutzte Arten zählen). |
| Restflächen | Flächen unter 1 600 m² (40 × 40 m) zwischen Wällen, Wald und Wasser sind keine Felder und bekommen keine Durchfahrt | Ecken am Bach ließen sich mit keiner Durchfahrt öffnen; ein Feld des Prompts ist 120–280 m groß. |
| Streifen hinter der Düne | Das Heckenland beginnt bei y = −1 370; der Streifen hinter der Dünenkante bleibt offen (Bunker, Gräben, die Wege von den Lagern zu den Ausgängen) | Zwischen Felsbrocken der Düne, Rampeneinschnitten und Wällen war der Streifen für Fahrzeuge abgeschlossen; Felder, deren Durchfahrt in ihn führte, waren abgeschnitten. |
| Tor der Abtei | Die Torkante der Ringmauer läuft achsparallel (Tor nach Norden) | Ein schräges Tor (10 m Durchgang) ließ im 4-m-Pfadraster keine zusammenhängende freie Zellkette; der Abteihof war für Fahrzeuge nicht erreichbar. |
| Obstwiesen | Junge Eichen statt Blütenbäumen | Die Vorlage zeigt Sommer; der Blütenbaum blüht rosa. |
| Spielernummern | 0/1 hinter dem Strand nahe der Achse, 2/3 im Süden nahe der Achse, 4/5 Westrand/Ostrand Nord, 6/7 Rand Süd, 8/9 hinter dem Strand außen, 10/11 Südwest/Südost | Kleinere Besetzungen nutzen gespiegelte Lager, 1v1 trifft sich über das Kirchdorf und den Strand. |
| Build-Ordner | `CARGO_BUILD_BUILD_DIR` auf `target/cargo-build` dieses Worktrees | Der gemeinsame `build-dir` unter `dev.nosync` vermischte die Zwischenprodukte der parallelen Worktrees; die Golden-Hash- und Bit-für-Bit-Prüfungen sind mit dem eigenen Ordner wiederholt. |

## Ergebnis (29.11.2026)

- **Wallhecke `env_hedge_bank`** („Wallhecke (Segment)“ / "Hedgerow bank (one segment)"; Bauplan `assets-src/blueprints/neutral/env_hedge_bank.toml`, Generator `hedge_bank` in `tools/blender/kit/parts_neutral.py`): Erdwall 1,2 m hoch, 2 m breit, mit Gras, darauf dichte Hecke bis 3,8 m; Varianten `Segment` (8 m), `Tree` (mit Eiche, 9 m), `Thin` (Lücke im Bewuchs, 2,4 m), `Short` (4 m); jede mit `_Far`-Mesh (110–130 Dreiecke) ab 220 m. Vorschaubild `godot/assets/thumbnails/env_hedge_bank.png` (der Vorschaubild-Renderer zeigt bei Umgebungsobjekten jetzt nur das Nah-Mesh), Katalog mit Quellen (`docs/SOURCES.md`), `docs/UNIT_CATALOG.md`, `web/units/`.
- **Regeln:** sperrt jedes Fahrzeug (auch schwere Panzer, keine Brechgrenze), Infanterie 15 % Tempo im Wall (neues Objektfeld `infantry_speed_pct`, etwa 3 s je Querung), sperrt Sicht und Geschosse bis zur Höhe, 3 000 Trefferpunkte ab 10 cm (`min_caliber_mm`; 15 cm: zwei Treffer), nichts bleibt (`gone`). Neuer Befehl `DemolishObject`: Pioniere sprengen Barrieren (Wallhecke, Hecke, Mauer, Geländer; Knopf „Sprengen“, Regeln `[object]` in `data/works.toml`). Tests `crates/sim/tests/hedgerow.rs`.
- **Golden Hash geändert** (Commit ce3422ed, gewollt): die Regeltabellen (Objekte, Sicht, Zerstörung, Arbeiten) wachsen; mit den alten Regeldateien gibt der neue Code die alten Hashes und dieselben Endzustände. `0x0d0e_b707_39d9_ba26` → `0x283d_db88_7393_28a4`, Wirtschaft `0x8948_37fd_bc98_c5da` → `0xa10f_ea4d_4c09_3d7e`. Die Höckerhindernisse als Kartenobjekt (`fort_dragon_teeth`) ändern ihn nicht (nur benutzte Arten zählen).
- **Skizzen-Baustein `[[bocage]]`** (`crates/mapgen/src/gen_sketch/bocage.rs`): Feldgitter mit gewellten Reihen, Feldfrüchte (Getreide, Grün, Acker, Stoppel mit Heuhaufen, Wiese mit Einzelbäumen, Obstwiese), Wälle an jeder Feldgrenze, beidseits jedes Weges (13 m Gasse) und am Rand; Durchfahrten am 4-m-Pfadraster geprüft (5–9 m, Orte ohne Öffnung bis 12 m werden nicht genommen), Zickzack-Regel, Gatter; Hohlwege (`[[road]] sunken_m`), `[[row]] variant`. Alle anderen Skizzenkarten Bit für Bit gleich (`just gen-sketch` aller Karten, nur `bocage_test` und `hedgerow_coast` geändert).
- **Ansichtskarte `bocage_test`** (800 × 800 m): 18 Felder (5 mit einer, 12 mit zwei, eines mit drei Durchfahrten), Hohlwege, Gehöft, offenes Feld; `just bocage-test-shots`, Test `bocage_test_fields_have_gaps_and_are_reached`.
- **Karte `hedgerow_coast`** („Heckenküste“ / "Hedgerow coast", Menü mit Beschreibung), 6,0 × 4,0 km, zwölf Spieler, 6 gegen 6 West gegen Ost, spiegelsymmetrisch; Skizze aus einem Entwurfsskript (nicht im Repo): Strand mit drei MG-Bunkern je Seite, Igeln, Draht, Höckern und Pfählen unter einer 9-m-Dünenstufe mit drei Rampen je Seite, offener Streifen hinter der Dünenkante; 275 Felder je Seite (0,16–6,2 ha), 33 686 Wallstücke (ein Drittel der 102 470 Objekte), 344 Durchfahrten je Seite (76 Felder mit einer, 192 mit zwei, 6 mit drei, eines am Gehölz ohne, aber erreichbar); Kirchdorf auf der Achse, Nordweiler, Süddorf, Weiler am Bach, Abteiruine auf 17-m-Kuppe (Tor achsparallel), sieben Gehöfte je Seite, West- und Südbach mit acht Steinbrücken und vier Furten, Südfeld und zwei Randfelder, Wälder und Gehölze. Startzuordnung, Sicht- und Reichweitentabelle in `docs/MAPS.md`.
- **Prüfungen:** `just map-check` ohne Fehler; `map-reach`: 86,2 % des Landes für Fahrzeuge, größter Fahrzeugteil 97,1 %, alle Starts und Versorgungspunkte für Panzer erreichbar, jedes Feld für Panzer und Schützengruppe (Test `hedgerow_coast_gaps_and_ways`); Durchfahrten-Probe: zehn Feldpaare 450–750 m, Panzerweg 1,22–2,40 × Luftlinie (Mittel 1,64); jede fünfte Durchfahrt einzeln gesperrt → alle Ziele bleiben erreichbar; 79 % der Durchfahrten aus der Feldmitte sichtbar; Symmetrietest `hedgerow_coast_is_mirror_symmetric` grün; Lager 0/1 sehen sich nicht. Sicht (`map-sight`, Bilder `build/hedgerow_coast/sight/sight_sheet.png`): Feld 80 m im Mittel (größte 169 m), an der Hecke 99 m, in der Lücke 85 m, Hohlweg 79 m (Spiegelbild 12 m), offenes Feld 165 m, Abteihof 52 m, hinter dem Bunker 155 m, Strand 157 m (Spielsicht 250 m).
- **Messungen** (M1 dieser Session, gegen `test_huge_city` direkt nacheinander, `docs/PERFORMANCE.md`): Bildrate in allen Ansichten −4 … +18 % (Übersicht 19,8 gegen 16,8 FPS), zwölf Armeen 8,1 gegen 6,1 ms je Tick (Budget 50 ms), Sichtphase 0,083 gegen 0,068 ms, Wegsuche wie dort; nichts ausgedünnt.
- **KI-Turnier** (`docs/AI.md`, Seiten bei jedem Spiel getauscht, 30 Minuten): 6v6 normal 12 Spiele, alle im Zeitlimit (Kämpfe, aber keine Entscheidung, wie auf `test_huge_city`); 3v3 normal 3/4/9 (West/Ost/Zeitlimit), 3v3 schwer 3/6/1, 2v2 normal 9/3/4, 1v1 normal 11/8/1 (de/su) und 2/7/3 (us/de), 1v1 schwer 2/6/12; über alle entschiedenen Spiele West 30, Ost 34. Die Panzer der KI finden die Durchfahrten (6v6: 188 von 801 übrigen Panzern am Ende in Heckenfeldern), stauen sich nicht an ihnen (79 bewegungsunfähig durch Kettentreffer), die Infanterie nutzt die Wälle nicht gezielt als Deckung, niemand sprengt Lücken; die KI wurde nicht verändert.
- `just check` grün (883 Tests), `just selftest` grün (zweimal; die bekannten 37 „Invalid polygon data“ der HUD-Zeichen, im ersten Lauf 67), `just lan-selftest` mit `hedgerow_coast` und zwölf Plätzen (Host, drei Clients, acht Computer) bestanden.
- **Bilder:** `build/bocage_test/stage1/compare_*.png`, `build/hedgerow_coast/stage2/compare_*.png`, `build/hedgerow_coast/stage3/compare_*.png` (Vorlage neben Spiel) und `survey_hedgerow_coast_*.png`, `build/hedgerow_coast/sight/sight_sheet.png`.
- **Offen:**
  - KI: wartet nicht an Durchfahrten, nutzt Wälle nicht als Deckung, sprengt keine Lücken; zwölf KIs entscheiden kein Spiel in 30 Minuten; Ostlastigkeit in 1v1 schwer (25 % West) und 3v3 schwer (33 %), 2v2 dagegen 75 % West – nicht an der Karte ausgeglichen (Entscheidung des Nutzers).
  - Geschosse über der Wallhöhe wie Laub (Teilstopp) und „Infanterie an der Hecke sieht immer hindurch“ wären neue Regeln (Entscheidungen-Tabelle).
  - Fahrweg durch die Felder 1,64 × Luftlinie im Mittel (1,22–2,40), nicht überall zwei- bis dreimal; die Lager hinter dem Strand verbindet die verlangte Küstenstraße fast gerade (1 645 m für 1 562 m), Sicht haben sie keine.
  - Infanterie erreicht eine Durchfahrt nicht immer vor den Fahrzeugen (auf Wegen ist der Panzer schneller).
  - Der Abteihof sieht wegen der Ringmauer nur 52 m im Mittel; die Sicht über Strand und Hinterland hat man nur von der Mauer.
  - Acht statt neun Steinbrücken (die Südbäche treffen sich nicht auf der Achse); Geschützbunker und Landungsstege als eigene Modelle (Abschnitt 7).
  - Bildrate auf dem M1 Max nicht gemessen (nur relativ auf dem M1); Hohlweg-Sicht des Spiegelbilds kleiner (Sichtraster 2 m gegen die Achse versetzt).
