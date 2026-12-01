# Prompt 248 – Demo „Bocage-Front“: deutscher Großangriff auf eingegrabene Sowjets

> In einer frischen Session im Repo-Ordner ausführen. **Nach Prompt 246** (Kamera bis
> zum Himmel) und 247 (Kartentags). Lies zuerst `CLAUDE.md`, dann `docs/MAPS.md`
> (Kartendateien, Skizzen, „Map tags“ aus 247), `docs/MISSIONS.md` (Skript-Gefechte,
> `barrage`, Gruppen, Auslöser), in `docs/ARCHITECTURE.md` „Obstacles and digging“
> (`Dig`: Schützenlöcher, Gräben), indirektes Feuer und „Trailer shots“,
> `docs/PERFORMANCE.md`, `docs/TEAMS.md`; als Vorbild
> `prompts/done/221-video-szene-bocage-artillerieschlag.md` und
> `prompts/done/226-video-szene-herbst-artillerieangriff.md`;
> `data/map_sketches/bocage_village.toml`, `data/maps/bocage_village/`, `data/battles/`,
> `data/catalog/de.toml`, `data/catalog/su.toml`.

## 1. Ziel

Eine **Demo-Karte** als Kopie von `bocage_village` mit einem fertig aufgestellten,
geskripteten Großgefecht für Schaubilder, Trailer und Bildratenmessung: Eine Front
verläuft **von Nord nach Süd** über die Karte. **Links (West) deutsche Einheiten**,
**rechts (Ost) sowjetische**. Die Sowjets haben sich eingegraben, die Deutschen greifen an.

- Neue Karte `bocage_front` (Name im Spiel „Bocage-Front“ / „Bocage front“) als
  **Kopie** von `bocage_village` (Skizze bzw. Kartenordner kopieren, nicht das Original
  ändern; `bocage_village` muss Bit für Bit gleich bleiben). Tag: `demo` (247); schlage
  den Tag mit Begründung vor, wie 247 es verlangt.
- **Mindestens 200 Soldaten, 50 Panzer und 50 Geschütze je Seite** (Geschütze: Pak,
  Feldkanonen, Haubitzen, Mörser, Nebelwerfer bzw. sowjetische Gegenstücke; Panzer
  einschließlich Sturmgeschütze und Jagdpanzer). Wo eine Seite sinnvoll weniger von
  einer Art hat (z. B. Verteidiger mit mehr Pak und weniger Panzern), das vorläufig
  entscheiden, begründen und in die Entscheidungen-Tabelle schreiben; die Summen bleiben
  mindestens so hoch.
- **Gut ausgerichtet:** Einheiten in sauberen, militärisch plausiblen Formationen entlang
  der Front, Blick- und Feuerrichtung zum Gegner. Nichts auf Straßenmitte, in Häusern,
  Hecken oder Wasser, nichts überlappend. Abstände nach Waffe (Mörser und Nebelwerfer
  weit hinten, Pak und MG vorn in Stellung, Panzer gestaffelt).
- **Sowjets eingegraben:** Schützengräben und Schützenlöcher entlang der Ostseite der
  Front (mit den vorhandenen `Dig`-Arten, vorab gegraben bzw. als Kartenobjekte), Pak und
  MG in Stellungen hinter Hecken, Reserve und Artillerie dahinter.
- **Ablauf deutscher Angriff (Skript):**
  1. **Erste Welle:** Nebelwerfer und Mörser schießen Sperrfeuer (`barrage`) auf die
     sowjetischen Gräben und Stellungen; danach Feuerverlegung in die Tiefe.
  2. **Dann** rücken Panzer und Infanterie gemeinsam vor (Panzer vorn bzw. gestaffelt,
     Schützengruppen dahinter und daneben), über die Felder zwischen den Hecken.
  3. Sowjets halten ihre Stellungen und wehren sich mit Pak, MG, Mörsern und Artillerie;
     ihre Reserve darf zum Gegenstoß antreten.
  Zeiten so wählen, dass in den ersten 2–3 Minuten viel zu sehen ist.
- Alles mit echten deterministischen Simulationsbefehlen (Skript in `data/battles/`
  wie bei den Missionen bzw. Trailer-Szenen): keine Cheats, keine Godot-Physik.

## 2. Prüfen

- Das Gefecht startet aus dem Menü bzw. mit `just battle bocage_front/<skript>`; zweimal
  gestartet ergibt es denselben Ablauf (gleicher Ergebnis-Hash).
