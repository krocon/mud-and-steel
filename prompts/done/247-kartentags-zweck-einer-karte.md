# Prompt 247 – Kartentags: Zweck einer Karte (Mehrspieler, Mission, Demo, Lernen, Test)

> In einer frischen Session im Repo-Ordner ausführen. Lies zuerst `CLAUDE.md`, dann
> in `docs/MAPS.md` die Kartendateien und „Maps from picture sketches (prompt 088)“,
> `docs/TEAMS.md`, `docs/AI.md`, `docs/MISSIONS.md`, `prompts/README.md` (welche
> Kartenprompts Ausgleich und Turniere verlangen). **Priorität 1**, zusammen mit
> Prompt 246 vor den übrigen Kartenprompts.

## 1. Ziel

Jede Karte bekommt einen oder mehrere **Tags**, die ihren Zweck nennen:

- `multiplayer`: ausgewogen; Symmetrie bzw. Fahrzeitausgleich und KI-Turnier sind Pflicht.
- `mission`: darf einseitig sein; gehört zu einem Skript in `data/battles/`.
- `demo`: für Schaubilder, Trailer, Bildrate; keine Ausgewogenheit nötig.
- `learning`: klein, übersichtlich, klare Wege; keine Ausgewogenheit nötig.
- `test`: nur für Entwickler (z. B. `canal_test`, `bocage_test`, `south_city_test`), in der Lobby versteckt.

Mehrere Tags je Karte sind erlaubt (z. B. `multiplayer` + `demo`).

**Vorschläge zum Kartenzweck sind immer Pflicht.** Der Agent schlägt für jede Karte, die
er taggt oder baut, den Tag selbst vor, mit einem Satz Begründung (Größe, Symmetrie,
Wege, Vorlage, Vorgaben des Nutzers). Ist ein anderer Tag ebenso denkbar, nennt er die
Alternative und was dafür spräche. Er entscheidet vorläufig, trägt Vorschlag, Begründung
und Alternative in die Entscheidungen-Tabelle des Prompts ein und nennt sie dem Nutzer
im Ergebnis. Das gilt für diesen Prompt und für jeden späteren Kartenprompt (siehe 3.).

## 2. Umsetzung

- Feld für die Tags in den Kartendaten (Kartendatei bzw. Skizze, `gen_sketch` reicht es
  durch). Erst prüfen, ob es schon etwas Ähnliches gibt, und das erweitern statt neu bauen.
  Fehlt das Feld, gilt ein sinnvoller Standard, und jede bestehende Karte bekommt
  ausdrücklich Tags.
- Alle bestehenden Karten taggen; die Zuordnung als Tabelle im Ergebnis (Karte, Tags,
  Begründung, ggf. Alternative), Zweifelsfälle in die Entscheidungen-Tabelle.
- Lobby/Kartenauswahl: Filter nach Tag; `test` nur mit Entwickler-Schalter sichtbar.
  Texte englisch und deutsch in `godot/locale/`.
- `map-check`: prüft, dass jede Karte mindestens einen bekannten Tag hat.
- Für **alle** Karten bleiben Pflicht: `map-check`, `map-reach`, `stuck-audit`, Bildrate.
  Nur für `multiplayer`: Symmetrie-/Ausgleichstest und KI-Turnier mit West/Ost-Auswertung.
- Tags sind reine Metadaten: Die Simulation und der Golden Hash ändern sich nicht. Wenn doch,
  Ursache klären.

## 3. Doku und Folgeprompts

- `docs/MAPS.md`: Abschnitt „Map tags“ (Bedeutung, welche Prüfungen je Tag gelten, und
  die Regel: jeder Kartenprompt schlägt den Tag mit Begründung vor).
- In den offenen Kartenprompts (153–172) oben eine Zeile „Zweck: …“ mit Vorschlag für
  den Tag und einem Satz Begründung ergänzen. Wo nicht `multiplayer`, die Pflicht zu
  Ausgleich und Turnier streichen bzw. als „optional“ markieren. Die Vorgaben des Nutzers
  sonst nicht ändern.
- `prompts/README.md`: Zeile für diesen Prompt und bei den Regeln für Kartenprompts der
  Satz, dass jeder Kartenprompt den Zweck (Tag) mit Begründung vorschlägt und in die
  Entscheidungen-Tabelle einträgt.

## 4. Abschluss

`just check`, `just selftest`, `just editor-selftest` grün; Ergebnis mit Tag-Tabelle und
den Vorschlägen; `git mv` nach `prompts/done/`.

## Entscheidungen

