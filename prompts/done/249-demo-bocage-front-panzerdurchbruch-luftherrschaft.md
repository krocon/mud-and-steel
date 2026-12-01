# Prompt 249 – Demo „Bocage-Front“: Panzerdurchbruch im Süden, deutsche Luftherrschaft

> In einer frischen Session im Repo-Ordner ausführen. **Baut auf Prompt 248 auf**
> (`prompts/done/248-demo-bocage-front-grossangriff.md`). Lies zuerst `CLAUDE.md`, dann
> Prompt 248 mit Ergebnis und Entscheidungen, `docs/MISSIONS.md` (Skript-Gefechte, Gruppen,
> Auslöser, `barrage`, `air`-Missionen; Abschnitt `bocage_front/assault`), `docs/MAPS.md`
> (Abschnitt `bocage_front`, „Map tags“), in `docs/ARCHITECTURE.md` Luftwaffe/Flugzeuge,
> `docs/PERFORMANCE.md`; `tools/battle_bocage_front.py`, `data/battles/bocage_front/assault.toml`,
> `data/map_sketches/bocage_front.toml`, `crates/ai/tests/battles.rs`; als Vorbild für
> Flugzeuge im Skript `data/battles/valley_fields/all_units.toml`.

Zweck: `demo` (bleibt so). Die Demo soll absichtlich **ungerechter** werden: ein klarer
deutscher Durchbruch mit Luftherrschaft für Schaubilder und Trailer.

## 1. Ziel

Das Gefecht `just battle bocage_front/assault` wird erweitert:

1. **100 zusätzliche deutsche Panzer im Süden der Karte.** Sie stehen zu Beginn als
   Bereitstellung im Süden hinter der deutschen Linie (sauber in Kolonnen bzw. Staffeln
   ausgerichtet, Blick nach Osten, nichts auf Straßenmitte, in Hecken, Häusern oder
   Wasser, nichts überlappend).
   - **Nach 3 Minuten** (180 s Spielzeit) stürmen sie durch einen **engen Korridor im
     südlichen Frontabschnitt** durch die sowjetische Front (Durchfahrt in Hecken und
     Draht bzw. Lücke zwischen den Werken, wo nötig in der Karte schaffen).
   - Danach schwenken sie nach Norden ein und **greifen die Sowjets von der Seite bzw.
     im Rücken an** (Flankenangriff auf Gräben, Pak-Stellungen, Panzer und Artillerie).
   - Der Korridor muss befahrbar sein: Die Panzer dürfen sich darin nicht dauerhaft
     verkeilen (`stuck-audit`, Bilder). Eng heißt: deutlich schmaler als die Front,
     die Panzer fahren hintereinander bzw. in schmaler Staffel hindurch.
2. **5 zusätzliche Sturmgeschütze** (StuG III G) für die Deutschen; sinnvoll eingereiht
   (z. B. mit der zweiten Welle oder als Begleitung der Infanterie), vorläufig entscheiden.
3. **Komplette deutsche Luftüberlegenheit:**
   - Deutsche **Bomber** und **Aufklärer** (vorhandene Flugzeuge aus `data/catalog/de.toml`).
   - Die **Bomber greifen die sowjetische Panzerfront von Nord nach Süd an**: Anflüge
     nacheinander, die Bombenteppiche wandern sichtbar von Nord nach Süd die Linie der
     sowjetischen Panzer entlang. Zeitpunkt so wählen, dass es gut zu sehen ist und zum
     Ablauf passt (z. B. vor dem Panzerdurchbruch).
   - Aufklärer kreisen über der sowjetischen Seite.
   - Die Sowjets haben **keine Flugzeuge**. Ob sie Flak behalten, vorläufig entscheiden
     und begründen (Luftherrschaft heißt: die deutschen Flugzeuge können ungehindert
     wirken).
4. **Sowjetische Seite der Karte:** ein paar **Gebäude** (z. B. Gehöft, Scheunen, Häuser
   aus dem vorhandenen Bestand) und **mehr Bäume** (Baumgruppen, Waldstücke, Hecken-
   bäume) hinter bzw. zwischen den Stellungen. Nichts davon darf Gräben, Stellungen,
   Wege oder den Durchbruchskorridor blockieren. `bocage_village` bleibt Bit für Bit gleich.

