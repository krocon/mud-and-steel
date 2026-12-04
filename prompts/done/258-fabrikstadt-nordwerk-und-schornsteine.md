# Prompt 258 – Fabrikstadt: Nordwerk (Werksturm, Backstein-Fabrikhallen, Schornsteine & Rohrbrücken)

> In einer frischen Session im Repo-Ordner ausführen. Benötigt Blender (`docs/VERSIONS.md`).
> Lies zuerst `CLAUDE.md`, `docs/ASSETS.md` („Environment objects“, „Material slots“,
> „Surfaces per building“, „Polygon and texture budgets“), `docs/SOURCES.md`,
> `prompts/155-industriebauten-fabriken-hafen-gueterzuege.md` sowie im Code:
> `tools/blender/kit/industrial.py` (`works_tower`, `factory_hall`, `chimney_brick`),
> `tools/blender/kit/city_landmarks.py` (`chimney_tall`, `power_station`),
> `assets-src/blueprints/neutral/env_works_tower.toml`,
> `assets-src/blueprints/neutral/env_factory_hall.toml`,
> `assets-src/blueprints/neutral/env_chimney_brick.toml`,
> `assets-src/blueprints/neutral/env_chimney_tall.toml`,
> `data/catalog/neutral.toml`,
> `data/objects.toml`,
> `data/destruction.toml`,
> `godot/scenes/world/tall_tower.gd`,
> `build/factory_city/design.py`.
>
> **Stil-Referenz (nicht im Repo, nur lokal lesen):**
> `docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (Nordwerk in `H1–M4`: großer
> Werksturm `I2`, lange verbundene Backsteinhallen `H2–M3`, zwei gigantische
> rauchende Schornsteine `K3` & `L3`, zwei mittelhohe Zwillings-Schornsteine
> `I2`, erhöhte Stahl-Rohrbrücken über die Werkshöfe) und
> `prompts/156-2d-karte.png`.
> **Hinweis zum Golden Hash:** Änderungen an bestehenden Modellen (`env_works_tower`,
> `env_factory_hall`, `env_chimney_brick`, `env_chimney_tall`) lassen den Golden
> Hash unverändert; das neue Brücken-/Kulissenobjekt `env_pipe_bridge` in
> `data/objects.toml` erweitert die Regeltabellen gewollt (Hash sauber prüfen,
> aktualisieren und dokumentieren).

## 1. Vorlagenanalyse & Ist-Zustand

Das **Große Nordwerk (`H1–M4`)** ist die architektonische Krone von
`docs/.vorlagen/fabrikstadt/fabrikstadt.webp`:
1. **Dunkler Backstein-Werksturm (`env_works_tower`, `I2`):**
   - Massiver, 4–5-geschossiger Industrieturm (`~26 × 26 × 38 m`) mit dunklem
     rußigen Backstein (`[surface] brick = "dark"`), außenliegendem dunklem
     **Stahlfachwerk-Gerüst** (Eckstützen, Querbalken, diagonale Verstrebungen),
     hohen gesprossten Industriefenstern, überstehendem Dachgesims, flachem
     Walmdach mit **aufgesetzter Dachlaterne / Belüftungshaube** und
     Rohranschlüssen.
   - *Ist-Zustand:* Der aktuelle Prototyp wirkt noch etwas glatt-kastenförmig
     ohne das markante Außen-Stahlskelett, die rußige Backstein-Patina und den
     gestuften Dachaufbau.
2. **Mehrgeschossige Backstein-Fabrikhallen (`env_factory_hall`, `H2–M3`):**
   - In `fabrikstadt.webp` bestehen die großen Werkshallen aus **warm-dunklem
     rotem bis rostbraunem Industriebackstein** (`#7a4632`–`#5e382a`) mit
     rhythmischen **Lisenen / Wandpfeilern**, großen **Rundbogen- oder
     Segmentbogen-Sprossenfenstern**, giebelständigen **Satteldächern aus
     verwittertem graubraunem Zinkblech/Schiefer** (`#5a5650`–`#726b62`) mit
     durchlaufendem **verglastem Dachreiter (Oberlichtband)**, Dachlüftern und
     massiven Backstein-Eckgiebeln!
   - *Ist-Zustand:* Die aktuelle `env_factory_hall` ist zu niedrig, zu blass
     und hat ein einfaches glattes Kasten-Oberlicht ohne echte Bogenfenster-
     Lisenen, Giebelprofile und rußige Ziegelpatina.
3. **Hohe & mittlere Fabrikschornsteine (`env_chimney_tall`, `env_chimney_brick`):**
   - In `fabrikstadt.webp` ragen am Nordwerk zwei riesige konische
     Backsteinschornsteine (`K3`, `L3`) sowie zwei schlankere Schornsteine links
     am Werksturm (`I2`) auf: tiefer, warmer **terrakotta-rostbrauner Backstein**
     mit deutlich abgesetztem **gemauertem Vierkantsockel** mit Rundbogen-
     Blendnische, feinen **eisernen Spannringen**, dunkler **Rußschwärzung am
     oberen Drittel** und auskragendem gemauertem Kronenkopf!
4. **Aufgeständerte Stahl-Rohrbrücken & Fördergänge (`env_pipe_bridge`, neu):**
   - Charakteristisches verbindendes Element im Nordwerk (`I2–L3`): erhöhte
     **Stahlfachwerk-Rohrbrücken / geschlossene Fördergänge** (`~6–8 m` über dem
     Boden auf Stahlstützen), die den Werksturm, die Kesselhäuser und die
     Haupt-Fabrikhallen hoch über den Werkshof hinweg verbinden!

## 2. Ziel

