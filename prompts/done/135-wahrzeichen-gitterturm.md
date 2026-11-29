# Prompt 135 – Wahrzeichen: eiserner Gitterturm, 300 m, zerstörbar

> In einer frischen Session im Repo-Ordner ausführen. Lies zuerst `CLAUDE.md`, dann
> `prompts/done/078-hochhaeuser.md` (hohe Bauten: Kamera bleibt über Gebäuden,
> Auswahlringe, Zustände) und `prompts/done/020-zerstoerung.md`; in
> `docs/ARCHITECTURE.md` „Destruction“, Sicht, Geschossflug und Wegfindung um
> Objekte; `data/destruction.toml`, `data/objects.toml`; in `docs/ASSETS.md`
> Gebäude, Budgets und modulare Varianten; `docs/SOURCES.md`, `docs/SCALE.md`,
> `docs/CONTROLS.md` (Zoom, Neigung), `docs/PERFORMANCE.md`. Ist Prompt 115
> (lange Brücken: Stahlfachwerk, Einsturzzustand) erledigt, auch dessen Ergebnis;
> dessen Fachwerk-Material wiederverwenden.
>
> **Vorlage** (nicht im Repo, nur lesen): `docs/.vorlagen/eisenturm/eisenturm.webp`.
> Hier zählt nur der **Turm** mit seinem Platz. Vorbild ist der Pariser Turm von
> 1889, ein Bauwerk ohne Schutzrechte; gebaut wird nach veröffentlichten Maßen
> und eigenen Zeichnungen, nicht nach Modellen Dritter und nicht nach anderen
> Spielen. Im Spiel heißt er neutral „Eisenturm“ / „Iron tower“.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Ein Wahrzeichen `env_tower_iron` als Kartenobjekt: ein eiserner Gitterturm in
**echter Größe** (Größen sind 1:1), der im Spiel als Gelände zählt (vier Füße
als Hindernis, Durchfahrt darunter), von überall auf der Karte zu sehen ist,
**in Stufen zerstört werden kann** und beim Einsturz ein Trümmerfeld hinterlässt.

## 2. Maße und Quellen

Echte Maße mit Quelle in `docs/SOURCES.md` eintragen und danach bauen; Richtwerte
zum Prüfen: Höhe des Bauwerks um 300 m, quadratischer Grundriss um 125 m
Seitenlänge, vier schräge Füße auf gemauerten Sockeln, drei Plattformen (um
57 m, 115 m und 276 m), große Bögen zwischen den Füßen unter der ersten
Plattform. Stand 1944 (keine späteren Antennenaufbauten, keine Reklame). Weichen
die Quellen von den Richtwerten ab, gelten die Quellen.

## 3. Modell

- **Gitterwerk nicht als Geometrie:** Hauptgurte und Plattformen als schlichte
  Körper, das Fachwerk dazwischen als Flächen mit Durchsicht-Textur (Alpha-Test,
  kachelbar, selbst gezeichnet). Budget: so viele Dreiecke wie ein großes
  Gebäude aus 078, höchstens das Doppelte; in `docs/ASSETS.md` festhalten.
- **Zustände** (modulare Teile wie bei Gebäuden):
  - `Intact`;
  - `Damaged`: Spitze oberhalb der zweiten Plattform abgeknickt oder
    abgebrochen, verbogene Träger, Brandspuren, Trümmer am Fuß;
  - `Ruin`: eingestürzt. Die vier Fußstümpfe bis etwa zur ersten Plattform
    stehen schief, der Rest liegt als **langes Trümmerband** in Fallrichtung
    über dem Park.
- **Einsturz als Bild:** kurze Bewegung (Knicken und Fallen in einer Richtung),
  Staubwolke, Ton; nur Darstellung, die Simulation schaltet den Zustand in einem
  Tick um.
- **Schatten und Fernsicht:** Der Schatten ist sehr lang; prüfen, dass er nicht
  flackert und die Schattenreichweite nicht für die ganze Szene verschlechtert
  (sonst Schattenwurf des Turms begrenzen und festhalten). Ferne Ansicht mit
  vereinfachter Stufe.
- **Vorschaubild** `godot/assets/thumbnails/env_tower_iron.png`
  (`just thumbnails --only=env_tower_iron`), `just units-web-sync`.

## 4. Kamera

