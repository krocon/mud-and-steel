# Prompt 137 – Großstadtbauten II: Uhrturm, Stadtpalast, Bahnhofshalle, Kraftwerk, Riesenrad, Backsteinblöcke (zerstörbar)

> In einer frischen Session im Repo-Ordner ausführen. **Voraussetzung:** Prompt 134
> (Großstadthäuser: Blockrand-Baukasten, `[[city_block]]`, vorab zerstörte
> Häuser) ist erledigt (`prompts/done/134-*`). **Empfohlen nach 135**
> (Gitterturm: Fallregel mit Trümmerband für hohe Bauten, Kamera an sehr hohen
> Objekten); ist 135 nicht erledigt, baut dieser Prompt die Fallregel selbst
> (Abschnitt 4) und 135 verwendet sie später. Lies zuerst `CLAUDE.md`, dann
> `prompts/done/134-*`, `prompts/done/078-hochhaeuser.md`,
> `prompts/done/020-zerstoerung.md` und, falls erledigt, `prompts/done/135-*`; in
> `docs/ASSETS.md` Gebäude, Baukasten, Budgets; in `docs/ARCHITECTURE.md`
> „Destruction“, Sicht, Wegfindung; `data/destruction.toml`, `data/objects.toml`,
> `docs/SOURCES.md`, `docs/PERFORMANCE.md`; in `docs/MAPS.md` die Skizzen-Tabellen
> (`[[building]]`, `[[rail]]`, `[[city_block]]`).
>
> **Vorlage** (nicht im Repo, nur lesen): `docs/.vorlagen/uhrturm/uhrturm.webp`,
> ein mit KI erzeugtes Stadtbild. Hier zählen nur die **Bauten**: ein Stadtpalast
> mit Vorplatz im Park, ein gotischer Bau mit hohem Uhrturm am Fluss, ein
> Riesenrad, eine Bahnhofshalle mit Tonnendach aus Eisen und Glas, ein
> Backstein-Kraftwerk mit Schornstein, Blöcke und gebogene Häuserzeilen aus
> Backstein. Die Karte baut Prompt 138.
>
> **Dieser Prompt läuft in drei Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Die Bauten einer **nordeuropäischen Großstadt um 1944**, als zerstörbare
Kartenobjekte: fünf Wahrzeichen und eine Backstein-Fassadenfamilie für die
Blöcke aus 134. Vorbilder sind **Bautypen**, keine bestimmten Gebäude: Nichts
wird lagegetreu oder im Detail nachgebildet, im Spiel tragen die Bauten neutrale
Namen. Maße als Bautyp mit Quelle nach `docs/SOURCES.md`; nichts aus anderen
Spielen.

## 2. Bauten

- **Uhrturm** `env_clock_tower`: schlanker, quadratischer Turm im Stil der
  Neugotik, um 90–100 m hoch, etwa 12 m Seitenlänge, Zifferblätter auf allen
  vier Seiten, spitzes Dach. Eigenes Objekt (fällt für sich).
- **Ratsbau** `env_council_hall` (der lange Bau am Fuß des Turms): neugotischer
  Flügelbau, drei bis vier Geschosse, aus zwei bis drei Stücken von je etwa 60 m
  (Mittelstück, Endstück mit kleinem Turm), am Kai aufreihbar.
- **Stadtpalast** `env_city_palace`: klassizistischer Bau, drei Geschosse,
  Mittelrisalit mit Säulen, als Mittelstück und zwei Seitenflügel (zusammen etwa
  110 m Front), dazu ein gepflasterter **Vorplatz** mit Gitter und Torpfeilern
  (Mauerstücke, überfahrbar nach den Regeln für Mauern).
- **Bahnhofshalle** `env_station_hall`: Tonnendach aus Eisen und Glas auf
  Backsteinlängswänden, etwa 60–70 m Spannweite, in Stücken von 40 m aufreihbar
  (vier bis fünf ergeben die Halle), dazu ein **Kopfbau** aus Backstein
  `env_station_front`. Die Halle ist an den Stirnseiten offen: Infanterie und
  Fahrzeuge können hindurch, wenn die Wegfindung das mit Gebäuden schon kann
  (Torhaus aus 134); sonst nur Infanterie und als Entscheidung festhalten. Glas
  als Durchsicht-Textur.
