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
