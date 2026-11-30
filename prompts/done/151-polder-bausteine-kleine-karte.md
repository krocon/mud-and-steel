# Prompt 151 – Polderland: Kanäle, Deiche, Schleusen, Windmühlen und die kleine Polderkarte (vier Spieler)

> In einer frischen Session im Repo-Ordner ausführen. Lies zuerst `CLAUDE.md`, dann
> `prompts/done/088-karten-nach-bildvorlagen.md` ganz, in `docs/MAPS.md` „Maps from
> picture sketches (prompt 088)“ ganz (besonders `[[river]]`, `[[crossing]]`,
> `[[causeway]]`, `[[shoal]]`, `[[lake]]`, `[[field]]`, `[[patchwork]]`,
> `[[farm]]`, `[[village]]`, `[[town]]`, `[[road]]`) und **„Bridges“**
> (Brückenarten, Lastgrenze, Verengen des Wassers an Brücken); in
> `docs/ARCHITECTURE.md` die Wegfindung (Decks, **Lastgrenze**: schwerere
> Fahrzeuge kommen nicht über eine Brücke), die **Pioniere** (Brücken sprengen
> und wiederherstellen), den **Brückenleger** (gelegte Brücke, Aufnehmen),
> Sicht (Sichtlinie über Deckung) und „Destruction“ (Brücken sind bisher in
> keiner Klasse, also durch Beschuss nicht zu zerstören); `data/destruction.toml`,
> `data/objects.toml`, `data/terrain.toml`, `data/scale.toml` (`[range]`),
> `docs/SOURCES.md`, `docs/ASSETS.md` (Gebäude, Brücken, Budgets),
> `crates/cli/src/gen_sketch.rs`, `docs/AI.md`, `docs/PERFORMANCE.md`. Ist Prompt
> 115 (lange Brücken, Teile einzeln sprengbar) erledigt, auch dessen Ergebnis.
>
> **Vorlage** (nicht im Repo, `docs/.vorlagen/` ist ignoriert, nur lesen):
> `docs/.vorlagen/polder/polder.webp`. Genau ansehen. Ein mit KI erzeugtes Blatt
> mit **drei Varianten** einer holländischen Polderlandschaft (groß 12 Spieler,
> mittel 8, klein 4) und einer Legende. Dieser Prompt baut die Bausteine und die
> **kleine** Karte (rechts unten im Blatt); die mittlere und die große baut
> Prompt 152. Die Maßstabsbalken werden ignoriert, es gelten die Größen des
> Nutzers.
>
> **Vorgaben des Nutzers:** Klein – 1 × 1 km, 4 Spieler, schnelle Gefechte mit
> wenigen, hart umkämpften Übergängen. Wichtige Elemente: **Deiche** als erhöhte
> Verteidigungsstellungen, **Brücken** als strategische Engpässe, **Schleusen
> und Wehre** als besondere Kontrollpunkte, **Windmühlen und Bauernhöfe** als
> Orientierungspunkte, **große offene Felder** für Panzerverbände, **Kanäle** als
> natürliche Hindernisse und Flankenschutz. „Besonders interessant wäre eine
> Mechanik, bei der zerstörte Brücken den Vormarsch ganzer Panzerverbände
> unterbrechen.“
>
> **Dieser Prompt läuft in vier Stufen.** Nach jeder Stufe Bilder aus dem Spiel
> neben der Vorlage zeigen und ohne Halt weiterarbeiten.

## 1. Ziel

Das Polderland als Baukasten für Karten, und daraus die erste Karte
`polder_small` (im Spiel „Polder (klein)“ / „Polder (small)“): flaches Land
unter dem Wasserspiegel, von **Kanälen** zerschnitten, die kein Fahrzeug quert,
von **Deichen** gesäumt, über die man hinwegsieht, mit einem Städtchen auf einer
Insel in der Mitte. Wer die Brücken hält, hält die Karte.

## 2. Bausteine im Skizzen-Generator

In `docs/MAPS.md` beschreiben; bestehende Skizzenkarten bleiben Bit für Bit
gleich.

- **`[[canal]]`:** Wasserlauf mit gleichbleibender Breite (Hauptkanal 30–45 m,
  Nebenkanal 15–20 m), gerade Strecken mit weichen Knicken, **tiefes Wasser von
  Ufer zu Ufer** (für Fahrzeuge und Infanterie gesperrt), steile befestigte
  Ufer, kein Strand. Schalter: Deiche an einer oder beiden Seiten, Treidelweg,
  Baumreihe, Schilf. Reicht `[[river]]` mit festen Werten, es dafür verwenden.
