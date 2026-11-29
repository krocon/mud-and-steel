# Entwicklungsumgebung für Mud and Steel auf diesem Mac einrichten

Dieser Mac (Mac mini M1, frisch, Claude Code ist installiert) soll eine vollständige
Entwicklungsmaschine für das Spiel "Mud and Steel" werden, damit du hier an Prompts
arbeiten kannst wie auf meinem anderen Mac. Sprich mit mir Deutsch.

Arbeite die Schritte der Reihe nach ab und führe eine Aufgabenliste. Die unten
genannten Installationen sind hiermit freigegeben; für alles andere (weitere Software,
Löschen, Systemeinstellungen) frag vorher. Was ein Passwort, `sudo`, eine Anmeldung
oder einen Klick in einem Systemdialog braucht, mache ich selbst: gib mir dann den
genauen Befehl in einem eigenen Codeblock und warte, bis ich "fertig" sage. Tippe nie
Passwörter, Tokens oder API-Schlüssel selbst ein.

## Projekt in Kürze

- Öffentliches Repository: `https://github.com/krocon/mud-and-steel` (Git LFS, ca. 2,2 GB)
- Privates Repository: `https://github.com/krocon/mud-and-steel-sfx` (ca. 160 MB),
  muss **neben** dem Hauptrepository liegen (`../mud-and-steel-sfx`)
- Ablageort: `~/RustroverProjects/mud-and-steel` und `~/RustroverProjects/mud-and-steel-sfx`
- Rust-Simulation + Godot-4-Darstellung, Befehle über `just`
- Feste Versionen (Quelle der Wahrheit ist `docs/VERSIONS.md` im Repository; wenn es
  dort anders steht, gilt das Repository):
  - Rust 1.100.0 (über `rust-toolchain.toml`, rustup installiert es selbst)
  - Godot **4.7.2-stable** (genau diese Version, als `godot` im `PATH`)
  - Blender **5.3.0** unter `/Applications/Blender.app` (Standardpfad im `justfile`)
  - Git LFS 3.8.x, cargo-nextest 0.9.x, just
- Weitere Werkzeuge, die Skripte aufrufen: `python3` (≥ 3.10) mit `numpy`
  (`tools/audio/synth.py`), `ffmpeg`/`ffprobe` (Audio, Videos), ImageMagick `magick`
  (Bildserien), `node` (einige Hilfsskripte), `gh` (GitHub)

## Schritt 0: Bestandsaufnahme

Prüfe und berichte kurz: macOS-Version, Architektur (`uname -m` muss `arm64` sein),
Arbeitsspeicher, freier Plattenplatz. Nötig sind mindestens **40 GB frei** (LFS-Daten,
Checkout, `target/` mit mehreren Profilen, Godot-Importcache). Blender 5.3 und Godot
4.7 brauchen ein aktuelles macOS; ist es zu alt, sag es mir, bevor du weitermachst.
Schau auch nach, was schon da ist (`xcode-select -p`, `brew`, `git`, `rustup`,
`godot`, `python3`), und überspring Fertiges.

## Schritt 1: Xcode Command Line Tools

Falls `xcode-select -p` fehlschlägt: `xcode-select --install` (Dialog klicke ich).

## Schritt 2: Homebrew

Falls `brew` fehlt: Der offizielle Installer braucht mein Passwort, also gib mir den
Befehl von https://brew.sh und danach die zwei Zeilen für `~/.zprofile`
(`eval "$(/opt/homebrew/bin/brew shellenv)"`). Prüfe danach `brew --version`.

## Schritt 3: Werkzeuge über Homebrew

```bash
brew install git git-lfs just cargo-nextest rustup ffmpeg imagemagick node python gh numpy
```

- `numpy` als Homebrew-Formel, damit das Homebrew-`python3` es ohne venv importieren
  kann (kein `pip --break-system-packages`).
- Danach `rustup` in den `PATH` bringen (Homebrew sagt, wie; meist
  `$(brew --prefix rustup)/bin`), `rustup default stable` ist nicht nötig, das Repository
  pinnt die Version.
- `git lfs install` einmal ausführen.
- Prüfe, dass `python3` auf das Homebrew-Python zeigt und
  `python3 -c "import numpy"` funktioniert.

## Schritt 4: Godot 4.7.2

Nicht per `brew --cask` (dort liegt evtl. eine andere Version). Lade das offizielle
Release herunter, zeig mir vorher Dateiname, Quelle und Größe:
`https://github.com/godotengine/godot/releases/download/4.7.2-stable/Godot_v4.7.2-stable_macos.universal.zip`
Entpacke es in ein eigenes leeres Verzeichnis, verschiebe `Godot.app` nach
`/Applications` und lege den Link an:

```bash
ln -s /Applications/Godot.app/Contents/MacOS/Godot /opt/homebrew/bin/godot
```