Vorläufig vom Agenten entschieden (der Nutzer konnte nicht gefragt werden):

| Nr. | Entscheidung | Begründung | Alternative |
|-----|--------------|------------|-------------|
| 1 | Feld `tags = ["…", "…"]` in `map.toml` (`sim::MapTag`), Reihenfolge wie in der Tabelle von `docs/MAPS.md` | Es gab nichts Ähnliches (nur `generator`, `biome`, `look`); eine Liste erlaubt mehrere Zwecke | ein einzelnes Feld `purpose` (keine Mehrfachtags) |
| 2 | Fehlt `tags`, gilt `["multiplayer"]`; `map-check` und die Prüfung des Editors melden das aber als Fehler | Ältere, selbstgebaute Karten von Spielern bleiben in der Lobby wie bisher; jede Karte im Repo nennt ihre Tags ausdrücklich (Test `map_tags`) | Standard `test` (versteckt fremde Karten) oder nur Warnung |
| 3 | Unbekannter Tag, leere Liste, doppelter Tag: die Karte lädt nicht (`Map::load`) | wie `biome`/`look`: Tippfehler fallen sofort auf | unbekannte Tags still übergehen |
| 4 | Entwickler-Schalter: Einstellung „Entwickler: Testkarten zeigen“ (Reiter Oberfläche, aus) und `--dev-maps` auf der Kommandozeile | Kein Entwickler-Schalter vorhanden; so geht es im Spiel und in Skripten | nur Kommandozeile (für Spieler unsichtbar) |
| 5 | „Öffnen“ im Karteneditor zeigt Testkarten immer | Der Editor ist das Werkzeug, mit dem Test- und Ansichtskarten bearbeitet werden | auch dort nur mit Schalter |
| 6 | Filter „Zweck“ neben Landschaft und Spielerzahl in der Kartenauswahl (Einzelspieler, LAN, Steam), Zweck in den Details; keine eigene Spalte | Die Tabelle hat schon sieben Spalten; der Filter genügt zum Finden | Spalte „Zweck“ |
| 7 | Quelle der Tags: Skizze (`gen_sketch` reicht durch, über `base` vererbt), Geodaten `site.json` (`"map": {"tags": …}`), Code-Generatoren behalten die Tags der vorhandenen `map.toml` (neu: `multiplayer`); der Editor schreibt sie immer, Speichern-Dialog mit Häkchen je Tag | Skizze und `site.json` sind die Quelle ihrer Karten; die Code-Generatoren haben keine Quelldatei je Karte | Kommandozeilenschalter `--tags` je Generator |
| 8 | `mission` = Skript zur Karte in `missions/` oder `data/battles/`; jede Karte mit Menümissionen trägt `mission`; reine Schaugefechte in `data/battles/` (valley_fields/all_units, dune_coast/boat_test) machen keine Missionskarte | `docs/MISSIONS.md`: Battles sind Schauen für Leistung, Ton, Effekte | `valley_fields` auch `mission` |
| 9 | `test_small`: `mission`, `learning` (nicht `test`) | Karte der fünf Tutorials, 500 m, klare Wege; als `test` wäre sie in der Lobby versteckt | `test` (auch Golden Hash, Tests, Benchmarks) |
| 10 | Die Karten nach Bildvorlagen aus 088 (river_fields, river_fields_winter, river_fork, island_chain, desert_lagoon, winter_town, river_town, valley_fields, river_valley, river_city) bekommen `multiplayer`, obwohl für sie nie ein Ausgleich gemessen wurde | Sie sind seit 088 Lobbykarten mit Starts in Teams; versteckt oder `demo` würden sie Spielern fehlen | `demo`, bis Ausgleich und Turnier nachgeholt sind (offener Punkt) |
| 11 | Videoszenen-Karten (`bocage_village`, `autumn_village`, `eastern_village_chaos`) und Schaukarten (`ambush_meadow`, `rock_hills`) nur `demo` | gebaut für Bilder und Videos, nie ausgeglichen oder im Turnier | zusätzlich `multiplayer` nach Ausgleich und Turnier |
| 12 | Ansichts-, Mess- und Testkarten `test`: alle `*_test`, `city_quarter`, `city_landmarks`, `city_blocks`, `med_village`, `test_large`, `test_huge`, `test_huge_city` | nur für Entwickler (Bauten zeigen, Benchmarks, Tests) | `demo` für die Ansichtskarten; `learning` für `med_village`; `multiplayer` für `test_large` (6 Starts) |
| 13 | `town_small`: nur `mission` | Karte der Mission „Stadt im Schnee“; 051 zeigt die Sowjetseite dort klar unterlegen | zusätzlich `multiplayer` nach Ausgleich |
| 14 | In 153–172 steht oben eine Zeile „Zweck“; alle Spielerkarten bleiben `multiplayer` mit Pflicht zu Ausgleich und Turnier (nichts gestrichen); die Ansichtskarten von 155, 157, 160 bekommen `test` | Alle offenen Kartenprompts beschreiben Spielerduelle; 248 nennt schon `demo` | 158/159/161 als `demo`, falls der Ausgleich der Geodaten scheitert (in deren Zweck-Zeile als Alternative genannt) |

