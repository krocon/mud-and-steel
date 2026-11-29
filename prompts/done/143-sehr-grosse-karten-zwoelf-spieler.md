# Prompt 143 – Sehr große Karten und zwölf Spieler

> In einer frischen Session im Repo-Ordner ausführen. Lies zuerst `CLAUDE.md`, dann
> `docs/TEAMS.md` ganz (Teams, Plätze, Lobby: bisher höchstens 6 Plätze),
> `prompts/done/037-teams-ki-slots.md`, in `docs/MAPS.md` das Kartenformat
> (Raster 2 m, „Measurements (`test_large`, 4 km × 4 km)“, Grenze der Skizzen bei
> 4 km), `docs/PERFORMANCE.md` ganz (Budgets, `just bench`, `just bench-view`),
> `docs/DETERMINISM.md`, `docs/LAN.md`, `docs/ONLINE.md`, `docs/AI.md`; im Code
> `crates/sim/src/map.rs`, `path.rs`, `positions.rs`, `sim/vision.rs`
> (`MAX_PLAYERS`), `crates/net` (Lobby-Protokoll), `crates/cli/src/gen_sketch.rs`,
> `crates/editor`, die Lobby- und Menüszenen in `godot/`.
>
> **Anlass:** Prompt 145 will eine Stadtkarte für **zwölf Spieler** bauen, größer
> als alles bisher. Heute enden Karten bei 4 km Kantenlänge und die Lobby bei
> sechs Plätzen. Dieser Prompt klärt mit Messungen, wie groß eine Karte sein
> darf und hebt die Grenzen an, soweit die Budgets es tragen.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe die Messwerte als
> Tabelle zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

- Karten bis **6 km × 4 km** (24 km², das Anderthalbfache von heute), wenn die
  Messungen es tragen; sonst die größte Größe, die im Budget bleibt, mit
  Begründung.
- **Zwölf Spieler** in einer Partie: Simulation, Lobby (Einzelspieler, LAN,
  Steam), Farben, Anzeige, KI, Turnier.
- **Mehr als zwei Teams** wählbar (z. B. 4 × 3 oder 3 × 4), soweit
  `SimConfig::teams` und die Siegregel das schon tragen; nur Lücken in Lobby und
  Anzeige schließen.

## 2. Stufe 1 – Messen, bevor etwas gebaut wird

Eine Testkarte `test_huge` (6 km × 4 km, erzeugt wie `test_large`, zwölf Starts
in zwei Teams) und eine dichte Variante (etwa 2500 Gebäude wie `river_city`,
hochgerechnet auf die Fläche). Dafür die Größengrenze in einem Arbeitsstand
anheben. Messen und mit `test_large` vergleichen:

| Größe | Was |
|---|---|
| Speicher | Höhen- und Geländeraster, Weggitter je Bewegungsklasse, Sicht je Spieler (zwölf Spieler!), Objektindex; Gesamtspeicher des Spiels |
| Ladezeit | Karte laden, Gelände-Mesh, Import |
| Tick | Zeit je Tick bei 0, 500, 1500, 3000 Einheiten, verteilt auf zwölf Spieler; schlechtester Tick |
| Wegsuche | längster Weg quer über die Karte, je Bewegungsklasse; Neuberechnung nach gesprengter Brücke |
| Sicht | Zeit für die Sichtberechnung von zwölf Spielern mit geteilter Sicht |
| Bildrate | jede Ansicht, über Stadt und Wald, mit Gefecht (`just bench-view`) |
| Netz | Größe der Befehle und Prüfsummen je Tick bei zwölf Spielern (Lockstep), Zeit bis zum Start in der LAN-Lobby |
| Minikarte und Nebel | Auflösung und Zeit bei 6 km |
| Gespeicherte Spiele und Wiederholungen | Größe, Ladezeit |

Ergebnis als Tabelle in `docs/PERFORMANCE.md`, mit dem Urteil: Welche Größe und
welche Einheitenzahl bleiben im Budget? Wo sind die drei größten Kosten?

