# ADR 0013 – Inseln sind verschieden, wie auf der Erde

**Status:** angenommen (2026-12-22, Dennis: „es soll ja mal wie auf der echten Erde sein“), Schritte werden einzeln gebaut

## Kontext

Bis v0.24 sind alle Inseln gleich: Gärten wachsen überall gleich, und Rohstoffe gibt es keine. Fracht, Tausch und Handel (ADR 0012, Etappe 2 und 5) haben aber nur dann einen Sinn, wenn Orte Verschiedenes haben.

Auf der Erde hängt die Verteilung von zwei Dingen ab:

1. **Lebensraum:** Was wo gedeiht, folgt aus Klima, Boden und Wasser. Getreidegräser mögen offene, eher trockene Böden, Knollen feuchte Niederungen.
2. **Herkunft:** Viele Nutzpflanzen gab es ursprünglich nur in einem Gebiet, zum Beispiel Weizen und Gerste in Vorderasien, Kartoffel und Quinoa in den Anden und Reis in Ostasien. Dass sie heute anderswo wachsen, haben Menschen bewirkt, die Saatgut mitnahmen. Ebenso liegen Rohstoffe dort, wo die Geologie sie hingelegt hat: Feuerstein im Kalk, Ton an Flüssen und Seen, Erz im Gebirge.

## Entscheidung

1. **Nutzpflanzen (Schritt 1, v0.25):** Es gibt mehrere Nutzpflanzen mit eigenem Lebensraum: Knollen, Wildgetreide und Hülsenfrüchte. Welche davon auf einer Insel **wild vorkommen**, wird bei der Entstehung der Welt festgelegt. Das geschieht aus einem eigenen Zufallsstrom, so wie die Herkunftsgebiete auf der Erde. Auf der Startinsel wachsen immer Knollen wie bisher, vielleicht auch mehr. So wird das gewohnte Spiel nicht schwerer, und die Unterschiede zeigen sich vor allem auf den anderen Inseln. Wie gut ein Garten trägt, hängt davon ab, ob die Art zum Feld passt (Feuchte, Wärme).
2. **Saatgut wandert nur mit Menschen:** Pflanzen breiten sich nicht selbst übers Meer aus (ADR 0012, Punkt 5). Wer von einem Lager mit Gärten aufbricht oder zu Besuch fährt, nimmt Saatgut mit. Dann wächst die Art auch auf der neuen Insel. Jedes Frühjahr sät man die Art, die zum Feld am besten passt, und so setzen sich eingeführte Pflanzen von selbst durch, wo sie besser gedeihen.
3. **Rohstoffe (Schritt 2):** Feuerstein, Ton und später Erz liegen nach der Geologie des Geländes (Gestein, Hang, Flussufer), nicht gleichmäßig verteilt. Werkzeuge, die einen Rohstoff brauchen, entstehen nur dort, wo er erreichbar ist, oder mit mitgebrachtem Vorrat.
4. **Tausch (Schritt 3):** Bei Besuchen wird getauscht, was die eine Seite hat und die andere braucht, also Saatgut, Rohstoffe und Vorräte. Daraus kann später Handel werden.

## Konsequenzen

- Inseln bekommen ein Gesicht: Auf der einen gedeiht Getreide, auf der anderen gibt es Feuerstein. Wer verbunden ist, ist im Vorteil.
- Die Chronik erzählt von Einführungen („bringen Saatgut von Wildgetreide mit – das gab es auf X bisher nicht“).
- Neue Daten bleiben einfache Zahlen und Bits je Insel bzw. Lager, damit sie in der späteren zusammengefassten Rechnung (Etappe 3) weiter funktionieren.
- Gestaltung (Codex): Gärten brauchen später ein Bild je Pflanzenart, Rohstoffe ein Kennzeichen im Gelände.

## Nachtrag v0.26.0 (Schritt 2)

Feuerstein und Ton sind umgesetzt, Erz folgt mit den Metallzeiten. Je Insel entscheidet ein eigener Zufallsstrom (`rohstoffe`). Die Chance auf Feuerstein steigt mit der Höhe der Insel (Kalk der Hügel), Ton hat eine feste Chance. Auf der größten Insel gibt es beides.

Zu Rohstoffen, die es auf einer Insel nicht gibt, kommt ein **Vorrat**. Ihn bringt mit, wer übersetzt und das zugehörige Werkzeug kennt. Er reicht sechs Jahre, und jede weitere Überfahrt frischt ihn auf. Ohne Rohstoff wird das Werkzeug nicht erfunden und wirkt nicht (Beil: doppelte Holzlast; Gefäß: langsameres Verderben). Das Wissen geht dabei nicht verloren. So haben Besuche schon vor dem eigentlichen Tausch (Schritt 3) einen Nutzen, den man im Spiel sieht.

## Nachtrag v0.27.0 (Schritt 3)

Der Tausch ist umgesetzt. Ein Lager fährt mit der Tausch-Chance (0,006 je Tag statt 0,001) zu Besuch, wenn beim Nachbarn etwas zu holen ist:
- ein Rohstoff, den man daheim kennt, braucht und in einem Jahr nicht mehr hätte,
- eine Gartenpflanze, die daheim fehlt,
- Vorräte, wenn man selbst knapp ist (unter 20 Rationen) und drüben reichlich da ist (über 80).

Beim Hinweg geben die Gäste, beim Rückweg die Gastgeber. Es geht jeweils, was der anderen Seite fehlt, Vorräte bis zur Bootsladung. In die Chronik kommen nur der erste Tausch je Inselpaar und Fahrten, die etwas Neues bringen. Statistik: `People.trades`, `People.trade_routes`. Damit sind die drei Schritte dieses ADR umgesetzt. Erz folgt mit den Metallzeiten.