### Tags aller Karten

| Karte | Tags | Begründung | Alternative |
|---|---|---|---|
| `alpine_city` | `multiplayer` | 6 Starts West gegen Ost, KI-Turnier (142) | – |
| `alpine_town_test` | `test` | Ansichtskarte der Alpenbauten (141) | – |
| `ambush_meadow` | `demo` | Hinterhalt im hohen Gras und Nachtbilder, nie ausgeglichen | `test` (nur Entwickler) oder `multiplayer` nach Ausgleich |
| `archipelago` | `multiplayer` | 4 Starts, KI-Turnier (122) | zusätzlich `demo` (Look `vivid`) |
| `autumn_village` | `demo` | Videoszene Herbst-Artillerieangriff (226) | zusätzlich `multiplayer` nach Ausgleich und Turnier |
| `battery_heights` | `multiplayer` | punktsymmetrisch 2 gegen 2, Turnier (131) | – |
| `bocage_test` | `test` | Ansichtskarte der Bocage (147) | – |
| `bocage_village` | `demo` | Videoszene Bocage-Artillerieschlag (221), Vorlage der Demo 248 | zusätzlich `multiplayer` nach Ausgleich und Turnier |
| `brick_quarter` | `multiplayer` | Geodatenkarte, 4 Starts, Turnier (112) | – |
| `canal_test` | `test` | Testkarte der Polder-Bausteine (151) | – |
| `castle_rock` | `multiplayer` | Geodatenkarte, 4 Starts, Turnier (127) | – |
| `city_blocks` | `test` | Objekt-Benchmark und Tests des Blockviertels (078) | `demo` |
| `city_landmarks` | `test` | Ansichtskarte der Wahrzeichen (137) | `demo` |
| `city_large` | `multiplayer` | punktsymmetrische Großstadt, Turnier (079) | – |
| `city_quarter` | `test` | Ansichtskarte der Stadthäuser (134) | `demo` |
| `clock_tower` | `multiplayer` | 4 Starts, Turnier (138) | – |
| `coastal_heights` | `multiplayer` | Geodatenkarte, 4 Starts, Turnier (113) | – |
| `desert_lagoon` | `multiplayer` | 6 Starts in Teams, Lobbykarte seit 088 | Ausgleich nie gemessen; sonst `demo` |
| `desert_plateau` | `multiplayer` | 2 gegen 2 mit Ringweg, Turnier (133) | – |
| `desert_village` | `multiplayer`, `mission` | Startvariante und Turniere (059, 182); zwei Missionen | – |
| `dune_coast` | `multiplayer`, `mission` | Geodatenkarte, Turnier (114); Mission beach_landing | – |
| `eastern_village_chaos` | `demo` | Videoszene Ostfront-Dorfchaos (242) | – |
| `farms` | `multiplayer` | Startvariante und Turniere (056, 182) | – |
| `harbor_city` | `multiplayer` | Geodatenkarte, Turnier (081) | – |
| `hedgerow_coast` | `multiplayer` | 12 Spieler West gegen Ost, Turnier (147) | – |
| `height_steps` | `multiplayer` | spiegelsymmetrisch 2 gegen 2, Turnier (149) | – |
| `iron_tower` | `multiplayer` | 4 Starts, Turnier (136) | – |
| `island_chain` | `multiplayer` | 2 Starts an den Enden der Kette, Lobbykarte seit 088 | Ausgleich nie gemessen |
| `kessel_lake` | `multiplayer` | punktsymmetrisch, Turnier (128) | – |
| `landing_gulf` | `multiplayer`, `mission` | Geodatenkarte, Turnier (121); Mission gulf_landing | – |
| `meander_valley` | `multiplayer` | 4 Starts, Turnier (132) | – |
| `med_village` | `test` | Testkarte der Mittelmeerbauten (120) | `learning` (600 m, klare Gassen) |
| `mesa_desert` | `multiplayer` | 4 Starts, Turnier (126) | – |
| `mountain_pass` | `multiplayer` | 4 Starts, Turniere von 051 | `demo` (Gebirgsprofil) |
| `ochre_city` | `multiplayer` | 12 Spieler, Turnier (145) | – |
| `omega_bend` | `multiplayer` | 4 Starts, Turnier (130) | – |
| `pit_hill` | `multiplayer` | punktsymmetrisch, Turnier (129) | – |
| `polder_large` | `multiplayer` | 12 Spieler, Turnier (152) | – |
| `polder_medium` | `multiplayer` | 8 Spieler, Turnier (152) | – |
| `polder_small` | `multiplayer` | 4 Spieler, Turnier (151) | – |
| `red_canyon` | `multiplayer` | 12 Spieler, Turnier (146) | – |
| `rhine_bridge` | `multiplayer`, `mission` | Geodatenkarte, Turnier (118); Mission bridge_hold | – |
| `river_city` | `multiplayer` | 4 Starts in Teams, Lobbykarte seit 088 | Ausgleich nie gemessen |
| `river_crossing` | `multiplayer`, `mission` | Geodatenkarte, Turnier (116); Mission bridge_assault | – |
| `river_fields` | `multiplayer` | 4 Starts in Teams, Lobbykarte seit 088 | Ausgleich nie gemessen |
| `river_fields_winter` | `multiplayer` | das Land von river_fields im Winter | Ausgleich nie gemessen |
| `river_fork` | `multiplayer` | 4 Starts in Teams, Lobbykarte seit 088 | Ausgleich nie gemessen |
| `river_fork_front` | `multiplayer` | bewusst unsymmetrisch, Seitenausgleich im Turnier gemessen (125) | – |
| `river_front` | `multiplayer` | spiegelsymmetrisches Artillerieduell, Turnier (123) | – |
| `river_land` | `multiplayer`, `mission` | 2 gegen 2, Turniere von 051; Mission two_bridges | – |
| `river_town` | `multiplayer` | 4 Starts in Teams, Lobbykarte seit 088 | Ausgleich nie gemessen |
| `river_valley` | `multiplayer` | 4 Starts in Teams, Lobbykarte seit 088 | Ausgleich nie gemessen |
| `rock_hills` | `demo` | zeigt den gewachsenen Fels (074); kein Turnier, kein Ausgleich | `test` oder `multiplayer` nach Turnier |
| `skirmish` | `multiplayer` | Standard-Lobbykarte mit Startvariante und Turnieren | – |
| `snow_pass` | `multiplayer` | 12 Spieler, Turnier (150) | – |
| `south_city_test` | `test` | Ansichtskarte der Südstadtbauten (144) | – |
| `spa_town_test` | `test` | Ansichtskarte der Kurstadtbauten (139) | – |
| `tall_grass_test` | `test` | Testkarte für hohes Gras | – |
| `taunus_fever` | `multiplayer` | bewusst unsymmetrisch 2 gegen 2, Turnier (140) | – |
| `test_huge` | `test` | Messkarte der Größengrenze (143) | – |
| `test_huge_city` | `test` | dichte Messkarte der Größengrenze (143) | `demo` (Bildrate) |
| `test_large` | `test` | Benchmark-Karte (016, 143) | `multiplayer` (6 Starts) |
| `test_small` | `mission`, `learning` | eingebaute Karte der fünf Tutorials, 500 m, Starts 120 m auseinander (auch Golden Hash und Tests) | `test`; würde aber die Tutorialkarte in der Lobby verstecken |
| `tower_test` | `test` | Ansichtskarte des Eisenturms (135) | – |
| `town_small` | `mission` | Mission „Stadt im Schnee“; Sowjetseite unterlegen (051) | zusätzlich `multiplayer` nach Ausgleich |
| `trench_line` | `multiplayer` | punktsymmetrisch, Turnier (124) | – |
| `tunnel_test` | `test` | Testkarte der Tunnel (148) | – |
| `twin_meadow` | `multiplayer`, `mission` | die 2-gegen-2-Karte mit Startvariante und Turnieren; zwei Missionen | – |
| `valley_fields` | `multiplayer`, `demo` | 4 Starts seit 088; Gefecht all_units ist eine Schau | `mission` statt `demo` (all_units liegt in data/battles/) |
| `winter_town` | `multiplayer` | 4 Starts in Teams, Lobbykarte seit 088 | Ausgleich nie gemessen |
| `winter_village` | `multiplayer` | Startvariante und Turniere (056, 182) | – |