- **Kraftwerk** `env_power_station`: großer Backsteinblock (Kesselhaus und
  Maschinenhaus, etwa 120 m × 60 m, 30 m hoch, hohe schmale Fenster) und ein
  eigener **Schornstein** `env_chimney_tall` (um 90–100 m, Backstein oder Beton,
  rund oder kanneliert). Bautyp der 1930er Jahre.
- **Riesenrad** `env_big_wheel`: Bauart um 1900 (eisernes Speichenrad mit
  Gondeln wie kleine Waggons, um 60–65 m Durchmesser, auf zwei A-Böcken), nicht
  das moderne Aussichtsrad der Vorlage. Speichen als Durchsicht-Textur. Dreht
  sich langsam (nur Darstellung), steht nach dem ersten Schaden still.
- **Backsteinblöcke:** für jeden Haustyp aus 134 (gerade, Eck-, Keil-, Torhaus)
  eine Fassadenfamilie **Backstein**: vier bis fünf Geschosse, dunkelroter und
  gelber Ziegel, Schieferdach mit Schornsteinreihen, Erker, Läden im Erdgeschoss.
  Dazu neu ein **gebogenes Stück** `env_block_city_curve` (Innen- und
  Außenbogen, für Ringstraßen und halbrunde Häuserzeilen), das `[[city_block]]`
  an gekrümmten Blockkanten setzt.

Jeder Bau in `Intact`, `Damaged`, `Ruin` mit sichtbarem Inneren wie in 078/134.
Uhrturm und Schornstein: `Damaged` mit Löchern und fehlender Spitze, `Ruin` als
Stumpf (unterstes Viertel) plus Trümmerband. Riesenrad: `Damaged` verbogen und
mit fehlenden Gondeln, `Ruin` vom Bock gekippt. Dreiecke je Bau im Budget von
078 (große Bauten höchstens das Doppelte; in `docs/ASSETS.md` festhalten).

## 3. Regeln (Simulation)

- Einträge in `data/objects.toml` und `data/destruction.toml` nach dem Muster der
  Gebäude: Grundriss, Höhe, Sichtsperre, Besatzung, Brand, Trefferpunkte nach
  Masse (Richtgrößen: Ratsbau-Stück und Palast-Stück wie ein Blockrandhaus oder
  mehr, Kraftwerk etwa das Doppelte, Hallenstück weniger als ein Haus, Uhrturm
  und Schornstein wie eine Kirche, Riesenrad wenig).
- **Besetzbar:** Ratsbau, Palast, Kopfbau, Kraftwerk. Nicht besetzbar: Uhrturm,
  Schornstein, Riesenrad, Hallenstücke. Beobachter auf Türmen sind ein offener
  Punkt (neue Regelart).
- **Riesenrad:** nur die beiden Böcke sind Hindernisse; das Rad sperrt keine
  Sicht.
- **Der Golden Hash ändert sich** (neue Einträge in den Regeltabellen, ggf. die
  Fallregel); gewollter Regelzuwachs: Ursache prüfen, Hash neu setzen, im Commit
  nennen. Vergleichslauf auf einer Karte ohne die neuen Bauten zeigt gleiche
  Ergebnisse wie vorher.

## 4. Fallregel für hohe Bauten

Uhrturm und Schornstein **stürzen um**, wenn sie zerstört werden: deterministisch
in Richtung des letzten Treffers (auf acht Richtungen gerundet, wie bei
fallenden Bäumen), und hinterlassen ein **Trümmerband** in der Länge ihrer Höhe
und etwa der doppelten Breite ihres Grundrisses. Das Band sperrt Fahrzeuge,
bremst Infanterie und gibt ihr Deckung; was darunter steht, nimmt Schaden
(Gebäude und Bäume zerstört, Einheiten schwer getroffen; ein fester Wert je
Klasse).

- Ist 135 erledigt: dessen Regel verwenden und nur über die Tabelle auf die
  neuen Klassen ausdehnen (Länge aus der Objekthöhe).