Die Kamera schaut aus der Höhe schräg herab; ein Bauwerk von 300 m ragt hinein.
Zuerst die Kamerahöhen in jeder Zoomstufe und Neigung messen und dann das
Einfachste wählen, das gut aussieht:

- der Turmteil oberhalb einer Höhe unter der Kamera wird **weich ausgeblendet**
  (im Shader, abhängig vom Abstand zur Kamera), sodass man in der Nahansicht
  durch den Turm auf den Platz sieht und er in der Fernansicht ganz dasteht;
- Einheiten unter und hinter dem Turm bleiben sichtbar und anwählbar (Regel für
  verdeckte Einheiten aus 078 wiederverwenden);
- die Kamera fährt nicht in den Turm hinein.

Die echte Höhe bleibt. Nur wenn nichts davon trägt, eine Verkleinerung
vorschlagen und begründet als offene Frage an den Nutzer festhalten, nicht
selbst entscheiden.

## 5. Regeln (Simulation)

- **Grundriss:** vier Fußsockel als feste Hindernisse (je etwa 25 m × 25 m,
  nach Quelle); dazwischen und darunter **frei befahrbar und begehbar**. Der
  Platz unter dem Turm ist ein Kreuzweg.
- **Sicht und Feuer:** Gitterwerk sperrt die Sicht nicht. Die Füße sperren Sicht
  und Geschosse wie Mauerwerk. Deckung: gering (hinter einem Fuß gut). Keine
  Besatzung, kein Aufstieg, keine Beobachter auf dem Turm (das wäre eine neue
  Regelart: offener Punkt).
- **Zerstörung:** eigene Klasse in `data/destruction.toml`. Der Turm ist zäh:
  sehr viele Trefferpunkte (Richtgröße: das Zehn- bis Zwanzigfache einer
  Kirche); **nur schwere Wirkung zählt** (Geschosse und Sprengwirkung ab etwa
  10 cm Kaliber, Bomben, Sprengladungen der Pioniere, explodierende Lager).
  Panzerkanonen kleiner Kaliber und MG tun nichts. Beschädigt bei 50 %,
  zerstört bei 0.
- **Fallrichtung:** deterministisch aus der Richtung des letzten Treffers (wie
  bei fallenden Bäumen, Sinustabelle), auf acht Richtungen gerundet.
- **Trümmerband:** beim Einsturz ein Streifen von etwa 250 m × 40 m in
  Fallrichtung: sperrt Fahrzeuge, bremst Infanterie und gibt ihr Deckung, sperrt
  die Sicht bis zu einer niedrigen Höhe. Was im Streifen steht, nimmt Schaden:
  Gebäude und Bäume werden zerstört, Einheiten erleiden schweren Schaden
  (einfach halten: ein fester Wert je Klasse; mit Test). Die Fußstümpfe bleiben
  Hindernisse.
- Alles in Festkomma, ohne Zufall außer `sim::Rng`, ohne Iteration über
  `HashMap`. **Der Golden Hash ändert sich** durch die neue Klasse und die neue
  Regel (Trümmerband); das ist ein gewollter Regelzuwachs: Ursache prüfen, Hash
  neu setzen und im Commit nennen. Ein Vergleichslauf auf einer Karte ohne Turm
  zeigt gleiche Ergebnisse wie vorher.
- **KI:** behandelt den Turm als Hindernis und schießt nicht gezielt darauf. Die
  Wegsuche rechnet nach dem Einsturz neu (wie bei gesprengten Brücken).

## 6. Stufen

**Stufe 1 – Modell und Kamera:** Abschnitt 2 bis 4, `Intact`; eine Ansichtskarte
`tower_test` (600 m × 600 m, Park, Turm in der Mitte, ein paar Häuser als
Größenvergleich); Bilder in jeder Zoomstufe.

**Stufe 2 – Regeln und Zustände:** Abschnitt 5, `Damaged` und `Ruin`,
Einsturzbild; Tests: Durchfahrt unter dem Turm, Sicht durch das Gitter, kein
Schaden durch kleine Kaliber, Einsturz in jede der acht Richtungen, Trümmerband
sperrt Fahrzeuge, Schaden im Streifen, zweimal gleicher Lauf ergibt gleichen
Hash.