## Ergebnis (30.11.2026)

- **Kartendaten:** `tags = [...]` in `map.toml` (`sim::MapTag`: `multiplayer`, `mission`,
  `demo`, `learning`, `test`; `Map::tags`, `Map::has_tags`, `MapHeader::tags`). Reine
  Metadaten, nicht im Karten- und nicht im Zustands-Hash: Golden Hashes (Demo
  `0x60c5_d63a_5970_0649`, Wirtschaft `0xbfeb_c528_69da_68bb`) und Karten-Hashes unverändert.
  Unbekannter Tag, leere Liste oder doppelter Tag: Karte lädt nicht. Ohne `tags`: Standard
  `multiplayer`.
- **Quellen:** Skizze (`tags`, über `base` vererbt; `gen_sketch` reicht es durch), Geodaten
  `site.json` (`"map": {"tags": …}`, `tools/geo_import.py`), Code-Generatoren behalten die
  Tags der vorhandenen `map.toml` (`mapgen::kept_tags_line`), Editor schreibt sie immer
  (neue Karte `multiplayer`, Häkchen „Zweck“ im Speichern-Dialog, `MapEditor.set_map_tags`).
- **Alle 71 Karten getaggt** (Tabelle oben und in `docs/MAPS.md` „Map tags“): 49
  `multiplayer`, 15 `test`, 9 `mission`, 6 `demo`, 1 `learning` (manche mehrfach).
  Neu erzeugt: alle 46 Skizzenkarten (43 aus `gen_sketch::ALL` plus `eastern_village_chaos`,
  `tower_test`, `tunnel_test`) – Höhen, Gelände und Objekte Bit für Bit gleich, in
  `map.toml` nur die neue Zeile `tags = …` nach `generator`. Probe der Code-Generatoren:
  `gen-map test_small` behält die Tags (das `terrain.png` weicht schon vorher von Hand ab,
  zurückgesetzt).
