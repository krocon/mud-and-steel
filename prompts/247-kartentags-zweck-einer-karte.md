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