**Stufe 3 – Abschluss:** Bildrate mit Turm in jeder Ansicht
(`docs/PERFORMANCE.md`), Gefechtsreihe (Artillerie bringt den Turm zum Einsturz)
als Bilder, `docs/ARCHITECTURE.md` („Destruction“), `docs/ASSETS.md`,
`docs/SOURCES.md`, `just catalog-doc`. `just check`, `just selftest`.

## 7. Nicht Teil dieses Prompts

- Die Stadtkarte (Prompt 136) und die Großstadthäuser (Prompt 134).
- Beobachter oder Scharfschützen auf dem Turm, Aufzüge, Beleuchtung bei Nacht.
- Weitere Wahrzeichen (Triumphbogen, Kuppelbau, Kathedrale).

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung |
|---|---|
| Maße | nach fr.wikipedia „Tour Eiffel“: 300 m Bauwerk, 312 m mit Fahnenmast (Katalog 312 m), Grundquadrat 125 m (124,90 / 74,24 m außen/innen), Sockel 25 m im Quadrat und 4 m hoch, Füße 54° geneigt, Bögen 74 m breit und 39 m hoch, Plattformen 57,63 m (70,69 m), 115,73 m (40,96 m), 276,13 m (18,65 m); 7 300 t Eisen; Anstrich 1907–1954 gelbbraun. Kurve der Beine zwischen den Plattformen, Breite der Beine und Gurte, Fries, Pavillons, Galerie und Laterne Urteilswerte (`docs/SOURCES.md`). Keine Antenne von 1943 (Prompt: keine späteren Aufbauten, Form nicht belegt) |
| Grundriss in der Simulation | neue Form `Shape::Feet` (`feet_mm` in `data/objects.toml`): vier Quadrate von 25 m an den Ecken des 125-m-Quadrats; alles, was eine Form prüft (Weg, Sicht, Geschosse, Deckung, Kamera-Dach), prüft die vier Füße (`MapObject::parts`). Füße sperren alle und Sicht/Geschosse bis 8 m (Sockel 4 m plus dichter Beinfuß), dazwischen 75 m frei. Statt vier Einzelobjekten: ein Objekt behält eine Trefferpunktzahl, einen Zustand und eine Fallrichtung |
| Nur schwere Wirkung | Klassenfelder `min_caliber_mm = 100` und `shelled`: jede Explosion (Granate, Rakete, Bombe, Ladung, explodierendes Lager) und jeder Bodentreffer direkten Feuers ab 10 cm im 125-m-Quadrat zählt wie ein Volltreffer (Gitter über dem Boden getroffen), Treffer auf die Füße auch. 90 000 Punkte (15 Kirchen): rund 40 Granaten 15 cm, 80 × 10,5 cm, 36 Bomben SC 250 |
| Pioniere | eine Sprengladung zählt, wenn sie im Quadrat detoniert; einen Befehl „Objekt sprengen“ gibt es nicht (nur Brücken, Tunnel) und er wurde nicht ergänzt (neue Befehlsart mit HUD): offener Punkt |
| Fallrichtung | Flugrichtung des letzten Treffers (Granaten: Abschussort → Einschlag), auf 45° gerundet (`fall_step_deg`) |
| Trümmerband | 250 × 40 m ab Turmmitte in Fallrichtung (`[class.debris]`, `DebrisBand` im Zustand der Zerstörung, gehasht sobald es eins gibt): sperrt Fahrzeuge (nie walzbar), Sicht bis 3 m, Infanterie 33 % Tempo, 40 % Deckung (über `crater_catches`); was beim Fall darin steht: Objekte mit Trefferpunkten (Häuser, Bäume, Mauern) zerstört, jeder Soldat −70 von 100, jedes Fahrzeug −700 von 1 000; Besatzungen folgen ihrem Gebäude, Flugzeuge und Mitfahrer verschont. Spielwerte ohne Quelle |
| Fußstümpfe | Ruine sperrt alle bis 8 m wie die Füße; sie verdeckt wie jede Ruine keine Sicht (Regel aus 020) |
| Vorab als Ruine gesetzt | liegt entlang seiner Ausrichtung, das Band sperrt von Beginn an, trifft aber nichts |
| Modell | eigener Generator `iron_tower` (`kit/tower.py`), Gurte/Plattformen als Körper, Fachwerk als Quads des neuen Slots `Lattice` mit eigenem Shader (`env_lattice.gdshader`: prozedurales, kachelbares Muster, Alpha-Test mit 4×4-Bildschirm-Dither, Linien gefiltert); Varianten `Intact` (+ `Intact_Far`), `Damaged` (Schaft bei 190 m gebrochen, 45 m hängen abgeknickt), `Ruin` (Stümpfe 44–58 m, schief), `Debris` (Band). Budget 12 000 (doppelt 078), gebaut 2 600–5 500 |
| Kamera | Kamerahöhen gemessen (`build/tower-shots/stage1/camera_heights.txt`: normale Neigung 10,7–287 m, flach 6–136 m, steil bis 319 m, 600 m Abstand 544 m). Ausblenden im Shader: steht der Turm (Achse bis 90–170 m) zwischen Kamera und Blickpunkt, verschwindet er oberhalb eines Schnitts über 30 m; tiefe Kamera (< 120 m) schneidet 10 m unter ihrer Sichtlinie am Turm (die untersten 22 m mit Füßen und Bögen bleiben), hohe (> 260 m) 10 m unter sich selbst, darüber steht er ganz; alles bis 30 m um die Kamera verschwindet. Echte Höhe bleibt, keine Verkleinerung |
| Verdeckte Einheiten | Regel aus 078 (Auswahlringe mit Durchscheinen-Pass) unverändert; Anwählen prüft keine Objekte. Kamera-über-Dach-Regel sieht nur die 8-m-Füße |
| Schatten | ganzer Turm wirft Schatten (Schattenpass ohne Ausblenden, Linien 1,8-fach); Schattenreichweite der Szene unverändert, Flimmern in Standbildern nicht gesehen, in Bewegung nicht geprüft |
| Ferne Ansicht | `Intact_Far` (ohne Gurte, grobe Felder) ab 1 100 m |
| Darstellung | eigener Knoten `world/iron_tower.gd` statt MultiMesh (Fernstufe, Brandspuren, Band in Fallrichtung, Einsturz); Einsturz 6 s: Stümpfe sofort, Rest über 50 m kippt 5°, dann in Fallrichtung um und sinkt, danach Band, Staub entlang des Bands, Ton `building_collapse` (vorhandener Klang, tiefer, dreimal) |
| KI | erteilt nie `AttackObject`, schießt also nicht gezielt; Wege nach dem Einsturz neu wie bei jeder Zerstörung (Test) |
| Ansichtskarte | `tower_test` 600 × 600 m: Park, Kreuzweg unter dem Turm auf gepflastertem Platz, Häuser aus 134, Kirche, Mietshaus, Bauernhaus; Szenario `tower_fight` (Batterie ML-20 im Südosten, Turm fällt nach Nordwesten) |
| Golden Hash | ändert sich nur durch die gewachsenen Regeltabellen (Objekte, Sicht, Zerstörung): Demo Seed 42 vorher/nachher, jede Einheit an derselben Stelle (`0xea2c…9f4e` → `0x112c…b86e`); `economy_golden_hash` `0x9057…50ea` → `0xbb81…7912` |