- **Prüfungen:** `just map-check` meldet eine Karte ohne `tags` als Fehler und nennt die
  Tags in der Zusammenfassung (die Prüfung des Editors genauso). Test
  `crates/mapgen/tests/map_tags.rs`: jede Karte nennt bekannte Tags; `mission` nur mit Skript
  und jede Karte mit Menümissionen trägt `mission`; `multiplayer` mit mindestens zwei
  Starts; `*_test` trägt `test`; Tags der Skizze = Tags der Karte. Dazu
  `sim::scenario::tests::tags_are_read_but_not_hashed`, `editor/tests/map_tags.rs`,
  `mapgen::tests::generators_keep_the_tags_of_the_map_there`.
- **Kartenauswahl** (Einzelspieler, LAN, Steam): Filter „Zweck“ (Alle, Mehrspieler,
  Mission, Demo, Lernen; „Test“ nur mit Schalter), Zweck in den Details. Karten mit `test`
  sind versteckt, außer mit dem Entwickler-Schalter (Einstellungen → Oberfläche,
  „Entwickler: Testkarten zeigen“, oder `--dev-maps`); „Öffnen“ im Editor zeigt sie immer.
  Texte englisch und deutsch (`menu.csv`, `settings.csv`). Selbsttest: 56 von 71 Karten
  ohne Schalter, Filter Mehrspieler/Demo/Lernen, mit Schalter alle 71 und Filter Test 15.
- **Doku:** `docs/MAPS.md` „Map tags (prompt 247)“ (Bedeutung, Prüfungen je Tag, Quellen,
  Regel für Kartenprompts, Tabelle aller Karten), Hinweise in `docs/TEAMS.md`, `docs/AI.md`
  (Turniere nur für `multiplayer` Pflicht), `docs/MISSIONS.md`. In 153–162 und 168–172
  oben eine Zeile „Zweck“ (alle Spielerkarten `multiplayer`, Ausgleich und Turnier bleiben
  Pflicht; Ansichtskarten von 155, 157, 160 `test`); `prompts/README.md`: Zeile für 247
  und die Regel für Kartenprompts in den Grundsätzen.
- **Tests:** `just check` grün (939 Tests), `just selftest` grün (nur die 37 alten Fehler
  „Invalid polygon data“), `just editor-selftest` grün.
- **Offen:** Die zehn Karten nach Bildvorlagen aus 088 (Entscheidung 10) sind `multiplayer`
  ohne gemessenen Ausgleich und ohne Turnier – nachholen oder auf `demo` umstellen. Keine
  KI-Turniere in diesem Prompt (keine neue Karte); der Vorteil für Ost seit Prompt 136 bleibt
  offen.