Die Zahlen aus 248 (je Seite mindestens 200 Soldaten, 50 Panzer, 50 Geschütze) bleiben
erhalten; nichts streichen, um Zeit zu sparen. Alles mit echten deterministischen
Simulationsbefehlen, keine Cheats. Ändern sich Regeln in `crates/sim`, Golden Hash
prüfen; nur neue Daten dürfen ihn nicht ändern.

## 2. Prüfen

- `just battle bocage_front/assault` startet; zweimal gestartet derselbe Ablauf
  (`crates/ai/tests/battles.rs` an die neuen Zahlen anpassen, nicht abschwächen).
- `map-check`, `map-reach`, `stuck-audit` für `bocage_front`. Kein Ausgleich, kein
  KI-Turnier (`demo`).
- Bilder unter `build/bocage_front/stage3/`: Bereitstellung im Süden von oben,
  Bombenteppich auf der Panzerfront (mehrere Zeitpunkte, Nord→Süd erkennbar),
  Durchbruch im Korridor, Flankenangriff, neue Gebäude und Bäume auf der Ostseite.
- Tick und Bildrate im vollen Gefecht messen (M1, relativ zu 248 und zu
  `valley_fields/all_units`), in `docs/PERFORMANCE.md`. Liegt der Tick über dem Budget,
  das nennen, nicht heimlich Einheiten streichen.

## 3. Abschluss

`docs/MISSIONS.md` und `docs/MAPS.md` nachführen; `just check` und `just selftest` grün;
Ergebnis mit Einheitenzahlen je Seite und Art (Panzer, Sturmgeschütze, Geschütze,
Soldaten, Flugzeuge), Ablauf mit Zeiten, Bildpfaden und Messwerten; Zeile in
`prompts/README.md`; `git mv` nach `prompts/done/`.

## Entscheidungen