## Ergebnis (29.11.2026)

- Tests `crates/sim/tests/iron_tower.rs`: Füße sperren / Platz frei, Panzer und Infanterie unter dem Turm durch, Sicht durch das Gitter / ein Fuß verdeckt, kleine Kaliber (7,5 cm, 8,8 cm) tun nichts / 10,5 cm im Quadrat und auf dem Fuß zählen, Einsturz in alle acht Richtungen (und gerundet), Band sperrt Fahrzeuge und bremst Infanterie (488 → 915 Ticks über 100 m), Schaden im Streifen + gleicher Hash, Neuplanung beim Einsturz, vorab gesetzte Ruine.
- Bilder: `build/preview/env_tower_iron/` (Vorschaublatt), `build/tower-shots/stage1/` (jede Zoomstufe, Neigungen, Kamerahöhen), `build/tower-fight/` (Beschuss, Einsturz, Band).
- Bildrate (`just tower-bench`): hoch 102–120 FPS, mittel 120 (Grenze der Anzeige).
- Offen: Sprengbefehl der Pioniere für Objekte; Schattenflimmern in Bewegung nicht geprüft; Beobachter auf dem Turm (neue Regelart); im Fernbild am Kartenrand erscheinen ferne Bäume dunkel (unabhängig vom Turm, nicht untersucht).
