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