Vorläufig selbst entschieden (der Nutzer war während des Laufs nicht erreichbar):

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | **Tag `demo`** bleibt (vorgeschlagen). Alternative `mission`: die Karte lebt nur mit ihrem Skript; aber es ist ein Schaugefecht in `data/battles/`, keine Menümission | Schaubilder, Trailer, Bildratenmessung; mit Absicht einseitig (kein Ausgleich, kein KI-Turnier) |
| 2 | **Freie Einsätze des Skripts:** `air`-Aktion mit `free = true` (neue Aktion `FreeAir`, `Sim::order_air_free`): ohne Preis und ohne Abklingzeit (wartet nicht auf sie und startet sie nicht) | Bomber haben 180 s Abklingzeit und kosten 120/160/20; mehrere Anflüge nacheinander gingen sonst nicht. Die Flugzeuge selbst sind gewöhnlich (Flak, Bomben, Absturz wie bei jedem Anruf); Golden Hash unverändert (Gefechte ohne Skript) |
| 3 | **Bomber:** fünf Verbände zu drei He 111 H-16 (der Bomber der Fraktion, je 8 SC 250) bei 100, 110, 120, 130, 140 s, je ein Teppich über 94 m der Linie x = 222 von y = −100 bis 370, von Nord nach Süd; die äußeren Maschinen über der ersten (x 178) und zweiten (265) Panzerlinie | Teppiche landen etwa 114/126/137/149/161 s, sichtbar nach Süden wandernd, vor dem Durchbruch und nach dem Infanteriesturm; das Südende bleibt 34 m vor den Wallhecken des Korridors |
| 4 | **Aufklärer:** Fieseler Storch (`recon_loiter`, 60 s Kreis, 200 m Radius), abwechselnd über Nord (425, 60) und Süd (425, 300), alle 30 s ein neuer, 5–395 s; die Kreise bleiben östlich von x = 225 | „Aufklärer kreisen über der sowjetischen Seite“; meist 4–6 Flugzeuge zugleich in der Luft. Mit Kreisen um x = 300 schoss ein IS-2 (Fla-MG) einen Storch ab; so bleiben sie außer Reichweite |
| 5 | **Sowjetische Flak:** keine Flakgeschütze (wie in 248); die Fla-MG DShK der vier IS-2 bleiben (Teil des Fahrzeugs, Weglassen wäre ein Eingriff) | Ihre Reichweite (250 m, schräg) erreicht die Bomber in 500 m Höhe nicht, die Störche in 250 m nur fast senkrecht darüber (Kreise daher abseits, Nr. 4): 125 Schuss, kein Abschuss; Luftherrschaft = die Flugzeuge wirken ungehindert |
| 6 | **100 Panzer:** 40 Panther G, 12 Tiger I, 8 Tiger II, 40 Panzer IV H in fünf Reihen zu 20 mit Blick nach Osten (15 m Abstand, Reihen 17 m), Spitzen bei x = −160, y 394–462 | Panzerregiment 1944 (Panther- und Panzer-IV-Abteilung) mit schwerer Kompanie; „Panzer“ = Kampfpanzer ohne Sturmgeschütze |
| 7 | **Deutscher Angriff aus 248 nördlich von y = 350 zusammengezogen** (Zahlen gleich); der Südstreifen gehört dem Durchbruch, dort die Bereitstellung | Platz für 100 Panzer hinter der Linie; die sowjetische Front bleibt in voller Länge |
| 8 | **Korridor aus Wallhecken mit Erdwall** (`env_hedge_bank`, neue Skizzenoption `[[hedge]] bank = true`, jedes fünfte Stück mit Eiche): eine Wallhecke schließt den Südstreifen bei x = 64, offen nur y 404–436; Gasse 32 m breit, 186 m lang durch Lücken im Draht und in beiden Feuergräben; Sperrfeuer und Bomben halten 30 m Abstand | Mit gewöhnlichen Hecken schossen die eigenen Panzer und Granaten die Seiten auf, die Panzer fuhren durch die Lücken neben dem Korridor; Wallhecken bricht kein Fahrzeug, Panzerfeuer unter 10 cm nutzt sie nicht ab |
| 9 | **Durchbruch:** Abfahrt einzeln, so getaktet, dass die Panzer in zwei Reihen 22 m hintereinander an die Mündung kommen (Panther, dann Tiger, dann Panzer IV; kein Schnellerer holt einen Langsameren ein); `move` durch den Korridor zu einem eigenen Platz in einem von zwei Bereitstellungsräumen hinter dem Ausgang; Angriff nach Norden in Kompanien zu zehn (`advance`), sobald die ganze Kompanie dort sein kann (261–490 s), abwechselnd zwischen den Gräben, hinter dem zweiten Graben und in der Tiefe | Erste Fassung mit Wegpunktketten (`order = "queue"`) fuhr die Panzer einzeln an der sowjetischen Linie entlang: 40 von 100 verloren, Staus an gemeinsamen Wegpunkten. So: 7 verloren, keiner steckengeblieben. Die Wegpunktaktion wieder entfernt (ungenutzt) |
| 10 | **Fünf StuG III G** hinter den Schützengruppen (x = −262), mit der Infanterie: 28 s nach x = −25, 80 s mit dem Sturm nach x = 90 | Sturmgeschütze als Begleitung der Infanterie (ihre Aufgabe) |
| 11 | **Sowjetischer Gegenstoß von 95 s auf 165 s** verlegt; 170 s Feuerschlag auf beide Seiten des Korridorausgangs | Die Bomber treffen die Panzerfront, wo sie steht; der Durchbruch trifft den Gegenstoß in der Flanke; die Ausfahrt war sonst ein Feuersack |
| 12 | **Ostseite:** Weiler an der Straße (5 Gebäude), Feldscheune und Schuppen mit Baumgruppen, Gehöft im Südosten (4 Gebäude, Heu, Wagen, Zaun), zwei Wäldchen, mehr Einzelbäume (128 Bäume); einzelne `[[building]]`s und angehängte Streuungen statt `[[farm]]` | `[[farm]]` und neue Wälder vor den alten Streuungen hätten den Zufallsstrom und damit alle Bäume der Karte verschoben; so bleibt der Westen gleich |
| 13 | Test `the_bocage_front_plays_the_same_twice` spielt 250 s zweimal (auf dem M1 etwa 38 s) und prüft Bomben und Durchbruch | „zweimal derselbe Ablauf“ soll Luftangriff und Durchbruch einschließen |
| 14 | Gefechtsbilder auf Qualität `low` (Aufstellung auf `high`) | Wie in 248: auf dem M1 hängen bzw. schwarze Bilder auf `high` |

