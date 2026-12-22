# ADR 0012 – Von einer Insel zur Welt, von der Steinzeit bis heute

**Status:** angenommen als Richtung (2026-11-16), Etappen werden einzeln entschieden

## Kontext

Dennis' Fernziel: Eine ganze Welt, die sich von einer einzigen Insel aus besiedelt, und eine Entwicklung von der Steinzeit bis zum heutigen Tag – ohne Befehle des Beobachters (Prinzip 1), mit Ursachen und bleibenden Folgen (Prinzip 2), mit Wissen, das weitergegeben oder vergessen wird (Prinzip 6).

Stand v0.18: eine Insel (wählbar bis 128 × 128 Felder, etwa 14 km²), Menschen als Einzelne mit Bedürfnissen und Lebensgeschichte, Lager, Gärten, Dörfer, fünf erfundene Werkzeuge. Schon 150 Menschen kosten etwa eine Sekunde Rechenzeit je Spieljahr.

## Entscheidung (Richtung)

1. **Welt:** Festland mit vorgelagerten Inseln, nicht nur ein Archipel – Städte, Handel und Wanderung brauchen Platz. Die Welt wird aus Regionen zusammengesetzt; jede Region ist ein Gelände wie heute die Insel. Die erste Besiedlung beginnt weiterhin mit einem Boot auf einer Insel.
2. **Detailstufen der Simulation (wie bei den Bildern, ADR 0008):**
   - **Nah:** wo der Beobachter hinschaut – einzelne Menschen, Tiere, Lebensgeschichten (heutiger Stand).
   - **Fern:** Siedlungen werden als Ganzes gerechnet – Bevölkerung nach Alter, Vorräte, Felder, Können, Werkzeuge, Beziehungen zu Nachbarn. Natur je Region in groben Mittelwerten.
   - **Übergänge** ohne Bruch: Wird eine ferne Siedlung angeschaut, entstehen aus ihren Zahlen wieder Einzelne (mit erfundenen, aber stimmigen Lebensgeschichten ab diesem Moment); wird sie verlassen, werden die Einzelnen wieder zusammengefasst. Die Chronik bleibt durchgehend.
   - Determinismus bleibt: gleiche Welt und Eingriffe → gleiche Geschichte, unabhängig davon, wohin der Beobachter schaut (die ferne Rechnung darf vom Blick nicht abhängen; die nahe ist eine Verfeinerung, keine andere Geschichte).
3. **Fortschritt aus Wissen, kein Technologiebaum zum Abarbeiten:** Jede Erfindung hat Voraussetzungen im Tun und in der Umwelt (Ton für Gefäße, Erz für Metall, Überschuss für Spezialisten), wird weitergegeben, kann verloren gehen und anderswo unabhängig neu entstehen. Große Schwellen – Ackerbau, Viehhaltung, Metall, Schrift, Staat, Industrie – sind Folgen von Bevölkerungsdichte, Überschuss und Austausch, nicht von Zeit.
4. **Zeit:** Jahrtausende Spielzeit müssen in vertretbarer Zeit laufen. Deshalb: ferne Rechnung in groben Schritten (Monate statt Tage), Nutzung mehrerer Prozessorkerne für unabhängige Regionen.
5. **Ausbreitung übers Meer:** Küsten am Horizont werden Wissen; seetüchtigere Boote entstehen aus dem Einbaum; Aufbrüche zu anderen Inseln folgen denselben Gründen wie heute der Lageraufbruch (Enge, Holz, Wasser). Pflanzen und Tiere breiten sich nicht selbst übers Meer aus, Menschen können sie mitnehmen.

## Etappen (jede für sich spielbar)

1. **Archipel:** mehrere Inseln in einer Welt; Eingriffe je Insel.
2. **Küsten sehen, übers Meer fahren:** Wissen um ferne Küsten, seetüchtiges Boot, Überfahrten mit Gefahren.
3. **Ferne Siedlungen:** zusammengefasste Rechnung und Übergänge Nah ↔ Fern; mehrere Kerne.
4. **Festland:** größere, aus Regionen zusammengesetzte Welt.
5. **Große Schwellen:** Ackerbau als Lebensgrundlage, Viehhaltung, Metall, Austausch zwischen Siedlungen …

## Konsequenzen

- Bevor Etappe 3 steht, bleiben Inseln klein genug, dass alle Menschen einzeln gerechnet werden können (Grenze heute etwa 150–200 Menschen bei flüssiger Darstellung).
- Neue Systeme werden so gebaut, dass sie später auch in zusammengefasster Form rechenbar sind (Können, Werkzeuge, Rollen, Vorräte sind schon Zahlen – das hilft).
- Codex' Bildwelt braucht für ferne Siedlungen Überblicksbilder (Dorf, Stadt, Felder als Fläche) – Auftrag folgt mit Etappe 3.