- Sonst die Regel hier bauen, als Eigenschaft einer Zerstörungsklasse
  (`fall = true` oder ähnlich), sodass 135 sie nur noch einträgt.
- Fällt ein Turm in den Fluss, liegt das Band im Wasser und sperrt nichts
  (Boote: offener Punkt). Fällt er auf eine Brücke, nimmt die Brücke Schaden wie
  durch eine Sprengladung; mit Test.
- Alles in Festkomma, Zufall nur über `sim::Rng`.

## 5. Zusammenstellungen im Skizzen-Generator

Damit eine Karte die Bauten mit einer Zeile setzt (in `docs/MAPS.md`
beschreiben): **Ratsbau mit Uhrturm** (Linie am Kai, Turm an einem Ende),
**Stadtpalast mit Vorplatz** (Mittelpunkt, Blickrichtung), **Bahnhof** (Halle
aus n Stücken, Kopfbau, Gleise als `[[rail]]` aus der offenen Stirnseite),
**Kraftwerk mit Schornstein und Kohlenhof**. Als Tabellen oder als
`[[building]]`-Listen, je nachdem, was einfacher ist. `[[city_block]]` bekommt
den Schalter für die Fassadenfamilie und setzt gebogene Stücke an gekrümmten
Kanten. Bestehende Skizzenkarten müssen Bit für Bit gleich bleiben.

## 6. Stufen

**Stufe 1 – Modelle:** alle Bauten `Intact`, Backsteinfamilie und gebogenes
Stück; eine Ansichtskarte `city_landmarks` (etwa 1000 m × 800 m: Kai mit Ratsbau
und Uhrturm, Park mit Palast, Bahnhof, Kraftwerk, Riesenrad, dazwischen einige
Backsteinblöcke an einer Ringstraße); Bilder neben der Vorlage.

**Stufe 2 – Zustände und Regeln:** `Damaged` und `Ruin`, Abschnitt 3 bis 5;
Tests: Fall in jede der acht Richtungen, Trümmerband sperrt Fahrzeuge, Schaden
darunter, Turm auf Brücke, Durchgang durch die Halle, Besetzen, zweimal gleicher
Lauf ergibt gleichen Hash.

**Stufe 3 – Abschluss:** Kamera an Uhrturm und Schornstein (Regel aus 078 bzw.
135: oberer Teil wird in der Nahansicht weich ausgeblendet, Einheiten dahinter
bleiben sichtbar), Bildrate über `city_landmarks` in jeder Ansicht
(`docs/PERFORMANCE.md`), Gefechtsreihe als Bilder (Artillerie fällt den
Schornstein), Vorschaubilder für jedes neue Modell (`just thumbnails --only=…`),
`just units-web-sync`, `just catalog-doc`, `docs/ASSETS.md`, `docs/MAPS.md`,
`docs/ARCHITECTURE.md`, `docs/SOURCES.md`. `just check`, `just selftest`.

## 7. Nicht Teil dieses Prompts