## 3. Stufe 2 – Grenzen anheben

Nur was die Messung verlangt, in dieser Reihenfolge und so einfach wie möglich:

- **Kartengröße:** Grenze in Skizzen-Generator, Karteneditor, `map-check`,
  Kartenformat und Simulation auf die getragene Größe; Stellen mit fest
  eingebauten 4 km finden (auch Festkomma-Wertebereiche: Abstände und Quadrate
  von Abständen bei 6 km × 4 km dürfen in `sim::Fixed` nicht überlaufen; mit
  Test an den Kartenecken).
- **Engpässe** aus der Messung beheben, wenn es ohne Regeländerung geht (z. B.
  Sichtraster je Team statt je Spieler bei geteilter Sicht, Weggitter erst bei
  Bedarf je Klasse, gröbere Minikarte). Keine Threads in `crates/sim`, keine
  Floats, keine Iteration über `HashMap`.
- **Zwölf Plätze:** Lobby-Protokoll und Oberfläche (Einzelspieler, LAN, Steam)
  von 6 auf 12 Plätze, Platz *i* bleibt Spieler *i*; ältere Karten und
  gespeicherte Spiele laden wie bisher. Protokollversion erhöhen, wenn sich das
  Format ändert (`docs/LAN.md`).
- **Zwölf Farben**, klar unterscheidbar auf Gelände, Minikarte und im Nebel,
  auch für Farbfehlsichtige (Paar aus Farbe und Zeichen bzw. Nummer am Marker);
  Vorschlag als Bild, vorläufig entscheiden.
- **Teams:** In der Lobby je Platz ein Team von 1 bis 6 wählbar; Vorgabe aus
  `[[start]]` der Karte. Siegregel, geteilte Sicht, Pings, Punktetafel und
  Ergebnisbildschirm mit drei und vier Teams prüfen.
- **Anzeige:** Spielerliste, Punktetafel, Rohstoffanzeige der Verbündeten,
  Ergebnisbildschirm für zwölf Einträge.
- **KI:** zwölf Computerspieler laufen im Zeitbudget (Denkzeit je Tick über die
  Spieler verteilen, falls nötig); `just ai-tournament` mit mehr als zwei
  Spielern je Seite.

**Golden Hash:** Bestehende Karten und Partien müssen Bit für Bit gleich laufen.
Ändert sich der Hash, Ursache finden; nur wenn eine Regel sich gewollt ändert
(das ist hier nicht vorgesehen), neu setzen und im Commit nennen.

## 4. Stufe 3 – Prüfen und Abschluss

- Tests: Partie mit zwölf Spielern in zwei, drei und vier Teams bis zum Sieg;
  Determinismus (zweimal gleicher Lauf, gleicher Hash) auf `test_huge`;
  Festkomma an den Kartenecken; Laden alter Karten und Spielstände.
- `just lan-selftest` mit mehr als zwei Instanzen (so viele, wie der Rechner
  trägt; mindestens vier), `just selftest`, `just bench`, `just bench-view` auf
  `test_huge`.
- `docs/TEAMS.md`, `docs/MAPS.md` (neue Grenze, Tabelle der Größen),
  `docs/PERFORMANCE.md`, `docs/LAN.md`, `docs/ONLINE.md`, `docs/CONTROLS.md`
  (falls sich die Anzeige ändert). `just check`.
- **Empfehlung für Prompt 145** festhalten: Kartengröße, Zahl der Gebäude,
  Obergrenze für Einheiten je Spieler bei zwölf Spielern.

## 5. Nicht Teil dieses Prompts

- Die Karte selbst (Prompt 145) und ihre Bauten (Prompt 144).
- Karten über 6 km × 4 km, nachladbare Kartenteile, feineres oder gröberes
  Raster als 2 m.