- Bilder aus dem Spiel: Aufstellung von oben, Frontlinie schräg, Sperrfeuer, Vormarsch
  (unter `build/bocage_front/`), dazu eine kurze Bildfolge oder ein Video mit
  `just trailer-shots`, wenn das ohne großen Aufwand geht.
- **Bildrate und Tick** im vollen Gefecht messen (M1: relativ zu einer vergleichbaren
  Karte), Ergebnis in `docs/PERFORMANCE.md`. Liegt der Tick deutlich über dem Budget, das
  nennen, nicht die Einheitenzahl heimlich senken.
- `map-check`, `map-reach`, `stuck-audit` für die neue Karte. Kein Ausgleich, kein
  KI-Turnier (Tag `demo`).
- Golden Hash unverändert (nur neue Daten). Wenn doch, Ursache klären.

## 3. Abschluss

`docs/MISSIONS.md` bzw. `docs/MAPS.md` um die Demo ergänzen; `just check` und
`just selftest` grün; Ergebnis mit Einheitenzahlen je Seite und Art, Bildpfaden und
Messwerten; Zeile in `prompts/README.md`; `git mv` nach `prompts/done/`.

## Entscheidungen

Vorläufig selbst entschieden (der Nutzer war während des Laufs nicht erreichbar):

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | **Tag `demo`** (vorgeschlagen). Alternative `mission`: dafür spräche, dass die Karte nur mit ihrem Skript lebt; aber das Skript ist ein Schaugefecht in `data/battles/`, keine Menümission | Schaubilder, Trailer, Bildratenmessung; einseitig mit Absicht (Vorgabe: kein Ausgleich, kein KI-Turnier) |
| 2 | Karte als **Kopie der Skizze** `bocage_village.toml` → `bocage_front.toml` (gleicher Seed), ergänzt um Hecken, Felder und Werke; nicht über `base`, das nur Kopfwerte überschreibt | `bocage_village` bleibt Bit für Bit gleich (neu erzeugt: kein Unterschied) |
| 3 | Front nord–süd zwischen Waldrand (y ≈ −110) und Südrand (y ≈ 445); sowjetische erste Linie x ≈ 116–142 knapp östlich des Dorfs, zweite bei x ≈ 230; Deutsche Panzer bei x = −150 / −190, Artillerie bis x = −445 | Im Norden schließt der Wald die Karte ab; Abstand der Linien 270 m, damit der Angriff im Spiel (Reichweiten 1/8) über die Felder läuft |
| 4 | Drei Wallhecken west–ost über das offene Land südlich des Dorfs (y = 160, 260, 360, mit Durchfahrten) und sechs Felder dazwischen | Die Vorlage hat südlich des Dorfs nur Streubäume; „über die Felder zwischen den Hecken“ |
| 5 | **Neue vorbereitete Werkart `foxhole`** (`[[field_work]]`, Skizze `[[foxholes]]`), kleine Ergänzung in `sim::prepared` und `gen_sketch` | „Schützenlöcher … vorab gegraben bzw. als Kartenobjekte“: bisher konnte eine Karte nur Gräben, MG-Nester, Unterstände und Draht mitbringen. Golden Hash unverändert (Karten ohne Schützenlöcher behalten ihren Hash) |
| 6 | Sowjetische Panzer **nicht eingegraben** (keine vorbereitete Fahrzeugstellung); sie stehen zwischen und hinter den Linien | `VehiclePit` gibt es nur als Pionierbefehl, eine vorbereitete Art dafür hätte mehr Regelarbeit gebraucht; die Infanterie, MG und Panzerbüchsen sind eingegraben |
| 7 | **Nebelwerfer = Panzerwerfer 42** (`de_pzwerfer42`, 15-cm-Nebelwerfer auf Maultier); kein neuer gezogener Nebelwerfer 41 | Kein neues Modell nötig; der Katalog hat nur diesen Werfer |
| 8 | Zählung: **Panzer** = Kategorien `tank_*` und `assault_gun`, **Geschütze** = `gun_*`, `mortar_*`, `rocket_launcher`, `self_propelled` (Werfer, Wespe, Hummel zählen als Geschütze), **Soldaten** = Männer in Infanterietrupps (ohne Geschützbedienungen und Panzerbesatzungen) | Der Test `the_bocage_front_plays_the_same_twice` prüft genau diese Zählung (≥ 200 / 50 / 50 je Seite) |
| 9 | Deutsche 56 Panzer, 54 Geschütze, 336 Soldaten; Sowjets 50 Panzer, **52 Geschütze mit 16 ZiS-3 als Pak**, 310 Soldaten | Verteidiger mit mehr Pak und weniger Panzern; alle Summen über den Mindestwerten |
| 10 | Jede Einheit eine eigene Gruppe (308 Gruppen, 695 Orte), Skript erzeugt von `tools/battle_bocage_front.py` | Missionsgruppen stellen sich als Quadrat auf und `order` zieht eine Gruppe zu einem Quadrat zusammen; so behalten die Linien beim Vormarsch ihre Form, jedes Rohr hat einen eigenen Zielpunkt entlang des Grabens |
| 11 | **Ausrichtung** zum Gegner durch einen kurzen Marschbefehl (4 m) jeder Einheit in der ersten Sekunde; sowjetische Trupps treten 6 m aus der Bereitstellung in ihren Graben | Einheiten starten zur Kartenmitte gewandt; ein Startwinkel in `Spawn` hätte Replay- und Lobbyformat geändert |
| 12 | Deutsche Infanterie folgt den Panzern mit `move` (ohne anzuhalten) bis x = −5 und stürmt ab 80 s mit `advance` auf den Graben | Mit `advance` blieb sie beim ersten gesehenen Feind 200 m hinter den Panzern stehen |
| 13 | Sowjetische Seite: Computer `passive` (gibt keine Befehle), Gegenstoß und Feuer kommen aus dem Skript | Wie `valley_fields/all_units`; die Stellungen sollen gehalten werden |
| 14 | Bilder des Gefechts: Aufnahmen ab dem Sperrfeuer auf Qualität `medium`, ab einer Minute Gefecht auf `low` | Auf dem M1 schrieben `high` (und nach einer Minute auch `medium`) schwarze Bilder oder hingen („timeout waiting for fence“) |
| 15 | Kein Video, nur Bildfolgen (je 3 Standbilder für Sperrfeuer, Vormarsch, Draht, Gegenstoß) | Die Videoaufnahme in 1080p hängt auf diesem Rechner im Gefecht wie die Standbilder auf `high`; „wenn ohne großen Aufwand“ |
| 16 | Einen verwaisten Godot-Prozess einer früheren Session (Himmelsaufnahme `survey_sky_polder_wide_near_std` aus 246, 3,5 h hängend, Elternprozess launchd) beendet | Er belegte die GPU während der Aufnahmen; kein Datenverlust möglich |