## Nachtrag v0.19.0 – Etappe 1: Inselwelt

- `World::generate_shaped(seed, w, h, Shape::Archipelago)`: ein großer Inselkern (Größe 0,55–0,65) und weitere kleinere (0,2–0,38) mit Abstand, aus dem eigenen Zufallsstrom `archipel`; dieselbe Geländeformel wie die einzelne Insel, nur mit dem Abstand zum nächsten Kern.
- Inseln = zusammenhängendes Land (8 Nachbarn, wie Menschen und Tiere gehen) mit Namen aus dem Strom `inselnamen`, gespeichert in `World.islands`; Zuordnung je Feld abgeleitet (`island_at`). Spielstand-Format 17.
- Die Inselwelt hat 160 × 160 Felder: etwa eine halbe Sekunde Rechenzeit je Spieljahr ohne Menschen.

## Nachtrag v0.20.0 – Etappe 2, erster Schritt: Überfahrten

- Sicht: einmal je Welt eine Breitensuche übers Meer je großer Insel (≥ 40 Felder), bis 30 Felder; daraus Abstand und Landeplatz je Feld (`people::voyages::Sight`, nicht gespeichert).
- Wissen persönlich: `Person.seen` (Bits der Insel-Nummer). Gesehen wird nur vom Ufer, mit Einbaum-Wissen, bei Wind < 0,4.
- Aufbruch: Paar (Partner ≤ 3 Felder) + nahe Kinder, unter 40, gesund; Druck (Lager über Hüttenplatz, 90 Tage ohne Holz, Hunger bei leerem Vorrat) 1 %/Tag, sonst 0,2 %/Tag; mindestens 8 bleiben zurück. Kentern 0,1 % je Feld.
- Die Überfahrt ist ein Sprung am selben Tag; das Boot selbst wird (noch) nicht dargestellt. Kein Zufall wird verbraucht, solange es nur eine große Insel gibt – Einzelinsel-Läufe bleiben gleich.

## Nachtrag v0.23.0 – Etappe 2: Auslegerboote

- Neues Werkzeug `Tool::Outrigger` (Bit 32): Erfindung nur in der Inselwelt, mit Einbaum-Wissen, nach einer Sichtung, bei Bauen/Fischen an der Küste (0,1 %/Tag).
- Bau gehört dem Lager (`Camp.boat_project`, `boat_work`): mit mindestens drei freien Händen werden je Tag bis zu zwei Ladungen Holz oberhalb des Feuervorrats verbaut, bis 30. Das Boot (`People.big_boats`, `BigBoat { tile, built_hours, condition }`) liegt am Ufer, Reichweite zum Lager 8 Felder, Zerfall in 15 Jahren.
- Überfahrt mit Auslegerboot: bis 10 Plätze (weitere Paare aus dem Lager, mindestens 8 bleiben), Kenterrisiko × 0,25, bis 30 Tagesrationen Vorrat aus dem Lager, 4 Kaninchen auf eine Insel ohne Kaninchen. Das Boot liegt danach am Landeplatz.
- Rückkehr (Insel ≤ 4 Menschen, Hunger > 0,5) und Partnersuche über das Meer (Ledige 18–34 ohne freie Person des anderen Geschlechts auf der Insel).
- Weiterhin kein Zufall und kein Bootsbau, solange es nur eine große Insel gibt. Spielstand-Format 21.

## Nachtrag v0.24.0 – Etappe 2: Besuche

- Ein Lager mit Auslegerboot in Reichweite (8 Felder), in dem jemand Auslegerboote kennt, schickt mit 0,1 %/Tag zwei bis drei abkömmliche Erwachsene (18–45, gesund, nicht schwanger, keine Mutter eines Kindes unter 3) zu einem Lager mit mindestens zwei Mitgliedern auf einer gesehenen Insel in Sichtweite des Bootsufers. Im eigenen Lager bleiben mindestens drei.
- `Person.visit: Option<Visit>` (Heimatlager, Heimatinsel, Heimatufer, Gastlager, Gastinsel, Bootsufer drüben, Rückkehrtag, Werkzeuge vorher, Werkzeuge der Gastgeber vorher). Gäste gehören für die Dauer zum Gastlager (`camp`) und stehen beim Ankommen an dessen Platz; das Boot liegt am Landeplatz. Dauer 10–20 Tage.
- Abschauen zwischen Gast und Gastgeber 5 %/Tag statt 1 %. Heimkehr mit dem Boot (oder im Einbaum, wenn das Boot fort ist und jemand ihn kann); Kranke verschieben um drei Tage; wer drüben einen Partner hat, bleibt. Kenterrisiko wie bei Auslegerbooten.
- Chronik: erster Besuch (`People.visits`) und Heimkehr mit neuem Wissen. Weiterhin kein Zufall, solange es nur eine große Insel gibt. Spielstand-Format 22.
