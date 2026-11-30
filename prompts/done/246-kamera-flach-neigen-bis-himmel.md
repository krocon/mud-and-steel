# Prompt 246 – Kamera flach neigen, bis der Himmel zu sehen ist

> In einer frischen Session im Repo-Ordner ausführen. Lies zuerst `CLAUDE.md`,
> `docs/CONTROLS.md` (Kamera) und in `docs/ARCHITECTURE.md` die Abschnitte zu
> Kamera, Atmosphäre und Umland. Im Code: `godot/scenes/camera/rts_camera.gd`
> (`PERSPECTIVES`, `tilt_min_deg`, `pitch()`, `tilt_range()`, `edge_depths()`,
> `ground_reach()`, `shadow_reach()`, `view_stretch()`, `_apply()`),
> `godot/scenes/world/atmosphere.gd` (`_build_environment`: Himmel, Dunst),
> `godot/scenes/world/map_surround.gd` (Umland, Prompt 222),
> `godot/scenes/camera/ground_pick.gd`, das Kamera-Gizmo und das
> Sichtfeld-Trapez der Minimap (Prompt 096). Vorgänger:
> `prompts/done/096-kamera-gizmo-drehen-neigen.md`,
> `prompts/done/217-perspektiv-kamera-weiter-winkel.md`,
> `prompts/done/222-umland-um-die-karte.md`.
>
> **Reine Darstellung:** `crates/sim` bleibt unberührt, die Golden Hashes
> ändern sich nicht. Keine Godot-Physik, nichts Spielrelevantes in Godot.

## 1. Ziel

Der Spieler darf die Kamera so flach neigen, dass über dem Land der Himmel
erscheint: Horizont im oberen Bildteil, darüber ein Streifen Himmel mit
Wolken, darunter das Gelände, das im Dunst bis zum Horizont ausläuft.

Vorlage (nur für Bildaufbau und Stimmung, nichts daraus übernehmen):
`docs/.vorlagen/kamera/flacher-winkel-mit-himmel.png` (nicht im Repo). Dort
liegt der Horizont bei etwa 12–15 % der Bildhöhe von oben, vorn sieht man die
Fahrzeuge schräg von oben, hinten Felder und Baumreihen bis zum Horizont.

Die Standardansicht bleibt, wie sie ist: Neigung 0 zeigt genau das Bild von
heute, der Haus-Knopf führt dorthin zurück. Es ändert sich nur, wie weit man
flacher neigen darf.

## 2. Bestand

- `pitch() = base_pitch() + tilt`, begrenzt auf `tilt_min_deg` …
  `tilt_max_deg`. `tilt_min` steht je Perspektive in `PERSPECTIVES`:
  `classic` 25° (FOV 30°), `wide` 32° (FOV 52°). Beide Werte sind so gewählt,
  dass die obere Bildkante 6° unter dem Horizont bleibt, also **kein** Himmel
  zu sehen ist.
- `edge_depths()` rechnet eine obere Bildkante, die weniger als 6° unter dem
  Horizont liegt, als 6°. Daraus folgen `ground_reach()`, Schattenweite
  (`shadow_reach()`, `SHADOW_PER_REACH`), Far-Plane (`FAR_PER_REACH`),
  Schatten-Splits, `view_stretch()` (Dunst und Tiefenschärfe).
- Himmel: `ProceduralSkyMaterial` aus dem Wetter-Preset (ohne Wolken), Dunst
  mit `fog_sky_affect`. Wolken gibt es bisher nur als Schatten auf dem Boden
  (`cloud_shadow.gdshaderinc`, `cloud_clock`).
- Umland (222): 1100-m-Schürze um die Karte, Fernbäume, Wasserfortsetzung;
  Qualität `low` ohne Schürze, dort Himmel/Dunst als Ersatz.

## 3. Umsetzung

### 3.1 Neigungsgrenze

