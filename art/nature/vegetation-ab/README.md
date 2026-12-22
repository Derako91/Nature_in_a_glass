# Baum und Busch im Vergleich

![Bestand und Entwurf](vergleich.png)

Oben stehen die Hauptbilder in Originalauflösung (Zoom 32). Darunter
folgen die Fernbilder und eine mit Box-Filter halbierte Ansicht als
Größenprobe. Das Blatt simuliert weder den Renderer noch Kamerabewegungen.
Der bisherige Baum wechselt zwischen schmaler und rundlicher Krone.
Der Entwurf behält seine schmale Form, wirkt aber recht regelmäßig.

Die ImageGen-Quelle basiert auf tree_old_0_normal und shrub_0_normal.
Mit `bash vergleich.sh` (ImageMagick 6, DejaVu Sans) exportieren.
`python check.py` prüft Bildmaße und Alpha und vergleicht die Länge
der Kontur bei Alpha 128 vor und nach Gaußglättung (Sigma 1,5 px).
Ein kleineres Verhältnis bedeutet hier weniger kleinteilige Kanten.
Das ist kein Flimmertest. Keine Spielassets ersetzt.