## Ergebnis (01.12.2026)

Alles umgesetzt; gemessen auf dem Mac mini (M1) der Session, relativ zu 248 und zu `valley_fields/all_units` auf demselben Rechner.

- **Skriptgefechte:** `air` mit `free = true` (neue Aktion `FreeAir`, `Sim::order_air_free`): Einsatz des Skripts ohne Preis und Abklingzeit, Flugzeuge sonst gewöhnlich; Test `free_air_sorties_need_no_price_and_no_cooldown`. Golden Hash unverändert. Eine zuerst gebaute Wegpunktaktion (`order = "queue"`) wurde wieder entfernt (ungenutzt).
- **Karte** `bocage_front` (Tag `demo`, `bocage_village` Bit für Bit gleich): Korridor aus Wallhecken (neue Skizzenoption `[[hedge]] bank = true`, `env_hedge_bank`, jedes fünfte Stück mit Eiche): Schließhecke bei x = 64 vom Heckenriegel y = 360 bis zum Südrand, offen nur y 404–436; Gasse 32 m breit, 186 m lang durch Lücken im Draht und in beiden Feuergräben (je in Nord- und Südstück geteilt), Verbindungsgraben Süd nach y = 372. Ostseite: Weiler an der Straße (Bauernhaus, Scheune, Steinhaus, Reetdachhaus, Schuppen), Feldscheune und Schuppen mit Baumgruppen, Gehöft im Südosten (Reetdachhaus, Scheune, Steinhaus, Schuppen, Heu, Wagen, Zaun mit Tor), zwei Wäldchen, mehr Einzelbäume (128 Bäume); der Westen unverändert. Test `bocage_front_south_opens_to_tanks_only_through_the_corridor`. `map-check` 0 Fehler/Warnungen; `map-reach` 74,7 % befahrbar (vorher 75,7 %), alle Starts und Versorgungspunkte verbunden; `stuck-audit --map=bocage_front --no-ai`: 25 Befehle, 80 Einheiten, alle angekommen.
- **Gefecht** `bocage_front/assault` (413 Einheiten, `tools/battle_bocage_front.py`):

  | Seite | Panzer (inkl. Sturmgeschütze, Jagdpanzer) | Geschütze | Soldaten | Flugzeuge |
  |---|---|---|---|---|
  | Deutsche | 161: 47 Panther G, 56 Panzer IV H, 16 Tiger I, 11 Tiger II, 19 StuG III G, 6 Hetzer, 3 Jagdpanzer IV, 3 Pz IV/70 (V); davon neu 100 Durchbruch (40 Panther G, 12 Tiger I, 8 Tiger II, 40 Pz IV H) und 5 StuG III G | 54 (wie 248) | 336 (wie 248) | 5 Verbände zu 3 He 111 H-16 (120 SC 250), 14 Fieseler Storch (Kreisaufklärung) |
  | Sowjets | 50 (wie 248) | 52 (wie 248) | 310 (wie 248) | keine; keine Flakgeschütze, nur die Fla-MG der 4 IS-2 |

  Ablauf: 0 s Ausrichtung; 3 s Sperrfeuer; ab 5 s alle 30 s ein Storch, abwechselnd Nord (425, 60) und Süd (425, 300); 28 s erste Panzerwelle, Infanterie mit den 5 StuG dahinter; 38 s Feuerverlegung; 42 s zweite Welle; 80 s Infanteriesturm; 100 s Gegenbatteriefeuer; **100–140 s fünf Bomberverbände**, Teppiche entlang x = 222 von Nord nach Süd (Einschläge etwa 114, 126, 137, 149, 161 s); 165 s sowjetischer Gegenstoß (vorher 95 s); 170 s Feuerschlag auf den Korridorausgang; **180 s Durchbruch**: Panzer fahren einzeln los (Panther, Tiger, Panzer IV), erreichen die Mündung in zwei Reihen, erste im Korridor etwa 205 s, durch etwa 235 s, etwa 18 zugleich im Korridor, alle durch bis 440 s; Kompanien zu zehn greifen ab 261 s bis 490 s nach Norden an (zwischen den Gräben, hinter dem zweiten Graben, in der Tiefe). Gemessen (headless, `breakthrough_story`): 120 Bomben, 5 sowjetische Einheiten durch Bomben zerstört, keine deutsche; 125 Schuss Fla-MG auf die Flugzeuge, kein Abschuss; kein Panzer festgefahren (`MoveEvent::Stuck` 0); nach 3 min leben 229 deutsche / 110 sowjetische Einheiten (von 261 / 152), nach 8 min 207 / 29, 7 der 100 Durchbruchspanzer verloren.