- Neue flachste Neigung je Perspektive so, dass der Himmel höchstens etwa
  20 % der Bildhöhe einnimmt. Richtwerte (Horizont bei `tan(pitch) =
  0,6 · tan(FOV/2)` über der Bildmitte): `wide` etwa 16°, `classic` etwa 9°.
  Probiere es an Bildern aus und lege die Werte fest; `classic` darf einen
  kleineren Himmelsanteil bekommen, wenn die fast waagerechte Sicht dort
  schlecht aussieht.
- Die Grenze gilt für alle Wege zu neigen: Gizmo, Mausrad auf dem Gizmo,
  Tasten, Zieh-Geste auf der Karte, `snap_tilt`. Die Stufen der Tasten
  (`tilt_step_deg`) bleiben.
- Die Kommentare in `rts_camera.gd` („6 degrees below the horizon, so no sky
  shows“) und die Beschreibung in `docs/` an die neue Regel anpassen.
- Der Karteneditor nutzt dieselbe Kamera. Entscheide nach einem Blick, ob er
  die neue Grenze übernimmt; wenn sie dort stört, bleibt er bei der alten.

### 3.2 Sichtweite, Far-Plane, Schatten

- Mit sichtbarem Horizont ist die Bodenweite an der oberen Kante unendlich.
  Die Far-Plane folgt dann nicht mehr `ground_reach()`, sondern einer festen
  Obergrenze: so weit, wie Umland und Dunst reichen (Kartenrand + Schürze,
  aus `map_surround.gd` bzw. der Kartengröße abgeleitet, eine Stelle im Code).
- Schatten folgen dem Horizont **nicht**: Schattenweite auf einen Höchstwert
  begrenzen (in Kameradistanzen und in Metern), dahinter blenden die Schatten
  im Dunst aus. Die Stufen (`shadow_step_for`) und Splits müssen bei der
  flachsten Neigung stabil bleiben (kein Flackern beim Neigen, kein
  sichtbarer Schattenrand im Vordergrund). Vergleiche den Schatten-Atlas-Bedarf
  mit dem Stand aus Prompt 205.
- `view_stretch()` darf bei flacher Neigung nicht ins Unendliche laufen:
  Dunst und Tiefenschärfe mit einer Obergrenze führen.
- Near-Plane und Tiefenpräzision prüfen (kein Z-Flimmern am fernen Boden,
  an Wasser und Straßen).

### 3.3 Himmel

- Der Himmel muss sich sehen lassen: Farbverlauf aus dem Wetter-Preset wie
  bisher, dazu **Wolken** passend zu Wetter und Tageszeit (klar: wenige helle
  Wolken wie in der Vorlage; bedeckt: geschlossene Decke; Regen/Schnee: grau).
  Einfachste tragfähige Lösung wählen, etwa ein eigener Sky-Shader mit einer
  Rausch-Textur statt `ProceduralSkyMaterial`; keine volumetrischen Wolken.
- Die Wolken ziehen mit derselben Uhr und Windrichtung wie die
  Wolkenschatten (`cloud_clock`), stehen also in der Pause. Ohne
  `cloud_clock` (Editor, Werkzeuge) stehen sie still.
- Sonne am Himmel sichtbar und zur Richtung des `DirectionalLight3D` passend.
- Das Umgebungslicht (`ambient_light_sky_contribution`) darf sich durch den
  neuen Himmel in der Standardansicht nicht sichtbar ändern: Vorher/Nachher
  der Standardansicht vergleichen.
- Die Einstellung „Wolkenschatten aus“ schaltet die Himmelswolken nicht ab.

### 3.4 Horizont und Kartenrand

- Der Übergang Boden → Himmel muss sauber sein: Die Schürze läuft im Dunst
  aus, ihre Außenkante ist bei keiner Neigung, Drehung und keinem Zoom als
  Linie oder Stufe zu sehen. Reicht sie nicht, Schürze vergrößern oder den
  Dunst zum Horizont so führen, dass Boden- und Himmelsfarbe am Horizont
  zusammenlaufen (`fog_sky_affect`, `ground_horizon_color`).
- Fernbäume (`_Far`) dürfen als Silhouette am Horizont stehen; sparsam, ohne
  Schatten, nur wenn die Bildrate es trägt.