- Mehr als zwölf Spieler, Zuschauerplätze, Beitritt in laufende Partien.
- Online-Tests über Steam mit zwölf echten Spielern (nur was ohne zweite
  Maschine prüfbar ist; der Rest als offener Punkt).

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | Grenze: **höchstens 6 km Kantenlänge und 24 km² Fläche** (6 × 4 km, 4 × 6 km, 4,8 × 5 km), eine Prüfung `sim::map::check_extent` für Simulation (`Map::load`), Skizzen-Generator (vorher 4 km), Karteneditor (vorher 8 km, neue Karte 6 × 4 km wählbar) und `map-check` | Die Messung trägt 6 × 4 km (Speicher × 1,5, Laden 4,3–4,7 s, Bildrate 2–16 % unter `test_large` auf demselben Rechner, Festkomma mit viel Luft). Die Simulation nahm vorher bis 16 km; die Grenze dort verhindert ungeprüfte Größen. Alle vorhandenen Karten liegen darunter (`coastal_heights` 6,0 × 3,4 km, `landing_gulf` 5,0 × 4,4 km; Test über alle Karten). |
| 2 | `test_huge` mit dem Generator von `test_large` als Ausschnitt: quadratische 6-km-Karte, nur die mittleren 4 km bleiben (`--depth-m`), zwölf Starts in zwei Reihen auf der Startwiese (`--players` bis 12) | Ein rechteckiger Generator hätte jede Lage (Fluss, Dörfer, Hügel, Wege) neu verteilen müssen; der Ausschnitt ist wenig Arbeit und ändert die quadratischen Testkarten nicht (Bit für Bit geprüft). |
| 3 | Dichte Variante `test_huge_city` = `river_city` × 5/3 (`tools/scale_sketch.py`), 6 259 Gebäude statt „etwa 2 500 hochgerechnet“ | Hochgerechnet ergibt `river_city` (3 042 Gebäude auf 8,6 km²) 8 450, die Angabe „2 500“ hochgerechnet etwa 7 000; die skalierte Skizze behält die Straßen und füllt größere Blöcke: 6 259, nah genug an der Dichte einer echten Stadtkarte. |
| 4 | Sicht bleibt **je Spieler**, nicht je Team; nur das Nebelbild des Teams (`Sim::vision_states`) wird spielerweise statt zellweise gemischt (2,43 → 0,48 ms bei sechs Verbündeten, gleiche Werte, Test) | Wer welche Einheit sieht und die Tarnung (Prompt 052) hängen am einzelnen Spieler; je Team würde die Regeln ändern. 1,48 MB je Spieler, 17,7 MB bei zwölf, sind kein Engpass. |
| 5 | Weggitter, Wegsuche-Budget und Sichtbudget unverändert | Das Weggitter (47 MB Schlacht, 117 MB Basisbau) ist kein Engpass; das Budget von 32 768 Knoten je Tick ist eine Regel (Golden Hash). Dass es bei zwölf KIs auf 6 km jeden Tick voll läuft, steht als größter Kostenpunkt in der Empfehlung (Einheitenzahl), nicht als Regeländerung. |
| 6 | Brückensprengung, die die Karte teilt (bis 93 ms in einem Tick auf `test_huge_city`, 32 ms schon auf `river_city`): **offen**, nicht behoben | Die Region muss dann über die halbe Karte neu beschriftet werden; schneller ginge es nur mit einem anderen Verfahren (Aufwand) oder einer Regeländerung. Einmaliges Ereignis. |
| 7 | LAN: während des Ladens 180 s Zeitlimit je Gegenstelle bis zu ihrem ersten Lockstep-Paket (`Link::set_loading`), danach wieder 3–10 s; **Protokollversion bleibt 10** | Ursache des Abbruchs aus 142 nachgewiesen (ohne Änderung bricht `alpine_city` mit „peer disconnected“ ab, mit Änderung besteht es). Das Leitungsformat ändert sich nicht (auch nicht für zwölf Plätze: `LobbySetup::slots` war schon eine Liste). Ein abgestürzter Mitspieler fällt während des Ladens erst nach 180 s auf. |
| 8 | **Zwölf Farben [vorläufig]**: Rot, Blau, Gelb, Orange, Lila, Cyan, Magenta, Hellgrün, Rosa, Türkis, Weiß, Weinrot nach Spieler-Id, immer mit der Spielernummer; Standard bleibt „nach Seite“ (eigene grün, Verbündete blau, Feinde rot, mit den Paletten für Farbfehlsichtige), neue Einstellung *Einheitenfarben: nach Spieler* | Kleinster Abstand ΔE 29, zu jedem Bodenton mindestens ΔE 41; bei Protanopie/Deuteranopie/Tritanopie fallen Paare auf ΔE 4–8, daher die Nummer (Vorschlagsbild `build/prompt143/stage2/player_colors.png`, `tools/player_colors.py`). Im Gefecht zählt Freund oder Feind mehr als welcher Spieler. |
| 9 | Teams: je Platz Team 1 bis 6; Vorgabe aus `[[start]]` | Prompt. Siegregel, geteilte Sicht, Pings und KI waren schon je Team; mit drei und vier Teams geprüft (KI-Test, Turnier). |
| 10 | Spielerliste im **Pausemenü** (Esc) und als Reiter **Spieler** auf dem Ergebnisbildschirm, nur bei mehr als zwei Spielern; Rohstoffe nur des eigenen Teams | Keine neue Taste (Tab und die meisten Buchstaben sind belegt); zwölf Zeilen passen neben die Knöpfe bzw. in einen Reiter, auch bei 720 Zeilen. Feindliche Rohstoffe zu zeigen wäre ein Informationsvorteil. |
| 11 | KI: keine Änderung | Die Denkzeit ist schon verteilt (`Ai::wants_think`: Spieler p denkt, wenn `tick + 3 p` ein Vielfaches des Intervalls ist; bei zwölf schweren KIs höchstens zwei im selben Tick); gemessen 0,14 ms (500 Einheiten) bis 1,4 ms (3 000) je Tick für alle zwölf. Dass sich zwei KI-Teams auf einer 6-km-Karte mit Starts an den Rändern verfehlen (Turnier auf `test_huge_city`), ist Verhalten (Zielwahl), nicht Zeitbudget: offener Punkt für einen eigenen Prompt vor 145. |
| 12 | Turnier: `--teams 2v2` … `6v6` und `<Teams>x<Größe>` (z. B. `4x3`, `3x4`); A spielt das Team von Spieler 0 bzw. 1, B alle anderen | Kleinster Eingriff in `cli ai-tournament`; die Ausgabe nennt mit `--verbose` das Siegerteam. |
| 13 | LAN-Selbsttest mit `LAN_CLIENTS=<n>` (mehrere Clients); alle Clients geben auf, dann der Host; `LAN_MISSION=` überspringt die Missionsrunde wirklich (vorher lief sie trotzdem) | Prompt (mindestens vier Instanzen). |