1. **`env_works_tower` überarbeiten (`tools/blender/kit/industrial.py`):**
   - Dunkler Backstein (`[surface] brick = "dark", roof = "slate"`), kräftiges
     außenliegendes Stahl-Tragwerk (Stützen, Riegel, Kreuzverbände in `DARK_METAL`),
     tiefe Sprossenfenster-Bänder, vorspringendes Hauptgesims, gestufte
     Dachlaterne mit Lüftungslamellen und Kaminanschluss.
   - `Intact`, `Damaged` (aufgerissenes Dach, schräg hängendes Stahlgitter,
     ausgebrochene obere Wand), `Ruin` (halber Backstein-Stumpf mit verbogenen
     Stahlträgern und Ziegelschutt). Budget `≤ 3 000 Tris`.
2. **`env_factory_hall` überarbeiten (und optional `Wing` / `Double`-Variante ergänzen):**
   - Echte mehrgeschossige Backsteinfassade mit vorspringenden Wandpfeilern
     (Lisenen), Segmentbogen-Industriefenstern, gestuftem Backstein-Ortgang an
     den Giebeln, profiliertem Satteldach (`roof = "slate"`), durchlaufendem
     verglastem Satteldach-Oberlichtband, kleinen Schlot-/Lüfterhauben und
     Ladetoren an der Giebel-/Längsseite.
   - `Intact`, `Damaged` (eingestürztes Dachfeld mit freiliegenden
     Stahldachbindern, geschwärzten Wänden), `Ruin` (stehende gezackte
     Backstein-Außenwände mit Ziegel- & Stahlträger-Trümmern im Inneren).
     Budget `≤ 3 000 Tris`.
3. **`env_chimney_brick` & `env_chimney_tall` verfeinern:**
   - Kräftiger gemauerter Vierkantsockel mit Gesims & Bogen-Blendnische,
     dunkle eiserne Spannbänder (`DARK_METAL`), markante Ruß-Kopfkrone
     (dunkel gebackene Vertex-Farben im oberen Schaftdrittel!), Fallregel
     (`Debris`-Variante in `tall_tower.gd`) bleibt erhalten!
4. **Neues Industrie-Verbindungsmodul `env_pipe_bridge` (`28,0 × 4,2 × 9,5 m`):**
   - Aufgeständerte Stahlfachwerk-Rohrbrücke (zwei dicke genietete Dampf-/Gasrohre
     + seitlicher geschlossener Blech-Fördergang auf `6,2 m` lichter Durchfahrtshöhe,
     getragen von zwei schmalen Stahlstützen-Paaren an den Enden; `blocks = "none"`
     bzw. `Shape::Feet` nur an den Stützen, sodass Fahrzeuge darunter durchfahren).
   - `Intact`, `Damaged`, `Ruin`, Budget `≤ 1 500 Tris`.
5. **Aktualisierung auf `factory_city` (`build/factory_city/design.py`):**
   - 3–4 `env_pipe_bridge`-Übergänge exakt wie in `fabrikstadt.webp` zwischen
     Werksturm (`I2`), Star-Hof-Halle (`I3`), Großhalle (`K2–L3`) und den
     Kesselhäusern (`K3–L3`) spannen.

## 3. Prüfen und zeigen

- `just env env_works_tower env_factory_hall env_chimney_brick env_chimney_tall env_pipe_bridge`
- `just validate-env env_works_tower env_factory_hall env_chimney_brick env_chimney_tall env_pipe_bridge`
- `just building-preview` für jedes der 5 Modelle direkt neben
  `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`.
- `just import && just thumbnails --only=env_works_tower,env_factory_hall,env_chimney_brick,env_chimney_tall,env_pipe_bridge && just units-web-sync && just catalog-doc`
- `python3 build/factory_city/design.py && just gen-sketch factory_city && just map-check factory_city`
- `just factory-city-shots north_works_after` (`works`, `compare_oblique.png`).
- `just check`, `just selftest`; Golden Hashes wegen `env_pipe_bridge` sauber
  dokumentiert aktualisieren.

## 4. Nicht Teil dieses Prompts

- Schornstein-Rauchpartikel (Prompt 250), Südwerk & Fördertürme (Prompt 259).

## Abschluss

Nach Abschluss diese Datei mit `git mv prompts/258-fabrikstadt-nordwerk-und-schornsteine.md prompts/done/`
verschieben, Ergebnisabschnitt ergänzen und den Status in `prompts/README.md` auf „erledigt“ setzen.


## Ergebnis

- Nordwerk-Gebäude komplett überarbeitet:
  - `env_works_tower` (`tools/blender/kit/industrial.py`, 596/3 000 Tris): dunkler Backstein, kräftiges Außen-Stahlskelett (`DARK_METAL`) mit Kreuzverbänden, Walmdach, Dachlaterne & Kaminanschluss;
  - `env_factory_hall` (655/3 000 Tris): roter Industriebackstein (`brick = "red", roof = "slate"`), Lisenen, gestufte Giebel, verglastes Satteldach-Oberlichtband, Lüfterhauben & freiliegende Stahldachbinder in `Damaged`;
  - `env_chimney_tall` (1 396/6 000 Tris) & `env_chimney_brick` (812/3 000 Tris): Blendnischen am Vierkantsockel, dunkle eiserne Spannringe & rußgeschwärzte Oberkrone (`DARK_METAL`).
- Neues Verbindungsmodul `env_pipe_bridge` (`28 × 4,2 × 9,5 m`, 1 036/1 500 Tris, `6,2 m` lichte Durchfahrt, `blocks = "none"`, `Intact`/`Damaged`/`Ruin`) gebaut, registriert und 4× zwischen den Nordwerk-Hallen (`I2–L3`) auf `factory_city` gespannt.