- Die Stadtkarte (Prompt 138).
- Züge, Waggons und Lokomotiven in der Halle, Hochbahn und Viadukte.
- Glockenschlag als Spielregel (als Geräusch der Kulisse erlaubt, wenn einfach).
- Strom als Rohstoff; das Kraftwerk ist Kulisse und Stellung.
- Weitere Wahrzeichen (Kuppelkirche, Zugbrücke mit Türmen, Säule).

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| Frage | Entscheidung |
|---|---|
| Ids | `env_station_hall` gibt es seit Prompt 202 (kleine Halle, 25 m) und steht auf Karten: das neue Hallenstück heißt `env_station_shed`. Ratsbau `env_council_hall` (Mittelstück) und `env_council_hall_end` (Endstück mit Turm), Palast `env_city_palace` (Mittelstück) und `env_city_palace_wing`, Backsteinfamilie `env_block_brick`, `_b`, `_c`, `_corner`, `_wedge`, `_gate`; gebogene Stücke in beiden Familien und je als Außen- und Innenbogen (`env_block_city_curve`, `_curve_in`, `env_block_brick_curve`, `_curve_in`), weil die Zerstörung feste Variantennamen tauscht; dazu `env_railing_iron` (`Segment`, `Pier`) für den Vorplatz |
| Generatoren | Ratsbau, Palast, Kopfbau, Kraftwerk und Backsteinhäuser sind Blaupausen von `city_house` (rückwärtsverträglich erweitert: `ends`, Grundriss `curve`, `oriels`, `buttresses`, `portico`, `turrets`, `monitor`, `chimney_top`; die Häuser aus 134 bauen sich Bit für Bit gleich); Uhrturm, Schornstein, Riesenrad, Hallenstück und Gitter im neuen Modul `kit/city_landmarks.py`. Diese Häuser werden an Ort und Stelle gebaut (`center = "origin"`), der Katalogkasten ist die gebaute Ausdehnung, sonst stünden die beschädigten Varianten versetzt |
| Maße | Uhrturm 12 × 12 × 96 m (Bautyp Big Ben: 96 m, 12 m Seite), Zifferblätter 6,6 m bei 58–70 m; Ratsbau-Stücke 60 × 18 m, vier Geschosse (Traufe 18,8 m), Dach 55°, Endstück mit 11-m-Turm bis 51,6 m; Palast 50 + 2 × 30 = 110 m Front, drei Geschosse (15,8 m), Portikus 22 m breit mit sieben Säulen; Hallenstück 40 m, 63 m lichte Spannweite, 30 m hoch, Wände 12 m, fünf Rippen; Kopfbau 66 × 18 m mit Uhrturm bis 38,6 m; Kraftwerk 120 × 60 m, 27 m bis zur Brüstung, Oberlicht bis 31 m; Schornstein 95 m; Riesenrad 64,75 m hoch, Rad 61 m, 30 Wagen (Bautyp Wiener Riesenrad); Backsteinhäuser mit den Grundrissen der Kalksteinhäuser, ein Geschoss niedriger; Bogenstücke 22 m Straßenfront auf 120 m Radius. Quellen im Katalog und in `docs/SOURCES.md`, Längen und Tiefen Urteilswerte |
| Durchgang durch die Halle | Fahrzeuge und Infanterie: `Shape::Feet` trägt jetzt Füße beliebiger Größe an den Ecken eines beliebigen Kastens (`feet_width_mm`); das Hallenstück steht auf zwei Seitenwänden (Füße 40 × 2 m), 62 m frei dazwischen, 12 m hoch für Sicht und Geschosse. Getestet (Panzer und Trupp fahren durch drei Stücke) |
| Riesenrad in den Regeln | nur die vier Fundamente der Böcke sperren (Füße 3 m an den Ecken von 36 × 22 m), das Rad nicht in `vision.toml`; trifft wie Halle und Eisenturm auch, was unter ihm platzt (ab 7,5 cm). Darstellung: dreht sich in 130 s einmal (Randgeschwindigkeit etwa 0,75 m/s bei Zeitfaktor 2), die Wagen hängen aufrecht (je ein Knoten), steht für immer still, sobald es einen Trefferpunkt verliert |
| Glas und Speichen | Durchsicht über den Gitter-Shader aus 135: Flächen mit um 10 000 verschobenem U sind dunkles Eisen; dunkles feines Netz ist Verglasung (Scheiben decken zur Hälfte, gedithert; im Schattenpass nur die Sprossen). Speichen und Randträger des Rades als dunkles Gitter, Geländer als dunkler Arkadenfries. Kein neuer Shader, keine Textur |
| Fallregel | aus 135 übernommen, nur über die Tabelle: `[class.debris]` ohne `length_mm` = Länge aus der Objekthöhe (96 / 95 m), Breite das Doppelte des Grundrisses (24 / 20 m), Wirkungen wie beim Eisenturm (Fahrzeuge gesperrt, Infanterie 33 %, Deckung 40 %, Sicht bis 3 m, darunter Häuser und Bäume zerstört, Soldaten −70, Fahrzeuge −700). Fallrichtung auf acht Richtungen gerundet. Stumpf (unterstes Viertel) sperrt alle |
| Fluss und Brücke | Die Achse des Bands wird in 2-m-Schritten abgegangen: am ersten tiefen Wasser ohne Brücke endet das Band (liegt im Wasser, sperrt nichts); jedes Brückenstück, über das die Achse vorher läuft, fällt am Ende des Ticks wie gesprengt (mit allem darauf). Gilt auch für den Eisenturm (auf `iron_tower` ändert das keinen Test). Getestet |
| Trefferpunkte | Backsteinhäuser fünf Geschosse 7 500, vier 6 000, Torhaus 5 000; Bogenstücke Kalkstein 9 000 (wie die geraden); Palast-Seitenflügel 9 000, Ratsbau-Stücke, Palast-Mittelstück, Kopfbau 12 000; Kraftwerk 18 000 (das Doppelte eines Hauses); Hallenstück 4 000, Riesenrad 2 500 (beide auch durch Einschläge im Kasten ab 7,5 cm); Uhrturm und Schornstein 6 000 wie eine Kirche; Gitter 1 200 wie eine Mauer (schwere Panzer walzen es ab 18 t). Ruinen 25–35 % der Höhe, Halle 45 % (Wandstümpfe) |
| Besatzung | Backstein 30 / 24 / 18 (gerade 24 / 20 / 16 m), Eck-, Keil- und Bogenhäuser 24, Torhaus 15, Bogenstücke Kalkstein 30; Ratsbau-Stücke, Palast-Mittelstück, Kopfbau 48, Palastflügel 30, Kraftwerk 60. Nicht besetzbar: Uhrturm, Schornstein, Riesenrad, Hallenstück. Beobachter auf Türmen: offener Punkt (neue Regelart) |
| Kamera an Uhrturm und Schornstein | die Ausblendregel des Eisenturms in `env_tall.gdshader` (= `env.gdshader` mit `ENV_TALL`; der Körper des Umweltshaders liegt dafür in `env_body.gdshaderinc`): nur die Flächen dieser Türme bekommen sie (`world/tall_tower.gd`), alle anderen Gebäude behalten den Shader ohne `discard`. Werte für einen schlanken Turm: ausgeblendet, wenn die Achse 18–45 m von der Sichtlinie liegt, über 14 m weich, die untersten 12 m bleiben, unter 120 m Kamerahöhe nach der Sichtlinie, über 260 m knapp unter der Kamera |
| Gebogene Stücke im Generator | Schalter `curves = true` an `[[city_block]]` / `[[city_quarter]]` (Standard aus: bestehende Karten gleich): an Ecken mit 115°–245° Innenwinkel und mindestens 5° Knick `round(Knick / 10,5°)` Bogenstücke auf einem Bogen von 120 m Radius, symmetrisch zur Winkelhalbierenden; Außenbogen an konvexen, Innenbogen an konkaven Ecken; die Fronten enden, wo der Bogen endet. Gekrümmte Kanten zeichnet man mit einer Ecke etwa alle 20° (zwei Bogenstücke und ein gerades wechseln sich ab). `[[city_quarter]]` findet nur konvexe Blöcke, Innenbögen also nur mit `[[city_block]]` (offener Punkt) |
| Zusammenstellungen | eigene Tabellen statt `[[building]]`-Listen (eine Zeile je Bau): `[[council_hall]]` (Linie am Kai, Endstücke mit Turm an beiden Enden, Uhrturm hinter `to_m`), `[[city_palace]]` (Mittelpunkt der Front, Blickrichtung, gepflasterter Vorplatz mit Gitter, Torpfeilern und 12-m-Tor), `[[station]]` (Kopfbau, n Hallenstücke, vier Gleise als `[[rail]]` ohne Damm aus der offenen Stirnseite), `[[power_station]]` (Schornstein hinter einem Ende, Kohlenhof: dunkler Schlammboden, Abraumhalde `Old` als Kohlenhaufen, Verladerampe, Loren; kein neues Modell). Alle anderen Skizzenkarten Bit für Bit gleich (geprüft) |
| Steinfarben | neuer Schlüssel `stone` (`sand`, `pale`, `grey`) in `[surface]` für Quaderwerk (Stone kind 1): Uhrturm und Ratsbau Sandstein, Palast hell; im Shader als Zehner auf die Verbandsangabe gepackt, ohne Schlüssel unverändert |
| Ansichtskarte | `city_landmarks` 1 000 × 800 m: Fluss mit Kaimauern im Norden, Kaistraße mit Baumreihe, Ratsbau mit drei Stücken und Uhrturm am Kai, lange Steinbrücke, Riesenrad im Uferpark, Ringstraße (r = 190 m) mit vier Backsteinblöcken innen um einen Garten (Außenbögen) und fünf Blöcken außen (Innenbögen; zwei davon Kalkstein), Palast mit Vorplatz im Westpark, Bahnhof mit drei Hallenstücken und Gleisen im Osten, Kraftwerk mit Schornstein und Kohlenhof im Südosten |
| Golden Hash | ändert sich nur durch die gewachsenen Regeltabellen (und die Füße hashen Länge und Breite): Demo Seed 42 vorher/nachher, jede Einheit an derselben Stelle mit denselben Trefferpunkten (`0x112c…b86e` → `0xf67c…46c7`); `economy_golden_hash` `0xbb81…7912` → `0x1d4f…e7f9` |
| Bilder | Stufe 1: Vorschaublätter aller 21 Modelle neben der Vorlage (`build/landmarks/models/`), Karte `just city-landmarks-shots` (`build/city_landmarks/stage1/`, `compare_*.png`); Stufe 3: Kamera am Uhrturm in jeder Zoomstufe (`build/landmarks/clock-tower-shots/`), Gefechtsreihe `just chimney-fight` (Batterie fällt den Schornstein, `build/landmarks/chimney-fight/`), Endstand der Karte `build/city_landmarks/final/` |