## Ergebnis (29.11.2026)

Alle drei Stufen ausgeführt; gemessen auf dem Mac mini der Session (M1, 16 GB), Bildraten nur relativ zu `test_large` auf derselben Maschine. Tabellen: `docs/PERFORMANCE.md` („Very large maps and twelve players (prompt 143)“), `docs/MAPS.md` („Measurements of `test_huge`“).

- **Stufe 1 – Messen:** Testkarten `test_huge` (6 × 4 km, Generator von `test_large`, `cli gen-map --depth-m 4000 --players 12`, 102 503 Objekte, zwölf Starts in zwei Teams) und `test_huge_city` (`river_city` × 5/3, 6 259 Gebäude, 94 759 Bäume, zwölf Starts West gegen Ost); Szenario `bench_huge.toml` (zwölf Armeen à 125 Panzer und 125 Schützengruppen); Werkzeuge `just scale-bench`, `cli bench --teams --units` (mit Größe der Lockstep-Rahmen), `save-bench --teams --units`. Ergebnisse (gegen `test_large`): Raster 28,6 statt 19,1 MB; Weggitter 47,5 (Schlacht) / 116,6 MB (Basisbau) statt 27,9 / 74,0; Sicht 1,48 MB je Spieler, 17,7 MB für zwölf; ganzes Spiel 1,35 GB (Demo) bzw. 1,84 GB (zwölf Spieler, 3 024 Einheiten) statt 1,15 / 1,40 GB; Laden bis zum ersten Bild 4,3–4,7 s statt 3,0–3,2 s; längster Weg Panzer 40 Ticks / 1,31 M Knoten statt 26 / 0,83 M; Tick mit zwölf schweren KIs: 0,05 ms (nur Lkw), 5,5 ms (524 Einheiten), 7,7 ms (1 524), 10,5 ms (3 024; p99 12,6, max 15,4), Wegsuche jeden Tick am Budget (3,9–4,5 ms); KI 0,14 / 0,51 / 1,4 ms; Netz 59–74 Byte Befehle je Tick für alle zwölf, Host-Weiterleitung 13–16 KB/s; Spielstand 18,2 MB (1 524 Einheiten) statt 7,2 MB; Bildrate je Ansicht 2–16 % unter `test_large` (Stadt-Übersicht −17 %); Brückensprengung, die die Stadtkarte teilt, bis 93 ms in einem Tick. **Urteil:** 6 × 4 km trägt; Einheiten etwa 1 000 (80 je Spieler); die drei größten Kosten sind die Wegsuche (Budget voll, Wartezeiten), der Speicher des Weggitters samt Spielstand im Basisbau und die teilende Brückensprengung.
- **Stufe 2 – Grenzen:** Kartengröße höchstens 6 km Kante und 24 km² (`sim::map::check_extent` in Simulation, Skizzen-Generator, Editor, `map-check`); Festkomma an den Ecken der größten Karte im Debug-Build geprüft (Quadrate bis 52 Mio. m² gegen 2,1 Mrd.). Engpässe: Nebelbild eines Teams spielerweise gemischt (2,43 → 0,48 ms bei sechs Verbündeten, 0,82 → 0,16 ms auf `test_large`); LAN-Abbruch nach dem Laden großer Karten nachgewiesen (ENet-Zeitlimit 3 s gegen ungleich lange Ladezeiten) und behoben (180 s je Gegenstelle bis zu ihrem ersten Lockstep-Paket): `alpine_city` (sechs Plätze) und `battery_heights` (vier) bestehen jetzt. Zwölf Plätze in Einzelspieler, LAN, Steam (Protokollversion bleibt 10, Format unverändert); Team 1–6 je Platz; zwölf Farben mit Nummern (Vorschlagsbild), Einstellung *Einheitenfarben*; Spielerliste im Pausemenü, Reiter *Spieler* auf dem Ergebnisbildschirm, Startnummern auf der Minikarte; Editor mit zwölf Starts, sechs Teams und 6 × 4 km; Turnier `--teams 6v6`, `4x3`, `3x4`; KI unverändert (Denken schon verteilt).
- **Stufe 3 – Prüfen:** Tests `crates/sim/tests/huge_maps.rs` (Grenze, Festkomma an den Ecken, alle Karten in der Grenze), `crates/ai/tests/twelve_players.rs` (zwölf schwere KIs in zwei, drei und vier Teams bis zum Sieg, kein Angriff auf Verbündete; Determinismus auf `test_huge`), `crates/net/tests/lobby_slots.rs` (zwölf Plätze, fünf Teams), `merging_players_gives_the_best_state_of_the_team`; Flow-Selbsttest bietet 6 gegen 6 mit zwölf Plätzen und sechs Teams, Startnummern und Spielerliste im 2 gegen 2. `LAN_MAP=test_huge LAN_CLIENTS=3 LAN_COMPUTERS=8 just lan-selftest`: vier Instanzen, zwölf Spieler, bestanden (6,3 s bis zum ersten Tick). Alte Karten laden (Test), alte Spielstände und Wiederholungen ebenso (Regel-Hash `0xd3b7224ebce05fce` vor und nach dem Prompt gleich). `just bench`, `just bench-view` (auf `test_huge` mit zwölf Spielern), Turniere (normal gegen normal, alle sowjetisch): `test_huge` 6 gegen 6 Süd 14 / Nord 6, schwer gegen schwer Süd 2 / Nord 8, 4 × 3 Teams 2 / 2 / 8 / 5 (3 unentschieden), 3 × 4 Teams 1 / 4 / 15 (wer gewinnt, folgt den Startreihen der Messkarte), `test_huge_city` 6 gegen 6 alle 20 unentschieden (siehe Offen), KI 43–156 µs je Tick für alle zwölf. `just check` (874 Tests und die Python-Prüfungen) und `just selftest` grün (im Selbsttest-Log nur der alte Fehler „Invalid polygon data“, 11-mal); **Golden Hash unverändert** (keine Regel geändert).
- **Empfehlung für Prompt 145:** Karte 6,0 × 4,0 km (die Grenze); bis etwa 6 000 Gebäude (wie `test_huge_city`), mehr erst nach Messung der Karte selbst; höchstens **80 Einheiten je Spieler** (rund 1 000 bei zwölf, Tick dann um 6–8 ms, p99 unter 10 ms), Schlachtszenarien 40–60 je Spieler; mit Wartezeiten der Wegsuche auf langen Wegen rechnen; keinen einzelnen Fluss, dessen letzte Brücke die Karte in zwei Hälften teilt (30–90 ms Ruckler beim Sprengen); vorher die Zielwahl der KI für große Karten mit zwölf Spielern lösen (siehe Offen).
- **Bilder:** Stufe 1 `build/prompt143/stage1/` (Gelände, Höhen und Erreichbarkeit von `test_huge` und `test_huge_city`, `test_large` zum Vergleich), Stufe 2 `build/prompt143/stage2/` (`player_colors.png` Farbvorschlag, `setup_6v6*.png`, `match_12*.png`, `pause_players*.png`, je nach Seite und nach Spieler), Stufe 3 `build/prompt143/stage3/result_12.png` (Ergebnisbildschirm mit zwölf Spielern).
- **Offen:** **KI auf großen Karten mit zwölf Spielern:** auf `test_huge_city` (Starts an West- und Ostrand, 5 km auseinander) enden alle 20 Partien 6 gegen 6 nach 30 Minuten unentschieden, fast ohne Verluste (1 gegen 1 auf derselben Karte nach 8–22 min entschieden): jede KI eines Teams zieht zum selben nächsten feindlichen Start, die beiden Teams kreuzen die Karte auf verschiedenen Wegen und verfehlen sich (Spur in `docs/AI.md`); das muss vor 145 (dort ist ein KI-Turnier verlangt) gelöst werden, nicht Teil dieses Prompts. Wegsuche mit zwölf Spielern auf 6 km läuft jeden Tick am Budget (schneller nur mit Regeländerung: hierarchische Suche oder größeres Budget); Brückensprengung, die die Karte teilt (bis 93 ms); Bildrate der 6-km-Karten nicht auf dem M1 Max gemessen (hochgerechnet 50–95 FPS); `bench-view` zeigt auf `test_large` kein Gefecht (die Armeen rücken in 150 s nur vor; seit späteren KI-Prompts); Steam mit mehr als zwei echten Konten und langes Laden über Steam ungetestet; Spielernamen in der Spielerliste (nur Nummern und Fraktionen); `test_huge` ist nicht ausgeglichen (Süd gewinnt 14 von 20 im 6 gegen 6; Messkarte, keine Spielkarte); Ost-Vorteil der Turniere aus 136 hier nicht berührt.