- **`[[dike]]`:** Erdwall entlang einer Linie: Höhe 3–5 m über dem Polder,
  Krone 5–8 m breit, Böschungen etwa 1 : 3, auf der Krone wahlweise ein Weg
  (`track`) oder eine Straße. Aus dem Höhenraster gebaut, kein Objekt. **Für
  alle Fahrzeuge befahrbar** (Krone längs, Böschung quer langsam; Steigung
  prüfen), Infanterie ohnehin. Wirkung allein aus den vorhandenen Regeln: Von
  der Krone sieht und schießt man über Hecken, Getreide und niedrige Deckung im
  flachen Land; wer **hinter** dem Deich steht, ist von der anderen Seite nicht
  zu sehen; wer **auf** der Krone fährt, steht frei. Das in Stufe 4 mit
  Sichtbildern belegen. (Die Regel „weiter sehen nach unten“ greift erst ab
  20 m Höhenunterschied und spielt hier keine Rolle.)
- **`[[polder]]`:** Feldflur als Polygon: lange schmale Streifen (30–60 m ×
  200–400 m) im Wechsel von Wiese, Getreide, Rüben, Brache (wie
  `[[patchwork]]`), dazwischen **Wassergräben** von 2–4 m (flaches Wasser: für
  alle passierbar, bremst; Infanterie darin gedeckt, wenn es dafür schon eine
  Regel gibt), Viehzäune, einzelne Kopfweiden. Offen, eben, **0,5–1,5 m unter
  dem Kanalspiegel** (das ist ein Polder). Kein Wald.
- **Schilf und Sumpf:** nasse Ecken mit Schilf (Sichtdeckung für Infanterie,
  für Fahrzeuge sehr langsam oder gesperrt), aus vorhandenem Gelände.

## 3. Bauten (zerstörbar)

Bautypen, keine bestimmten Gebäude; Maße mit Quelle nach `docs/SOURCES.md`,
nichts aus anderen Spielen. Je Bau `Intact`, `Damaged`, `Ruin` wie die
vorhandenen Häuser, Vorschaubild (`just thumbnails --only=…`),
`just units-web-sync`, `just catalog-doc`.

- **Windmühle** `env_windmill`: Holländermühle (achteckiger Turm mit drehbarer
  Kappe und Galerie), um 20–25 m bis zur Kappe, Flügelkreuz um 24 m; Flügel
  drehen langsam (nur Darstellung), stehen nach dem ersten Schaden still.
  Landmarke, von weitem zu sehen; besetzbar mit einem Trupp. Dazu eine kleine
  **Poldermühle** als Variante.
- **Polderhof** `env_farm_polder`: großes Bauernhaus mit tief gezogenem Reet-
  oder Ziegeldach (Wohnteil und Stall unter einem Dach), dazu vorhandene
  Scheunen und Schober für `[[farm]]`.
- **Giebelhaus** `env_house_gable` und Eckhaus: schmales Backsteinhaus mit
  Treppen- oder Glockengiebel zur Straße, drei bis vier Geschosse, in Zeilen
  aufreihbar, zwei bis drei Varianten; für das Städtchen. Kirche: die
  vorhandene, mit Backsteinfarbe, falls das Material es hergibt.
- **Schleuse** `env_lock` und **Wehr** `env_weir`: gemauerte Kammer mit
  Holztoren bzw. ein Wehr mit Schützen und Steg; dazu ein **Schöpfwerk**
  `env_pump_house` (Backsteinbau mit Schornstein). Im Spiel sind Schleuse und
  Wehr **Brücken eigener Art** (Abschnitt 4).
- **Klappbrücke** als Bild für die vorhandene Holz- bzw. Steinbrücke über
  Nebenkanäle (weiße Balken mit Gegengewicht, **fest geschlossen**, keine
  bewegliche Brücke als Regel), wenn der Baukasten das mit wenig Aufwand
  hergibt; sonst die vorhandenen Brücken.