- Küsten- und Flusskarten: Das Wasser reicht ebenfalls bis in den Dunst.
- Qualität `low` (keine Schürze): Der Kartenrand darf nicht als Kante vor dem
  Himmel stehen. Entweder dort die alte Neigungsgrenze behalten oder den
  Ersatz aus 222 (Variante c) so anpassen, dass es trägt. Einfachere Lösung
  nehmen und im Abschlussbericht nennen.
- Auch aus der Kartenecke und am Kartenrand prüfen, mit Blick nach außen.

### 3.5 Bedienung mit Himmel im Bild

- `GroundPick`: Ein Strahl in den Himmel trifft nichts. Klicks, Befehle,
  Bauvorschau, Zielvorschau und Auswahlrahmen dürfen dort nichts auslösen und
  nichts ins Unendliche oder an den Kartenrand werfen; ein Auswahlrahmen, der
  in den Himmel reicht, wählt nur, was am Boden darunter liegt.
- Sichtfeld-Trapez der Minimap: obere Ecken an der Sichtgrenze bzw. am
  Kartenrand abschneiden statt ins Unendliche zu laufen.
- Kamera-Gizmo: Die Ellipse bleibt bei der flachsten Neigung erkennbar und
  greifbar (Mindesthöhe).
- Randscrollen, Zoom auf den Mauszeiger (Zeiger im Himmel: auf die Bildmitte
  zoomen), „Kamera folgt Einheit“, Nahansicht (`close_view.gd`) und Übersicht
  (`overview.gd`) weiter richtig; Marker am Bildrand (`hud/alerts.gd`) und
  Namensschilder/Balken über fernen Einheiten nicht im Himmel verstreut
  (ab einer Entfernung ausblenden, falls nötig).
- Bodenabstand (`min_clearance`, `building_clearance`): Bei flacher Neigung
  und nahem Zoom nicht in Hügel, Häuser oder Bäume tauchen.
- Nebel des Krieges bleibt in der Ferne lesbar und flimmert nicht.
- Flugzeuge, Leuchtspur und Rauch vor dem Himmel prüfen (keine abgeschnittenen
  Partikel, keine dunklen Ränder an Rauch vor hellem Himmel).

### 3.6 Bildrate

Flach geneigt liegt viel mehr Land im Bild. Messen mit `just bench-view`
(falls nötig eine Messstelle „flachste Neigung“ ergänzen) auf `test_large`,
`dune_coast` und einer Stadtkarte, je Perspektive, nah und fern, verglichen
mit der bisherigen flachsten Neigung. Ziel: höchstens etwa 15 % mehr Zeit je
Bild bei Qualität `high`. Hebel in dieser Reihenfolge: Sichtweiten/LOD der
Objekt- und Streuschichten (Gras, Streu, Kleinobjekte enden früher im Dunst),
Schattenweite, Fernbäume. Messwerte in den Abschlussbericht.

Vor Messungen prüfen, ob andere Sessions im selben Checkout laufen.

## 4. Tests und Bilder

- `godot/scenes/self_test.gd` (`_tilt_test`, `_wide_perspective_test`): an die
  neuen Grenzen anpassen und ergänzen: flachste Neigung je Perspektive
  erreichbar; Far-Plane und Schattenweite endlich und unter ihren
  Obergrenzen; `view_stretch()` endlich; Bodenauswahl mit Strahl in den
  Himmel liefert „nichts“; Minimap-Trapez innerhalb der Karte; Bodenabstand
  flach und nah. Keinen Test abschwächen.
- Bilder vorher/nachher (braucht ein Fenster), abgelegt unter
  `build/sky-tilt/`: je Perspektive Standardansicht (muss gleich bleiben),
  bisherige und neue flachste Neigung, nah und fern; dazu Kartenecke, Küste
  (`dune_coast`), Gebirge (`mountain_pass`), Stadt, Qualität `low`, je ein
  Wetter klar/bedeckt/Regen und eine Dämmerung. Dafür `just view-shots` oder
  die Stills von `tools/trailer-shots.sh` erweitern (wie `surround-shots`),
  ein `just`-Rezept dazu. Die Bilder ansehen und Mängel beheben, nicht nur
  erzeugen.