## Ergebnis (01.12.2026)

Alles umgesetzt; gemessen auf dem Mac mini (M1) der Session, Bildraten relativ zu `valley_fields/all_units` auf demselben Rechner.

- **Karte** `bocage_front` („Bocage-Front“ / „Bocage front“, Tag `demo`): Kopie der Skizze von `bocage_village` (das Original Bit für Bit gleich, neu erzeugt ohne Unterschied), dazu drei Wallhecken west–ost mit Durchfahrten und sechs Felder südlich des Dorfs; sowjetische Werke als vorbereitete Feldwerke: Feuergraben von Waldrand bis Südrand (Zähne 40 m, MG-Nest in jeder zweiten Bucht, Unterstand hinter jedem dritten Zahn), zweite Linie 110 m dahinter, drei Verbindungsgräben, 16 Schützenlöcher, Draht mit Gassen. Neue vorbereitete Werkart `foxhole` (`[[field_work]]`, Skizze `[[foxholes]]`). `map-check` 0 Fehler/Warnungen; `map-reach` 75,7 % befahrbar (Original 76,7 %), alle Starts und Versorgungspunkte verbunden; `stuck-audit --map=bocage_front --no-ai`: 25 Befehle, 80 Einheiten, alle angekommen.
- **Gefecht** `data/battles/bocage_front/assault.toml` (`just battle bocage_front/assault`), erzeugt von `tools/battle_bocage_front.py`, 308 Einheiten in eigenen Gruppen:

  | Seite | Panzer | Geschütze | Soldaten (Infanterie) |
  |---|---|---|---|
  | Deutsche (Spieler 0, West) | 56: 16 Pz IV H, 7 Panther G, 4 Tiger I, 3 Tiger II, 14 StuG III G, 6 Hetzer, 3 Jagdpanzer IV, 3 Pz IV/70 (V) | 54: 12 Panzerwerfer 42, 12 GrW 42, 12 leFH 18, 6 Wespe, 4 Hummel, 8 Pak 40 | 336: 24 Schützengruppen, 4 Pioniergruppen, 6 Panzerschreck, 6 sMG, 6 Granatwerfertrupps |
  | Sowjets (passiver Computer, Ost) | 50: 18 T-34/76, 17 T-34-85, 4 IS-2, 3 KV-1S, 4 SU-85, 4 SU-76M | 52: 16 ZiS-3, 12 PM-38, 10 M-30, 6 ML-20, 8 BM-13 | 310: 24 Schützengruppen (18 im ersten, 6 im zweiten Graben), 6 Maxim in MG-Nestern, 6 DP- und 6 Panzerbüchsentrupps in Schützenlöchern, 8 Granatwerfertrupps |

  Ablauf: 0 s Ausrichtung zum Gegner; 3 s Werfer und Mörser auf ersten Graben und Schützenlöcher, Haubitzen auf die Pak; 14 s sowjetische Antwort (BM-13, Haubitzen); 28 s erste Panzerlinie rollt, Infanterie rückt dahinter nach; 38 s Feuerverlegung auf die zweite Linie; 42 s zweite Linie (Sturmgeschütze, Jagdpanzer); 80 s Infanterie stürmt den Graben; 95 s sowjetischer Gegenstoß der Reserve; 100 s Gegenbatteriefeuer; weitere Feuerschläge bis 160 s. Nach 3 Minuten leben 109 deutsche und 104 sowjetische Einheiten, vom ersten Einschlag (etwa 15 s) an fast in jedem 10-s-Abschnitt Ausfälle.