Regeleinträge in `data/objects.toml` und `data/destruction.toml` nach dem Muster
der Häuser (Windmühle etwa wie ein Holzhaus mit Steinsockel, brennbar;
Giebelhaus wie das Stadthaus; Polderhof wie das Bauernhaus, Reet brennt
leicht). **Der Golden Hash ändert sich** (neue Einträge in den Regeltabellen);
gewollter Regelzuwachs: Ursache prüfen, Hash neu setzen, im Commit nennen.
Vergleichslauf auf einer Karte ohne die neuen Bauten zeigt gleiche Ergebnisse
wie vorher.

## 4. Brücken als Engpässe

Vieles gibt es schon: Kanäle sperren, Brücken haben eine **Lastgrenze**,
**Pioniere sprengen und reparieren** sie, **Brückenleger** legen eine eigene.
Zuerst mit Tests festhalten, was heute passiert, wenn eine Brücke vor einer
Kolonne gesprengt wird, und dann nur ergänzen, was fehlt:

- **Was geprüft und gezeigt wird** (Testkarte `canal_test`, etwa 800 m × 500 m:
  ein Hauptkanal, zwei Brücken 400 m auseinander, eine Schleuse):
  - Eine Kolonne von zwölf Panzern ist unterwegs über Brücke A; A wird
    gesprengt, bevor die Spitze sie erreicht: Die Einheiten planen neu (über B)
    oder halten an, wenn es keinen Weg mehr gibt, ohne sich zu verkeilen und
    ohne ins Wasser zu fahren. Der Spieler erfährt es (Meldung „Weg
    unterbrochen“ bzw. das vorhandene Zeichen für unerreichbare Ziele).
  - Fahrzeuge, die **auf** der Brücke stehen, wenn sie fällt: nach der
    vorhandenen Regel (lesen und nennen); fehlt eine, sind sie verloren.
  - Reparieren durch Pioniere unter Feuer, Dauer und Preis; Brückenleger legt
    über einen Nebenkanal, nicht über den Hauptkanal (Spannweite).
  - Lastgrenze: Schwere Panzer müssen über die Steinbrücke, leichte Fahrzeuge
    kommen auch über Holzbrücke und Schleuse.
- **Schleuse und Wehr als Übergang:** schmal (einspurig), niedrige Lastgrenze
  (Richtwert: Infanterie und Fahrzeuge bis etwa 10 t), nicht zu sprengen wie
  eine Brücke, sondern massiv (viele Trefferpunkte bzw. gar nicht; einfachste
  Lösung wählen). Sie sind der Notweg, wenn die Brücken gefallen sind, und
  deshalb ein Ziel.
- **Brücken unter schwerem Feuer** (Vorschlag, vorläufig entscheiden): Bisher
  zerstört nur der Pionier eine Brücke. Für diese Karten wäre es reizvoll, wenn
  auch **Bomben und sehr schwere Geschosse** (ab etwa 15 cm, mit vielen
  Treffern) eine Brücke zum Einsturz bringen. Hat 115 das schon geregelt, es
  übernehmen. Sonst: als eigene Klasse in `data/destruction.toml` mit sehr
  vielen Trefferpunkten einführen, **nur wenn** es ohne neue Regelart geht; das
  ändert das Spiel auf allen Karten mit Brücken (Golden Hash, KI-Turnier vorher
  und nachher auf `river_town`), also im Commit benennen und in den
  Entscheidungen begründen. Wirkt es zu stark oder zu aufwendig, weglassen und
  als offenen Punkt notieren.
- **KI:** Die KI sprengt und repariert heute nicht (prüfen). Das bleibt so; im
  Turnier wird beobachtet, wie sie mit gefallenen Brücken umgeht.

## 5. Die kleine Karte `polder_small`

- **1,0 km × 1,0 km**, Biom `forest`, Wetter klar, **spiegelsymmetrisch** an der
  Nord-Süd-Achse (West gegen Ost), (x, y) → (−x, y). **2 gegen 2**, auch 1 gegen
  1. Richtwerte in Metern (x nach Osten, y nach Süden, Mitte 0/0).
- **Städtchen auf der Insel** in der Mitte: runde Insel von etwa 320 m
  Durchmesser, Kirche auf dem Platz bei (0, 0), zwanzig bis dreißig Giebelhäuser
  in Zeilen an einer Ringgasse und zwei Quergassen, Kai ringsum.
- **Ringkanal** um die Insel, 30 m breit, und der **Hauptkanal** auf der Achse:
  vom Nordrand (0, −500) zum Ring und vom Ring zum Südrand (0, 500). Damit ist
  die Karte in **Westland, Ostland und Insel** geteilt.