- `just selftest`, `just editor-selftest`, `just check` grün.

## 5. Doku

- `docs/CONTROLS.md`: Neigen bis zum Himmel.
- `docs/ARCHITECTURE.md`: neue Neigungsgrenze, Obergrenzen für Far-Plane,
  Schatten und Dunst, Himmel mit Wolken, Verhalten bei Qualität `low`.
- `docs/PERFORMANCE.md`: Messwerte.
- Neue Texte der Oberfläche (falls welche entstehen) in
  `godot/locale/*.csv`, englisch und deutsch.

## 6. Abgrenzung

- Keine Ego- oder Bodenkamera, kein Blick nach oben: Die Kamera schaut immer
  auf den Boden, der Horizont bleibt im oberen Bildteil.
- Keine volumetrischen Wolken, kein Tag-Nacht-Verlauf, kein neues Wetter.
- Keine Änderung an Standardneigung, Zoomkurve, FOV der Perspektiven.
- Trailer-Kamera (`trailer_shots.gd`) nur anfassen, soweit der neue Himmel
  ihre Bilder ändert; dann die betroffenen Stills kurz prüfen.

## 7. Abschluss

- Commit (englisch) nach Rückfrage, kein Push. Golden Hashes unverändert.
- Diesen Prompt per `git mv` nach `prompts/done/` verschieben und die Zeile
  in `prompts/README.md` auf „erledigt“ setzen, mit den gewählten Grenzwerten,
  der Himmelslösung, dem Verhalten bei `low` und den Messwerten.

## Entscheidungen

| # | Frage | Entscheidung (vorläufig, autonom) | Begründung |
|---|---|---|---|
| 1 | Flachste Neigung | `classic` 10°, `wide` 16° (`tilt_min`); alte Grenze 25° / 32° bleibt als `tilt_min_ground` | Horizont bei 17 % bzw. 21 % der Bildhöhe von oben, Bilder in `build/sky-tilt/final/`; `classic` bewusst etwas weniger Himmel als der Richtwert 9° |
| 2 | Qualität `low` | alte Neigungsgrenze ohne Himmel | einfachste Lösung (Kartenrand stünde sonst vor dem Himmel) |
| 3 | Karteneditor | alte Grenze (`ground_only`) | Bearbeiten braucht den Boden im Bild |
| 4 | Nahansicht (Shift + F) | geht bis zur neuen flachsten Neigung | Bild wie die Vorlage (Fahrzeuge vorn, Horizont oben) |
| 5 | Himmel | eigener Sky-Shader mit dem Verlauf des `ProceduralSkyMaterial` (Radiance unverändert), Wolken aus der Rauschtextur der Wolkenschatten (4× größere Flecken, gebogene Ebene), Sonnenscheibe, Dunstband am Horizont | einfachste tragfähige Lösung; Umgebungslicht der Standardansicht bleibt (RMSE < 0,1 %) |
| 6 | Obergrenzen | Reichweite, Schatten, Dunst wie bei der alten flachsten Neigung (`reach_pitch`), Schatten höchstens 1 600 m; Far-Plane und deckender Dunst bis zum Ende des Landes im Blick, höchstens 2 km | Kosten wie vorher; 1 km/0,4 km brachten keine messbare Ersparnis |
| 7 | Kamera in Baumkronen | Blätter im Umkreis von 14 m lösen sich auf (nur flacher als die Zoomneigung), Kamera wird nicht angehoben | Anheben über Bäume machte die flache Sicht steil (ausprobiert) |
| 8 | Ferne Nadelbäume | Kegel der Fern-Karten umgedreht (glTF-V-Spiegelung), auch im Schatten; Vorschaubilder Fichte/Kiefer und Zypresse neu | stand auf der Spitze, erst in flacher Sicht sichtbar |

## Ergebnis (01.12.2026)