Prüfe `godot --version` (muss mit `4.7.2.stable` beginnen). Falls macOS die App beim
ersten Start blockiert, sag mir, dass ich sie einmal per Rechtsklick → Öffnen starten
soll; schalte Gatekeeper nicht selbst ab.

## Schritt 5: Blender 5.3.0

Ebenfalls offizielles Release (vorher Name/Quelle/Größe zeigen):
`https://download.blender.org/release/Blender5.3/blender-5.3.0-macos-arm64.dmg`
Mit `hdiutil attach` einhängen, `Blender.app` nach `/Applications` kopieren, wieder
aushängen. Prüfe `/Applications/Blender.app/Contents/MacOS/Blender --version`.
Findest du den Link nicht, schau unter https://download.blender.org/release/ nach dem
passenden arm64-Image statt zu raten.

## Schritt 6: GitHub und Git

1. `gh auth login` mache ich selbst (Browser-Anmeldung); gib mir den Befehl.
   Danach `gh auth setup-git`, damit `git` über `gh` authentifiziert.
2. Frag mich nach Name und E-Mail für `git config --global user.name/user.email`
   (dieselben wie auf dem anderen Mac).
3. Klonen:

```bash
mkdir -p ~/RustroverProjects && cd ~/RustroverProjects
git clone https://github.com/krocon/mud-and-steel.git
git clone https://github.com/krocon/mud-and-steel-sfx.git
```

4. Prüfe, dass die LFS-Dateien echt geladen sind (`git lfs ls-files | head`,
   eine `.png` oder `.glb` darf kein LFS-Pointer mit `version https://git-lfs...` sein;
   sonst `git lfs pull`).
5. Lies danach `CLAUDE.md`, `README.md` und `docs/VERSIONS.md` im Repository; ab hier
   gelten die Regeln von `CLAUDE.md` (z. B. nie `git push` ohne meine Freigabe).

## Schritt 7: Bauen und prüfen

Im Hauptrepository, nacheinander (nicht parallel; ein M1 mini wird sonst heiß und
knapp mit dem Speicher). Lange Befehle im Hintergrund laufen lassen:

1. `just check` (fmt, clippy, alle Tests, wie CI). Der erste Lauf lädt die
   Rust-Toolchain 1.100.0 und kompiliert alles, das dauert. Der Golden-Hash-Test in
   `crates/sim/tests/determinism.rs` muss bestehen; wenn nicht, ist das ein echter
   Befund, den du mir meldest, nicht etwas zum Anpassen.
2. `just sim 1000 42` und den Hash notieren.
3. `just build` (GDExtension), dann `just import` (Headless-Import; der Workaround für
   den Godot-4.7.2-Absturz beim ersten Import steckt in `tools/godot-import.sh`).
4. Private Klänge: `just audio-private`, danach erneut `just import`. `git status`
   darf danach keine Audiodatei zeigen (die `priv_*.wav` sind gitignored).
5. `just selftest` (headless: Menü, Einstellungen, Partien, Ergebnis).
6. `just sounds-web --index` und `just units-web-sync` einmal laufen lassen und
   prüfen, dass sie ohne Fehler durchgehen.
7. Wenn ich am Mac sitze: `just run` startet das Spiel mit Fenster; frag mich vorher.
   Für `just thumbnails` braucht Godot ein Fenster (Bildschirm muss an sein).

Wenn ein Schritt wegen eines fehlenden Werkzeugs scheitert, das hier nicht steht:
benennen, Installationsweg vorschlagen und fragen.

## Schritt 8: Was ich selbst nachreiche (nur daran erinnern)

- **API-Schlüssel** für die Sprachaufnahmen: `../mud-and-steel-sfx/.env` nach dem
  Muster von `.env.example` (ElevenLabs). Die Datei kopiere ich selbst vom anderen
  Mac; du legst sie nicht an und liest keine Schlüssel vor.
- **Claude-Memory** vom anderen Mac: Ich kopiere den Ordner
  `~/.claude/projects/-Users-marckronberg-RustroverProjects-mud-and-steel/memory/`
  hierher. Sag mir, unter welchem Projektschlüssel er hier liegen muss (der Name
  hängt vom Pfad des Checkouts und vom Benutzernamen dieses Macs ab), und prüf danach,
  dass `MEMORY.md` geladen wird.
- **Steam** (`just online`) ist optional und braucht den Steam-Client; nur
  installieren, wenn ich es will.
- Energiesparen: Für lange Prompt-Läufe sollte der Mac nicht einschlafen; das stelle
  ich in den Systemeinstellungen selbst ein.

## Abschluss

Berichte mir am Ende als Tabelle: Werkzeug, erwartete Version, gefundene Version, OK.
Darunter: welche `just`-Befehle bestanden haben, welche nicht (mit Ausgabe), wie lange
`just check` beim ersten und beim zweiten Lauf gedauert hat, und was noch offen ist.
Committe nichts; an diesem Prompt gibt es nichts zu committen.