- **Vier Übergänge, mehr nicht:**
  - **Westbrücke** (−175, 0) und **Ostbrücke** (175, 0) vom Land auf die Insel
    (Steinbrücken, für alle Fahrzeuge; Kanal dort auf die Brückenlänge verengt);
  - **Nordschleuse** (0, −330) und **Südwehr** (0, 330) über den Hauptkanal,
    direkt von West nach Ost: schmal, niedrige Lastgrenze.
  Schwere Panzer kommen also nur **durch das Städtchen**; leichte Kräfte und
  Infanterie können über Schleuse und Wehr flankieren.
- **Deiche** auf beiden Ufern des Hauptkanals und außen am Ringkanal, mit Weg
  auf der Krone; im Westland ein **Querdeich** von (−480, −60) nach (−210, −60)
  als vorbereitete Linie vor der Westbrücke.
- **Polder** (`[[polder]]`): der ganze Rest, im Norden und Süden je Seite ein
  großes offenes Feld; ein **Polderhof** bei (−330, −250), eine **Windmühle**
  bei (−300, 220), ein Schilfstück in der Ecke bei (−430, 430); gespiegelt.
- **Wege:** je Seite eine Straße vom Lager zur Brücke, Deichwege zu Schleuse
  und Wehr, Feldwege zu Hof und Mühle.
- **Starts** (so viel ebene freie Fläche wie bei den vorhandenen kleinen
  Karten): Team West Nordwest (−380, −380) und Südwest (−380, 360); Team Ost
  gespiegelt. Team 0 West (Spieler 0, 2), Team 1 Ost (1, 3).
- **Versorgungspunkte** (fünf): Kirchplatz (0, 0), umkämpft; Nordschleuse
  (0, −330) und Südwehr (0, 330), umkämpft; Windmühle (−300, 220) und
  gespiegelt.

## 6. Stufen

**Stufe 1 – Bausteine:** Abschnitt 2 und die Testkarte `canal_test`; Bilder
(Deich im Schnitt, Kanal, Polderflur).

**Stufe 2 – Bauten:** Abschnitt 3.

**Stufe 3 – Brücken:** Abschnitt 4 mit Tests und, falls entschieden, der Regel
für schweres Feuer.

**Stufe 4 – Karte, Prüfen, Abschluss:**

- `data/map_sketches/polder_small.toml`, erzeugt mit
  `just gen-sketch polder_small`; `just map-check`, `just map-reach` (alles Land
  für Fahrzeuge erreichbar; mit beiden Brücken gesprengt bleibt jedes Ziel für
  Infanterie und leichte Fahrzeuge über Schleuse und Wehr erreichbar).
- **Symmetrietest**; **Sichtbilder** von der Deichkrone, vom Polder hinter dem
  Deich, vom Kirchturmplatz, von einer Brücke; **Reichweitentabelle** (indirekt
  1/8) in `docs/MAPS.md`.
- **Brückenprobe im Spiel:** Lauf, in dem eine Brücke vor einem Panzerverband
  fällt; Bilder vorher und nachher.
- **Bildrate und Wegsuche** in jeder Ansicht (`docs/PERFORMANCE.md`).
- **KI-Turnier** 2 gegen 2 und 1 gegen 1, Ergebnis in `docs/AI.md`: Staut sich
  die KI an den Brücken, nutzt sie Schleuse und Wehr, endet es im Stillstand,
  wie lange dauert eine Partie? Probleme als offene Punkte; die KI nicht
  umbauen.
- Menüname und Übersetzung, Eintrag in der Tabelle der Skizzenkarten, Test wie
  bei den anderen Skizzenkarten (zweimal erzeugt, gleiche Dateien),
  `docs/ARCHITECTURE.md`, `docs/ASSETS.md`, `docs/SOURCES.md`. `just check`,
  `just selftest`.

## 7. Nicht Teil dieses Prompts

- Die mittlere und die große Polderkarte (Prompt 152).
- **Fluten von Poldern** über Schleusen und Deichbrüche (wäre eine neue Regel
  mit veränderlichem Gelände; lohnender eigener Prompt, hier nur als Idee
  festhalten).
- Bewegliche Brücken (Klapp- und Drehbrücken als Regel), Boote und Kähne auf
  den Kanälen (Prompt 119), Pontonbrücken der Pioniere.