- **Gleicher Ablauf:** `crates/ai/tests/battles.rs` (in `just check`): jedes Gefecht wird geladen; bocage_front hat je Seite ≥ 200 Soldaten, 50 Panzer, 50 Geschütze und spielt zweimal gleich (Zustandshash nach 40 s); `battle_tick` zweimal: gleicher End-Hash `0xf0a4171f7e205fae` nach 180 s.
- **Leistung** (`docs/PERFORMANCE.md`): Tick über 3 Minuten Mittel 2,80 ms, p99 6,64, Max 10,20 ms (je 30 s höchstens 3,5 ms) – innerhalb des Budgets, unter `valley_fields/all_units` (4,58 / 8,56 / 30,62 ms); Bildrate hoch, erste Minute, stehend 40 / 150 / 600 m: 23,4 / 20,1 / 17,4 FPS gegen 21,4 / 23,1 / 19,9 FPS. Nichts ausgedünnt.
- **Bilder** (nicht im Repo, `just bocage-front-shots <ordner>`): Endstand `build/bocage_front/stage2/` – Aufstellung von oben `bocage_front_deploy_00.5.png`, deutsche Linie `bocage_front_german_line_00.5.png`, Frontlinie schräg `bocage_front_front_line_00.5.png`, Sperrfeuer `bocage_front_barrage_{01.5,03.0,04.5}.png`, Vormarsch `bocage_front_advance_{01.0,03.0,05.0}.png`, Draht `bocage_front_wire_*`, Gegenstoß `bocage_front_counter_*`; Übersicht `build/bocage_front/contact_stage2.jpg`; erster Stand `build/bocage_front/stage1/`. Keine Vorlage für diesen Prompt, daher keine Vergleichsbilder.
- **Golden Hash unverändert.** `just check` grün (941 Tests), `just selftest` bestanden (nur die bekannten Meldungen „Invalid polygon data“ aus `hud_icons.gd`, hier 15).
- **Offen:** Auf dem M1 schreiben die Gefechtsaufnahmen auf `high` schwarze Bilder bzw. hängen („timeout waiting for fence“, wie `battle_river_salvo`), daher `medium` bzw. `low` und kein Video; sowjetische Panzer nicht eingegraben (keine vorbereitete Fahrzeugstellung); die deutsche Infanterie wird unter Beschuss langsam und steht nach 2 Minuten erst bei x ≈ 0–60 vor dem Draht, die Panzer halten etwa 100 m vor dem Graben zum Feuerkampf; ein deutscher Tiger traf einmal einen eigenen StuG (bestehende Regel, nicht untersucht); Bildrate nur auf dem M1 gemessen.