- **Neigung:** flachste Neigung 10° (`classic`) / 16° (`wide`), Horizont bei 17 % / 21 % der Bildhöhe; alle Wege (Gizmo, Rad, Tasten, Ziehen, `snap_tilt`, Nahansicht) über `tilt_range`. Qualität `low` und Editor behalten 25° / 32° (`set_sky_tilt`). Standardansicht unverändert (Vorher/Nachher RMSE < 0,1 %, `build/sky-tilt/compare/*_std-before_std-after_old_new.jpg`).
- **Grenzen:** `ground_reach` hält den Wert der alten flachsten Neigung (`reach_pitch`), damit Schatten, Splits, Dunst und `view_stretch` endlich; Schatten ≤ 1 600 m; `sky_share` 0→1, solange die obere Bildkante die letzten 6° bis zum Horizont steigt; dann Far-Plane = `land_end` (Ende des Umlands im Blick, ≤ 2 km) und deckender Dunst bei 0,8 davon. Umgekehrter Tiefenpuffer: kein Z-Flimmern gesehen.
- **Himmel:** `sky.gdshader` (Verlauf wie Godots prozedurale Himmel im Radiance-Pass, im Bild Sonne, Wolken, Dunstband); Wolken ziehen mit Uhr und Wind der Wolkenschatten (globale Uniforms, kein Neuberechnen der Radiance), stehen in der Pause und ohne `cloud_clock`; Bedeckung je Wetter (klar 0,3, bedeckt 0,88, Schnee 0,97, Nebel 0,95, Regen 1,0); „Wolkenschatten aus“ lässt die Himmelswolken.
- **Bedienung:** Strahl in den Himmel trifft nichts; Ziehen und Zoomanker nur auf Boden innerhalb `pick_reach` (Ziehen im Himmel tut nichts, Zoom zur Bildmitte); Minimap-Trapez an der Sichtgrenze und am Kartenrand geschnitten; Balken und Zustandsmarken jenseits `pick_reach` ausgeblendet; Gizmo-Ellipse mindestens 0,35 hoch; Blätter nahe der flachen Kamera lösen sich auf; ferne Kronen von der Seite wie runde Kronen beleuchtet.
- **Tests:** `self_test.gd` `_sky_view_test` je Perspektive (Grenze, Horizont, Himmel-Strahl, Far-Plane, Schatten, Dunst, Minimap, Ziehen, Klicks, Auswahlrahmen), Qualität `low`, Gizmo, Blätter. `just check` grün (939 Tests), `just selftest` grün (8 alte Fehler „Invalid polygon data“), `just editor-selftest` grün. Golden Hashes unverändert (`crates/sim` unberührt). Der Kartenauswahl-Selbsttest erwartete für `valley_fields` noch „Mehrspieler, Demo“ (seit 08cde5b6 nur `demo`); angepasst.
- **Bilder:** `just sky-shots [prefix]` (35 Ansichten) → `build/sky-tilt/before/`, `final/`, Vergleiche in `build/sky-tilt/compare/` (u. a. `vorlage_polder_wide_far_min.jpg`, `vorlage_close_wide_min.jpg`, `weather.jpg`, `*_before-after.jpg`).
- **Bildrate** (Mac mini M1, relativ, alte → neue flachste Neigung, `docs/PERFORMANCE.md`): `test_large` +3…+10 %, `dune_coast` −6…+2 %, `city_large` nah +30 % (classic 40 m) und +56 % (wide 24 m), fern +4…+13 %.
- **Offen:** flache Nahsicht in der großen Stadt über der ganzen Bench-Armee über dem Ziel von 15 % (nicht die fernen Häuser: Far-Plane 0,4–2 km ändert nichts); ferne Bäume (Fern-LOD) wirken in flacher Sicht noch dunkler als nahe; Rauch, Flugzeuge und Leuchtspur vor dem Himmel nur in `battle_kv2` geprüft – `battle_river_salvo` liefert auf diesem M1 schwarze Bilder (Metal „timeout waiting for fence“, auch auf dem Stand vor diesem Prompt).