- KI, die Brücken sprengt oder repariert.

## Entscheidungen

Was die Session selbst entscheidet, hier als Tabelle (vorläufig), mit Begründung.

| # | Entscheidung | Begründung |
|---|---|---|
| 1 | `[[canal]]` als eigener Baustein (`gen_sketch/polder.rs`), nicht `[[river]]` mit festen Werten | `[[river]]` schneidet Ufer und Wasser immer unter das Land; ein Polderkanal liegt mit seinem Wasser 1 m **über** dem Polder zwischen Deichen. Der Kanal: tiefes Wasser von Wand zu Wand, Bett an der Wand 0,82 m unter dem Spiegel (so legt die Darstellung, die den Spiegel aus den Ufern ableitet, das Wasser auf `level_m`), 2,6 m in der Mitte, Berme 0,6 m über dem Wasser. |
| 2 | Deichflanken 1 : 3, an kreuzenden Wegen 12 % (Rampe) | Ohne Rampe fahren Straßen mit 33 % über den Deich (ein Drittel der Geschwindigkeit). Kreuzende Wege sind die Straßen und Wege der Skizze und die Zufahrten der Übergänge; Wege auf der Krone sind eigene Wege (`crest_way`) und machen keine Rampe. |
| 3 | Wo ein Übergang einen Kanal verengt, bleiben die Deiche auf ihrer Linie; das gewonnene Land liegt auf Bermenhöhe | Im ersten Entwurf rückte das ganze Deichprofil mit der Verengung nach innen, der Weg auf der Krone lag dann auf der Außenflanke. |
| 4 | Gräben der Polder als flaches Wasser (0,6 m Bett), keine Deckung für Infanterie darin | Es gibt keine Regel für Deckung in Wasser oder Gelände (offen). Flaches Wasser bremst alle auf 30 %, sperrt aber nichts. |
| 5 | Schilf und Sumpf aus vorhandenen Tabellen: hohes Gras, Schlamm und flaches Wasser in Flecken, Pfützen, lockere Birken | Kein neues Gelände (Vorgabe „aus vorhandenem Gelände“). Die Darstellung lässt Schilf an den Ufern des offenen Wassers wachsen; Sichtdeckung gibt es nur über die Waldzellen der Birken (für Schilf selbst gibt es keine Sichtregel, offen). Fahrzeuge kriechen durch Schlamm (40 %) und Wasser (30 %). |
| 6 | Giebelhaus in drei Entwürfen: drei Geschosse mit Treppengiebel, vier Geschosse mit Laden und Treppengiebel, drei Geschosse mit Halsgiebel (neuer Schalter `neck_gable` im `house`-Generator); Eckhaus eigenes Modell; kein Glockengiebel | Der Halsgiebel ist aus Kästen wie der Treppengiebel zu bauen; ein Glockengiebel bräuchte gekrümmte Umrisse. Der Giebel steht zur Straße (+Y), die Brandwände ±X haben keine Fenster, so stehen die Häuser in Zeilen (neuer Baustein `[[gable_row]]`). |
| 7 | Kirche des Städtchens: die vorhandene Backsteinkirche `env_church_brick` (Prompt 224) | Backstein gibt es schon als eigenes Modell; kein neues nötig. |
| 8 | Die Klappbrücke nicht gebaut | Für die kleine Karte nicht nötig (Nebenkanäle gibt es dort nicht); die vorhandenen Holz- und Steinbrücken tragen. |
| 9 | Schleuse und Wehr als Brücken eigener Art mit neuem Deck-Schalter `massive`: Pioniere sprengen sie nicht, Beschuss, fallende Türme und die Missionsaktion `demolish` lassen sie stehen; einspurig (3,5 / 3 m), Lastgrenze 10 t | Die einfachste Lösung („gar nicht zerstörbar“); ein Schalter am Deck statt einer neuen Regelart; Decks ohne den Schalter hashen wie vorher. |
| 10 | Brücken unter schwerem Feuer: übernommen aus 115 (`[shelling]` in `data/crossings.toml`), Steinbögen (auch jedes Stück einer langen Steinbrücke) 45 000 und Holzbrücken 9 000 Trefferpunkte, beide erst ab 15 cm (neues Feld `min_caliber_mm_x10` je Art; Stahlbrücken weiter ab 10 cm) | Keine neue Regelart, nur zwei Einträge und ein Feld. 45 000 = etwa 20 Treffer 15 cm oder 18 Bomben SC 250 (sechs Hummel brauchten im Test 20 Treffer in 134 s); 10,5 cm richten nichts aus. Turnier auf `river_town` (Basisbau, je 20 Spiele normal und schwer, mit und ohne die Regel): gleiche Ergebnis-Hashes, keine Brücke wurde dort getroffen; die Regel verändert die KI-Spiele dort nicht. |
| 11 | Brückenleger: überspannt eine Wetering von 8 m (in `canal_test`), nicht den Nebenkanal (15–20 m) und nicht den Hauptkanal | Die Brückenleger des Katalogs legen 10,4–11 m, das sind etwa 8–9 m Wasser; ein Nebenkanal nach den Maßen des Prompts ist zu breit. |
| 12 | „Weg unterbrochen“ als Meldung der Darstellung: Fällt eine Brücke, prüft die Brücke (Rust-Seite) für jede eigene Einheit mit Ziel, ob der noch erreichbare Punkt mehr als 6 m vom Ziel liegt; eine Meldung je Brücke im Feed, außer Sicht mit Ping und Randpfeil | Die Simulation schickt solche Einheiten schon heute zum nächsten erreichbaren Punkt (Regel der Wegsuche); die Meldung braucht keine Regeländerung und keinen Hash. |
| 13 | Mit beiden Steinbrücken gesprengt ist die Insel für niemanden erreichbar; „jedes Ziel“ heißt hier jedes andere Ziel (beide Mühlen, Schleuse, Wehr) | Die Insel hat nur die zwei Brücken (Vorgabe: vier Übergänge, mehr nicht); Brückenleger überspannen den 30 m breiten Ringkanal nicht. Test `polder_small_ways`. |
| 14 | Versorgungspunkte leicht verschoben: Kirchplatz (1, 26) südlich der Hauptstraße neben der Kirche (1, −18); Windmühlen bei (−300, 206) mit dem Punkt daneben (−300, 232); Schleuse (1, −331) und Wehr (1, 329) auf den Achsen der Pfadzellen | Ein Versorgungspunkt hält 6 m frei und eben, die Kirche und die Mühle stünden sonst auf ihm; Brückenachsen liegen auf den Mittellinien der Pfadzellen (y = −331 / 329). |
| 15 | Zusätzlich je Seite eine Poldermühle am Fuß des Hauptkanaldeichs, ein Schöpfwerk, Kopfweiden an den Gräben, Baumreihen an den Deichfüßen und Alleen an den Lagerstraßen | Landmarken und Dichte wie in der Vorlage (sie zeigt Baumreihen, Mühlen und Höfe in dichter Folge); die Modelle gab es aus Stufe 2. |
| 16 | Die Insel als Polder ohne Felder auf 1,8 m (eine flache Warft), ringsum ein Kai: die Inselseite des Ringkanals hat keinen Deich | Die Vorlage zeigt das Städtchen auf einer Insel mit Kai; 1,8 m liegt über dem Kanalspiegel, also hochwasserfrei. |
| 17 | Windmühlenflügel drehen sich in 9 s einmal (Darstellung), stehen nach dem ersten Schaden still | Wie das Riesenrad (Prompt 137) als eigener Knoten; die Drehung soll aus der Spielkamera ruhig wirken. |
| 18 | Gräben halten 14 m Abstand vom Kartenrand; die Polder-Polygone reichen über Achse, Rand und einander hinaus | Die Umgebung jenseits des Randes (`map_surround.gd`) hielt Land neben Wasser am Rand für überflutet und zeichnete einen See um die Karte; an den Polygonrändern blendete das Polderniveau über 15 m in das natürliche Gelände (bis 3,6 m Buckel neben der Schleuse). |
| 19 | KI-Turnier im Kampfmodus, normal gegen normal, 1 gegen 1 und 2 gegen 2 mit je 20 Spielen je Fraktion (gleiche Fraktionen), Seiten abwechselnd, dazu zwei verfolgte Spiele | Wie 149 auf der kleinen Karte `height_steps`; die Ost-West-Lage wird berichtet, die Karte nicht dafür verbogen (Vorgabe des Nutzers). |