## Ergebnis (29.11.2026)

- 21 Modelle (Blaupausen, Katalog mit Bautyp-Quellen, Vorschaubilder, Einheitenseite), Generator-Erweiterungen in `kit/city.py`, neues Modul `kit/city_landmarks.py`; Shader: `env_tall.gdshader` (Kamera-Ausblendung der Türme), Steinfarben, dunkles Gitter und Verglasung.
- Regeln: Füße beliebiger Größe (Halle durchfahrbar, Riesenrad nur Böcke), Fallregel für Uhrturm und Schornstein mit Bandlänge aus der Höhe, Band endet am Fluss, Brücke darunter fällt; Golden Hash `0xf67c…46c7`, Wirtschaft `0x1d4f…e7f9`.
- Skizzen: `family = "brick"`, `curves = true`, `[[council_hall]]`, `[[city_palace]]`, `[[station]]`, `[[power_station]]`; Karte `city_landmarks`; alle anderen Skizzenkarten Bit für Bit gleich.
- Tests: `crates/sim/tests/city_landmarks.rs` (Fall in acht Richtungen und Bandlänge, Uhrturm, Schaden darunter und gleicher Hash, Band in den Fluss, Band auf die Brücke, Durchfahrt durch die Halle, Riesenrad, Besetzen des Ratsbaus), `city_landmarks_has_its_landmarks`, Karte im Zweimal-Test. `just check`, `just selftest` grün.
- Bildrate (hoch): über der Stadt 89–97 FPS, am Uhrturm 97–120, am Schornstein 108–120 (`docs/PERFORMANCE.md`).
- Bilder: `build/landmarks/models/` (Vorschaublätter), `build/city_landmarks/stage1/` und `final/` (`compare_*.png`), `build/landmarks/clock-tower-shots/` (Kamera in jeder Zoomstufe), `build/landmarks/chimney-fight/` (Batterie fällt den Schornstein).
- Offen: Beobachter auf Türmen (neue Regelart); Boote im Trümmerband; Innenbögen nur mit `[[city_block]]` (`[[city_quarter]]` findet konvexe Blöcke); die Einheitenseite zeichnet dunkles Gitter und Verglasung hellbraun; Kastenform der Bogenstücke ragt am Innenbogen bis 0,5 m auf den Gehweg.
