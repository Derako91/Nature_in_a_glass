# Auslegerboot am Ufer – Gestaltungsentwurf

Auftrag: `docs/gestaltung.md` 16.13 / 16.3, Punkt 0d. Basis: Claudes Branch
`claude/vibrant-meitner-8r0hoc`, Commit `3d32825` (v0.23.0; noch nicht auf main).

## Bildpaket

- `assets/nature/objects/boat_outrigger_beached_f0.png`: RGBA, 240 × 128.
- `boat_outrigger_beached_f0@fern.png`: 60 × 32, flächengemittelte kleinere Stufe.
- Weltmaß 30 × 16; Anker 120/112 bzw. 30/28. Beide Stufen deckungsgleich.
- Ein leerer Einbaum mit einem seitlichen Schwimmer und genau zwei angebundenen
  Querhölzern. Keine Insassen, Wasserfläche oder fest eingebrannte Alterung.
- Der vorhandene Renderer findet die Dateien im bereits eingebetteten Ordner
  `objects`. Keine Änderung an Kern, Renderer, Version oder Build.
- `proof.png`: synthetische Prüfung auf drei Untergründen, 100/80/60 % Helligkeit.
  Das ist ausdrücklich keine Spielaufnahme und keine visuelle Abnahme.

## Erzeugung und Wiederholbarkeit

Quelle `source.png`: eingebautes ImageGen, transparent, 06.12.2026.
Prompt: `prompt.txt`. Export: `python tools/nature/export_outrigger.py` (Pillow).
Nur Zuschneiden transparenter Ränder, proportionale Größenanpassung und Einsetzen
auf eine transparente Leinwand. Die kleinere Stufe ist noch keine eigens
vereinfachte Fernzeichnung; Sichtprüfung bei Zoom 4/8 bleibt erforderlich.

## Offene technische Grenze

`Thing::BigBoat` sucht nur einen festen Bildnamen und zeichnet ein ungedrehtes
Rechteck. Es wertet dort keine Ufernachbarn aus. Der Schwimmer liegt im Bild auf
der hinteren/linken Seite. **Immer zur Wasserseite** lässt sich mit diesem einen
Bild nicht garantieren. Claude muss dafür Richtungswahl und gegebenenfalls weitere
Bildnamen vereinbaren; simples Spiegeln würde die Beleuchtung ebenfalls spiegeln.

## Prüfung und Übergabe

Exportprüfungen: RGBA, transparente Außenränder, Größen und proportionale Anker.
Wiederholbarer Export per Hashvergleich. `git diff --check`.
Rust fmt/clippy/tests wurden versucht, können hier aber nicht laufen, weil Cargo
nicht installiert ist. Spielprüfung deshalb offen. Nicht als releasebereit melden.

Claude: v0.23.0 zuerst übernehmen, dann diesen Draft prüfen; Boot in Seed 2024,
Jahr 51, Feld 73/36 bei Zoom 4/8/32 ansehen, Anker und Alterung prüfen und die
Wasserseiten-Ausrichtung klären. Meerbild bleibt ausdrücklich außerhalb dieses Pakets.