## Ergebnis (30.11.2026)

- **Bausteine** (`crates/mapgen/src/gen_sketch/polder.rs`, alle neuen Felder optional, die 39 bisherigen Skizzenkarten Bit für Bit gleich): `[[canal]]` (tiefes Wasser von Wand zu Wand, Spiegel `level_m` über dem Polder, Berme, Deiche an einer oder beiden Seiten mit Krone und Weg, Treidelweg, Baumreihe, Schilfstreifen; Übergänge verengen ihn, die Deiche bleiben auf ihrer Linie), `[[dike]]` (Wall aus dem Höhenraster, Krone 6 m, Flanken 1 : 3, an kreuzenden Wegen Rampen von 12 %), `[[polder]]` (Polderniveau, Streifen 28–60 × 180–400 m aus Wiese, Getreide, Rüben, Brache, Acker zwischen Wassergräben von 2–4 m, Kopfweiden, Viehzäune), `[[gable_row]]` (geschlossene Zeilen von Giebelhäusern), `[[crossing]] kind = "lock"` / `"weir"`; Schilfecken aus vorhandenen Tabellen. Testkarte **`canal_test`** (800 × 500 m: Hauptkanal mit zwei Steinbrücken 400 m auseinander und der Schleuse, Nebenkanal mit Wehr, Wetering 8 m, Polder, Querdeich, Hof, Schilfecke).
- **Bauten** (Modelle, Regeln, Vorschaubilder, Einheitenseite, `docs/UNIT_CATALOG.md`, Quellen): Windmühle `env_windmill` (Galerieholländer mit Backsteinsockel, Galerie, Reetkörper, Kappe, vier Gitterflügeln von 24 m, die sich im Spiel drehen und beim ersten Schaden stehen bleiben; Variante `Polder`: kleine Poldermühle), Polderhof `env_farm_polder` (Reet oder Ziegel), Giebelhaus `env_house_gable` (Treppengiebel, vierstöckig mit Laden, Halsgiebel), Eckhaus `env_house_gable_corner`, Schleuse `env_lock`, Wehr `env_weir`, Schöpfwerk `env_pump_house`, Kopfweide (`env_tree_deciduous` `Willow`). Golden Hash neu (gewollter Regelzuwachs, die Demo endet mit allen Einheiten an derselben Stelle; mit den alten Regeldateien gibt der neue Code den alten Hash): `0xfa7d_77f7_9e5f_a6bd` → `0x60c5_d63a_5970_0649`, Wirtschaft `0xfd1d_2767_479e_6687` → `0xbfeb_c528_69da_68bb`.
- **Brücken als Engpässe** (Tests auf `canal_test`, `gen_sketch/polder_tests.rs`): Eine Kolonne von zwölf Panzer IV vor der gesprengten Brücke A plant über Brücke B (400 m östlich; die Schleuse trägt nur 10 t) und kommt an, keiner steckt fest, keiner im Wasser; mit beiden Brücken gesprengt hält sie am Nordufer, ihr Ziel ist unerreichbar, und der Spieler liest „Weg unterbrochen – N Einheiten erreichen ihr Ziel nicht“ (neue Meldung, Darstellung). Was auf einer fallenden Brücke steht, fällt (vorhandene Regel aus 055: Fahrzeuge verloren, Trupps im Wasser, 10 % sofort verloren, schwimmen ans Ufer). Pioniere: Sprengen 30 s und 40 Munition, Reparatur 90 s und 40 Treibstoff, 80 Mannschaft (im Test 94 s mit dem Weg), die Arbeit pausiert unter Feuer nicht. Lastgrenze: Tiger und Panzer IV nur über die Steinbrücken, Panzer II C, Halbkettenfahrzeug, Lkw und Infanterie auch über Schleuse und Wehr. Schleuse und Wehr: neue Deckeigenschaft `massive` (nicht zu sprengen, nicht zu zerschießen). Brückenleger (10,4–11 m) überbrückt nur die Wetering. **Schweres Feuer**: Stein- und Holzbrücken fallen jetzt auch Granaten und Bomben ab 15 cm (45 000 / 9 000 Trefferpunkte; sechs Hummel brauchten 20 Treffer), 10,5 cm richtet nichts aus; auf `river_town` gleiche Turnierergebnisse vorher und nachher.
- **Karte** `polder_small` („Polder (klein)“ / „Polder (small)“), 1,0 × 1,0 km, Wald, klar, spiegelsymmetrisch West gegen Ost, 2 gegen 2 und 1 gegen 1: Inselstädtchen (Kirche auf dem Platz, 30 Giebelhäuser in Zeilen an Hauptstraße, Ringgasse und Nordgasse, 16 Dorfhäuser, Kai), Ringkanal 30 m, Hauptkanal 36 m auf der Achse, Deiche mit Wegen auf beiden Ufern und außen am Ring, Querdeich; genau vier Übergänge (West- und Ostbrücke, Nordschleuse, Südwehr); Polder mit Gräben, je Seite ein großes offenes Feld im Norden und Süden, Polderhof, Windmühle, Poldermühle, Schöpfwerk, Schilfecke; Lager mit Zelten; fünf Versorgungspunkte. `map-check` 0 Fehler; `map-reach`: 93,8 % für Fahrzeuge; Tests `polder_small_is_mirror_symmetric`, `polder_small_ways` (Schwere nur durch das Städtchen; beide Brücken gesprengt: Insel für niemanden, jedes andere Ziel für Infanterie und leichte Fahrzeuge über Schleuse und Wehr). Sicht: Deichkrone 14,4 ha, sieht über den anderen Deich in den Polder dahinter, nicht aber den Streifen direkt hinter dem fremden Deich; hinter dem Deich 8,7 ha nur die eigene Seite; im offenen Polder sieht man beide Kronen. Reichweitentabelle in `docs/MAPS.md`.
- **Leistung** (Mac mini M1, neben `height_steps` in derselben Sitzung, `docs/PERFORMANCE.md`): Ansichten hoch 21,8–27,5 FPS (height_steps 19,3–31,9), mittel 28,6–38,1; Wegsuche 3 300 Knoten je Anfrage; Stuck-Audit 1 von 272 Einheiten.
- **KI-Turnier** (`docs/AI.md`, normal gegen normal, 20 min, je 20 Spiele, gleiche Fraktionen, West / Ost / Zeitablauf): 1 gegen 1 39 / 36 / 5 (52 % West), 2 gegen 2 33 / 39 / 8 (46 % West); Partien im Mittel 5,4–9 Minuten. Die KI kämpft über die Steinbrücken im Städtchen, nutzt Schleuse und Wehr nie, staut sich nicht an den Brücken, kein Stillstand an den Kanälen; sie sprengt und repariert keine Brücken (unverändert).
- **Selbsttests und Prüfungen:** `just check` grün (924 Tests, Formatierung, Clippy, Geodaten-, Klang-, Übersetzungs- und GLB-Prüfung), `just selftest` bestanden (nur die bekannten Meldungen „Invalid polygon data“ aus `hud_icons.gd`, hier 34). Alle 41 Skizzenkarten wieder erzeugt: die 39 alten unverändert. Kolonne über Brücke B nach 210 s (Spielzeit), Reparatur 94 s, Brücke B nach 20 Treffern 15 cm in 134 s.
- **Bilder** (nicht im Repo; Vorlage neben Spiel): Stufe 1 `build/polder_small/stage1/compare_*.jpg` und `dike_section.png`, Stufe 2 `build/polder_small/stage2/*_forest.png` (Vorschaublätter) und `thumbnails.jpg`, Stufe 3 `build/polder_small/stage3/compare_*.jpg`, Stufe 4 `build/polder_small/stage4/compare_*.png`, `details.jpg`, `bridge_test.jpg`, `mill_turn.jpg`, Sicht `build/polder_small/stage4/sight/sight.png`, Messungen `build/polder_small/perf/`, Turnierlogs `build/polder_small/ai/`.
- **Offen:** Infanterie hat im Wasser und im Schilf keine Deckungs- oder Sichtregel (Schilfecke nur über Waldzellen der Birken); kein Glockengiebel, keine Klappbrücke; die KI nutzt Schleuse und Wehr nicht und kennt Brücken nicht als Ziel; im Wegsuche-Benchmark kreisen zwei von 200 Einzeleinheiten an der Rampe einer Allee über den Querdeich; einzelne Fraktionen streuen im Turnier (16–75 % West, Ost-Lage seit 136 nicht in die Karte gebogen); Bildrate nur auf dem M1 gemessen; aus der Ferne wirkt die Karte schematischer als die Vorlage (längere, gleichförmigere Feldstreifen, weniger Bäume und Häuser im Städtchen als im Bild); Fluten von Poldern als Regel (Idee für einen eigenen Prompt).