- **Gleicher Ablauf:** `crates/ai/tests/battles.rs`: 161 deutsche Panzer, je Seite ≥ 200 Soldaten / 50 Geschütze, 5 freie Bomberanflüge von Nord nach Süd, Aufklärer, keine sowjetischen Flugzeuge, 120 Bomben, Panzer durch den Korridor, gleicher Zustand nach 250 s zweimal (Test etwa 38 s auf dem M1).
- **Leistung** (`docs/PERFORMANCE.md`): Tick erste 3 min Mittel 3,32 ms (248: 2,80; valley 4,58), p99 6,42, Max 10,47; ganzes Gefecht (8 min) Mittel 3,93, p99 8,32, Max 11,21 ms, 30-s-Fenster des Flankenangriffs 5,5–6,4 ms (valley in der Stadt 6,2–6,7) – im Budget. Bildrate `high`, erste Minute stehend 40/150/600 m: 23,4 / 20,4 / 16,9 FPS (248: 23,4 / 20,1 / 17,4; valley 26,5 / 22,4 / 19,9). Durchbruch bei 240 s über dem Korridorausgang, `low`: 22,2 / 22,8 / 17,3 FPS gegen valley bei 240 s 29,5 / 29,1 / 24,8 (25–30 % darunter); auf `high` bei 240 s nicht messbar (GPU-Timeout im Vorlauf). Nichts ausgedünnt.
- **Bilder** (`just bocage-front-shots stage3`, `build/bocage_front/stage3/`, Übersicht `build/bocage_front/contact_stage3.jpg`): Bereitstellung von oben `bocage_front_assembly_00.5.png`, Reihen schräg `bocage_front_assembly_files_00.5.png`; leerer Korridor `bocage_front_corridor_empty_00.5.png`; Ostseite `bocage_front_east_top_00.5.png`, `_east_farm_`, `_east_hamlet_`, `_east_barn_`; Bombenteppiche Nord→Süd `bocage_front_bombs_1_02.2.png` … `bocage_front_bombs_5_02.2.png`, nah `bocage_front_bombs_close_*`, weit `bocage_front_bombs_a_*`, Krater von oben `bocage_front_bombs_top_01.0.png`; Durchbruch `bocage_front_corridor_01.0.png`, `_08.5.png`, von oben `bocage_front_corridor_top_01.0.png`; Flankenangriff `bocage_front_flank_01.0.png`, `_04.5.png`, `bocage_front_flank_top_01.0.png`; dazu die Bilder aus 248 auf der neuen Karte. Keine Vorlage für diesen Prompt, daher keine Vergleichsbilder.
- **Keine neuen Modelle** (nur vorhandene Gebäude, Bäume, Wallhecken, Fahrzeuge und Flugzeuge), daher keine neuen Vorschaubilder.
- **Golden Hash unverändert.** `just check` grün (943 Tests), `just selftest` bestanden (nur die bekannten Meldungen „Invalid polygon data“ aus `hud_icons.gd`, hier 16).
- **Offen:** Auf dem M1 schreiben Gefechtsaufnahmen in 1920 × 1080 nach etwa 20 s Aufnahme schwarze Bilder bzw. hängen (Metal-Fence-Timeout), auch auf `low`; daher 1280 × 720 und kurze Stücke, die Barrage-Aufnahme jetzt auf `low`; eine nahe Aufnahme des Flankenangriffs nach etwa 280 s hing selbst in 960 × 540, deshalb zeigen die Bilder ihn bei 270–278 s (Fernsicht); Bildrate bei 240 s nur auf `low`. Die Bomben zerstören wenig (5 Einheiten): Panzer werden nur von nahen Treffern beschädigt (Regel aus 033). Das Gefecht dauert jetzt etwa 8 Minuten.
