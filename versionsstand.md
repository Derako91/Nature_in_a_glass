# Versionsstand – Nature in a Glass

```yaml devhub-projekt
devhub: 1
projekt: nature-in-a-glass
titel: Nature in a Glass
auftrag: README.md
freigabe: dennis
```

Der bisherige Stand steht **unverändert** unter „Historie“. Offene Punkte von dort sind noch **nicht** in Pakete übertragen – das geschieht mit dem nächsten Arbeits-PR (eigenes Paket) oder per Planungs-PR von Dennis.

## Paket U – Umstellung auf Statuskopf

```yaml devhub-paket
id: U
titel: versionsstand.md auf DevHub-Statuskopf umstellen, PR-Prüfung einbinden
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: []
branch: plan/statuskopf
commit: c67bdcc80a3762a002d443aca983f6cab498d0e1
revier: [AGENTS.md, .gitattributes, CLAUDE.md]
pruefstufe: behauptet
tests: []
frage: null
aktualisiert: 2026-11-22T21:00Z
```

- **Problem:** Projekt war in der DevHub-Übersicht nicht sichtbar (Status nur als Freitext); PRs wurden nicht geprüft.
- **Funktioniert:** Statuskopf mit Projektblock und diesem Paket; bisheriger Inhalt unverändert als Historie; Regeln in AGENTS.md; `.gitattributes`. Keine automatische PR-Prüfung: öffentliches Repo, GitHub erlaubt keine Actions aus dem privaten Devhub (Lauf im PR schlug deshalb fehl, Workflow wieder entfernt). Geänderte Dateien: .gitattributes, AGENTS.md, CLAUDE.md, versionsstand.md. Kein Produktcode.
- **Geprüft:** Statuskopf mit dem DevHub-Validator und die PR-Prüfung lokal gegen diesen Branch (Cloud, 22.11.2026) – gültig. Die Prüfung im PR selbst läuft per GitHub Actions.
- **Offen:** Offene Punkte aus der Historie in Pakete übertragen (nächster Arbeits-PR oder Planungs-PR). Laufende PRs anderer Agenten brauchen beim nächsten Push ein eigenes Paket.
- **Nächster Schritt:** – (abgeschlossen)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** keine (Dokumentation).

### Verlauf U
| Datum | Änderung | Test |
| --- | --- | --- |
| 22.11.2026 | Umstellung auf Statuskopf (Claude), Commit `8a22ab3` | Validator + PR-Prüfung lokal: gültig |
| 22.11.2026 | Workflow entfernt (öffentliches Repo), Commit `c67bdcc` | Validator lokal: gültig |
| 22.11.2026 | Angenommen durch Merge PR #30 (`6c5fa82`), Dennis | – (Merge ist Annahme, kein Test) |

## Paket P1 – Boote auf Meerfeldern

```yaml devhub-paket
id: P1
titel: "Boote auf gemeinsam genutzten Meerfeldern nicht überlagern"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: []
branch: main
commit: 48828c1
revier: [crates/app/src/view.rs]
pruefstufe: behauptet
tests: []
frage: null
aktualisiert: 2026-12-06T18:00Z
```

- **Stand:** war beim Anlegen des Pakets schon erledigt: v0.22.1 (Commit `48828c1`, 17.11.2026) gibt jedem Einbaum auf einem Meerfeld einen festen Platz (Mitte, dann vorn rechts, hinten links …), beschrieben in `docs/gestaltung.md` 16.12.
- **Verantwortlich:** Claude · **Tests:** keine eigenen (Darstellung, im Spiel angesehen).

### Verlauf P1
| Datum | Änderung | Test |
| --- | --- | --- |
| 17.11.2026 | Feste Bootsplätze in v0.22.1, Commit `48828c1` | im Spiel angesehen |
| 06.12.2026 | Paket als erledigt nachgetragen (Claude) | – |

## Paket P2 – Auslegerboote

```yaml devhub-paket
id: P2
titel: "Auslegerboote: Bau mit viel Holz, mehrere Familien, Fracht, Rückkehr (v0.23.0)"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: []
branch: claude/vibrant-meitner-8r0hoc
commit: 4082d841c63487370284eb14a46decb6b0958e69
revier: [Cargo.toml, Cargo.lock, crates/core/src/people/voyages.rs, crates/core/src/people/tools.rs, crates/core/src/people/camps.rs, crates/core/src/people.rs, crates/core/src/events.rs, crates/core/src/sim.rs, crates/core/src/appearance.rs, crates/core/tests/people.rs, crates/core/tests/simulation.rs, crates/core/tests/zz_voyage.rs, crates/app/src/view.rs, crates/app/src/main.rs, docs/CHANGELOG.md, docs/ROADMAP.md, docs/gestaltung.md, decisions/0012-from-one-island-to-a-world.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo test --release --workspace -- --test-threads=2"
    datum: 2026-12-06
    umgebung: Cloud-Container (Linux)
    ergebnis: "alle Tests bestanden, darunter neu outrigger_is_built_and_used und no_outriggers_on_a_single_island; fmt und clippy -D warnings sauber"
    erfolgreich: true
  - befehl: "SEEDS=<1..7,2024> YEARS=100 cargo test --release -p nig-core --test zz_voyage -- --ignored --nocapture"
    datum: 2026-12-06
    umgebung: Cloud-Container (Linux)
    ergebnis: "Seed 2024: Auslegerboote gebaut, drei Inseln besiedelt, Partnerfahrten; Seed 5: zweite Insel; übrige Seeds ohne Überfahrt (Siedlung zu klein oder keine Sicht)"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-06T21:15Z
```

- **Problem:** In der Inselwelt gab es nur den Einbaum (ein Paar mit Kindern, kein Gepäck, kein Rückweg).
- **Funktioniert:** Neues Wissen „Auslegerboot“; Lager baut es mit 30 Ladungen Holz und mindestens drei freien Händen; bis 10 Leute, Vorräte und Kaninchen an Bord, sicherer; Rückkehr kleiner hungernder Siedlungen; Partner von drüben; Zerfall in 15 Jahren; Chronik-Meldungen; Platzhalterbild am Ufer (im Spiel angesehen, Seed 2024 Jahr 51, Feld 73,36). Einzelinsel unverändert (Referenz-Hash gleich). Spielstand-Format 21.
- **Offen:** Bild `boat_outrigger_beached_f0` für Codex (gestaltung 16.3 Punkt 0d, 16.13); Pflanzen als Fracht; Überfahrt dauert noch keine Zeit.
- **Nächster Schritt:** – (abgeschlossen; Bild für Codex steht in gestaltung 16.3 Punkt 0d)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf P2
| Datum | Änderung | Test |
| --- | --- | --- |
| 06.12.2026 | Auslegerboote gebaut (Claude), Commit `4082d84`, Übergabe an Dennis | Workspace-Tests, Proben 8 Seeds × 100 Jahre |
| 06.12.2026 | Angenommen durch Merge PR #32 (`33e522a`), Dennis | – (Merge ist Annahme, kein Test) |

## Paket AE – Musik-Ebenen (Werkzeug)

```yaml devhub-paket
id: AE
titel: "Werkzeug tools/audio: Musik-Ebenen für adaptive Musik mit dem Audio-Kern vorbereiten"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: []
branch: claude/audio-ebenen
commit: da377f16bdc356cf0cdda9f378b43093f37ffc8b
revier: ["tools/audio/**", docs/ADAPTIVE_MUSIK.md]
pruefstufe: getestet
tests:
  - art: automatisch
    befehl: "python -m unittest discover -s tools/audio/tests (audiokern aus Tonstudio-2.0 PR #2, 49e4732)"
    datum: 2026-11-22
    umgebung: "Cloud-Arbeitsumgebung Claude (DevHub-Sitzung), Python 3.13, ffmpeg – selbst ausgeführt, nicht aus der PR-Beschreibung übernommen"
    ergebnis: "2 Tests OK"
    erfolgreich: true
  - art: automatisch
    befehl: "python -m unittest discover -s tools/audio/tests (audiokern 0.2.0 von Tonstudio-2.0 main, nach Merge PR #2)"
    datum: 2026-11-23
    umgebung: "Cloud-Arbeitsumgebung Claude (Sitzung des Audio-Kerns), Python 3.13, ffmpeg – selbst ausgeführt"
    ergebnis: "2 Tests OK"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-06T21:30Z
```

- **Nachgetragen** am 22.11.2026 bei der Umstellung auf den Statuskopf: Der PR entstand vorher und hatte kein Paket. Code unverändert; der Standard-Branch wurde hineingemergt, damit `versionsstand.md` mit Statuskopf vorliegt. Die eine Zeile, die der PR in die alte `versionsstand.md` schrieb, steht jetzt hier.
- **Stand:** Entwurf abgeschlossen (23.11.2026), zur Übernahme an Dennis. Das Werkzeug ist vollständig für seinen Zweck; Abspielen im Spiel ist ein eigenes, späteres Paket.
- **Funktioniert:** `tools/audio/prepare_layers.py` macht Ebenen probengenau gleich lang, nahtlos schleifbar und auf Ziel-Lautheit; dazu `ebenen.json`. `crates/` und Savegame unverändert.
- **Abhängigkeit:** Audio-Kern 0.2.0 aus Tonstudio-2.0 (PR #2, am 23.11.2026 gemergt).
- **Offen:** Abspielen im Spiel, Musik-Director, Übergänge (siehe `docs/ADAPTIVE_MUSIK.md`).
- **Nächster Schritt:** – (abgeschlossen; Abspielen im Spiel ist ein eigenes, späteres Paket)
- **Verantwortlich:** Claude (Sitzung des Audio-Kerns) → Dennis.
- **Bisheriger Status-Nachtrag dieses PRs** (stand in der alten `versionsstand.md`, wörtlich):
  > | 22.11.2026 | Claude: Werkzeug `tools/audio/prepare_layers.py` – Musik-/Atmo-Ebenen mit dem Audio-Kern (Tonstudio 2.0) gleich lang, nahtlos, gleich laut. Branch `claude/audio-ebenen`. Spiel/Rust unverändert. | 2 Python-Tests (`tools/audio/tests`) grün, Linux, Audio-Kern 0.2.0. Rust nicht berührt, daher nicht neu gebaut. Abspielen im Spiel: nicht umgesetzt. |

### Verlauf AE
| Datum | Änderung | Test |
| --- | --- | --- |
| 22.11.2026 | Werkzeug als Entwurf (Claude), Commit `7480547` | laut PR: 2 Tests grün |
| 22.11.2026 | Paket nachgetragen, `main` hineingemergt (Claude, DevHub), Commit `53bd1b6` | selbst ausgeführt: 2 Tests OK |
| 23.11.2026 | `main` erneut hineingemergt (nach PR #31), Übergabe an Dennis (Claude), Commit `da377f1` | selbst ausgeführt: 2 Tests OK |
| 06.12.2026 | Angenommen durch Merge PR #29 (`552bb3b`), Dennis; Abschluss eingetragen von Claude (Sitzung Auslegerboote) auf Wunsch von Dennis | – (Merge ist Annahme, kein Test) |

## Paket GB2 – Boot-Nachtrag und Grafikbestand

```yaml devhub-paket
id: GB2
titel: Uferboot nach main führen und Grafikaufgaben mit dem Bestand abgleichen
agent: codex
zustand: erledigt
naechster: keiner
haengt_ab_von: [P2]
branch: codex/graphics-inventory
commit: d1e34bbb96558128f51018628494a41b6f67846e
revier: [docs/gestaltung.md, assets/nature/objects/boat_outrigger_beached_f0.png, assets/nature/objects/boat_outrigger_beached_f0@fern.png, assets/nature/objects/manifest.json, tools/nature/export_outrigger.py, art/nature/outrigger-beached/]
pruefstufe: getestet
tests:
  - art: automatisch
    befehl: "python tools/nature/export_outrigger.py"
    datum: 2026-12-06
    umgebung: Windows, Python mit Pillow
    ergebnis: "RGBA, Abmessungen, Transparenz und Bildränder geprüft; erneuter Export ohne Git-Diff der Assets"
    erfolgreich: true
  - art: automatisch
    befehl: "git diff --check"
    datum: 2026-12-06
    umgebung: Windows, Git
    ergebnis: "Keine Whitespace-Fehler"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-06T22:00Z
```

- **Problem:** PR #33 landete auf Claudes Branch nach dessen Merge nach `main`. Auf geprüftem `main` (`0b361a8`) fehlten die Bootdateien weiterhin. Die Grafikaufgabenliste bezeichnete bereits vorhandene Bilder und Integrationen als fehlend.
- **Funktioniert:** Identischer Boot-Arbeitsstand aus PR #33 nachgeführt (Commit `66b4f51`); Abschnitt 16.3 unterscheidet Bestand, offene Gestaltung und ausstehende Sichtprüfung. Keine Änderung an Simulation oder Renderer.
- **Geprüft:** Export erneut ausgeführt, erzeugte Dateien unverändert. Bestand und Bildsuche anhand von Assets, Build-Gruppen, `appearance.rs` und `view.rs` abgeglichen. Der Prüfbogen ist eine synthetische Darstellung, kein Spieltest.
- **Offen:** `cargo fmt --all -- --check`, `cargo clippy --release --all-targets -- -D warnings` und `cargo test --release --workspace` versucht, aber Cargo ist in dieser Umgebung nicht verfügbar. Spielansicht, Zoom 4/8/32, Uferposition und Alterung noch ungeprüft. Renderer richtet den Schwimmer noch nicht nach benachbartem Wasser aus.
- **Nächster Schritt:** Claude prüft Build und Spielansicht, übernimmt den Folge-PR nach `main` und stimmt die wasserabhängige Bootausrichtung als separates Paket ab. Dennis beurteilt die Gestaltung im Spiel.
- **Verantwortlich:** Codex → Claude; Branch und Arbeitscommit siehe Block.

### Verlauf GB2
| Datum | Änderung | Test |
| --- | --- | --- |
| 06.12.2026 | Boot-Nachtrag aus PR #33 und Bestandsabgleich in 16.3 | Export und Diff-Prüfung bestanden; Rust- und Spielprüfung offen |
| 06.12.2026 | Angenommen durch Merge PR #34 (`3f377ef`), Dennis. Claude: fmt/clippy/Workspace-Tests grün, Spielansicht Seed 2024 Jahr 51 Feld 73,36 bei Zoom 4/8/32 – Anker und Größe passen; Schwimmer zeigt hier zur Landseite → Paket P3 | Rust-Tests und Spielansicht (Claude, Cloud) |

## Paket P3 – Auslegerboot zum Wasser ausrichten

```yaml devhub-paket
id: P3
titel: "v0.23.1 veröffentlichen; Auslegerboot-Schwimmer zur Wasserseite ausrichten"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: [GB2]
branch: main
commit: 3098d44fd81164fc3d681e9d99daa5a1989b8ff2
revier: [Cargo.toml, Cargo.lock, docs/CHANGELOG.md, crates/app/src/view.rs, crates/core/src/appearance.rs, crates/core/tests/people.rs, docs/gestaltung.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo fmt --all --check; cargo clippy --release --all-targets -- -D warnings; cargo test --release --workspace -- --test-threads=2"
    datum: 2026-12-06
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün mit Codex' Bootbild auf main (3f377ef)"
    erfolgreich: true
  - befehl: "cargo test --release --workspace -- --test-threads=2 (neu: outrigger_image_faces_the_water); Bildvergleich compare -metric AE Seed 2024 Jahr 51 Feld 73,36 Zoom 8"
    datum: 2026-12-06
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün; ohne neue Fassung pixelgleich zum bisherigen Bild (AE 0)"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-17T21:10Z
```

- **Funktioniert:** v0.23.1 (Commit `784e438`) bringt Codex' Bild des Auslegerboots ins Spiel; im Spiel angesehen bei Zoom 4/8/32.
- **Funktioniert außerdem:** Das Spiel wählt das Bild nach der Lage des Meeres: Meer im Bild oben → `boat_outrigger_beached_f0`, Meer unten → `boat_outrigger_beached_front_f0` (Commit `3098d44`). Fehlt die zweite Fassung, bleibt das Grundbild (pixelgleich geprüft).
- **Offen:** Codex zeichnet `boat_outrigger_beached_front_f0` (Schwimmer vorn/rechts, gleiches Licht, Weltmaß 30, mit `@fern`) – Vorgabe in `docs/gestaltung.md` 16.13.
- **Nächster Schritt:** – (abgeschlossen: Codex' Fassung kam mit PR #35, im Spiel geprüft, v0.23.2)
- **Verantwortlich:** Claude → Codex · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf P3
| Datum | Änderung | Test |
| --- | --- | --- |
| 06.12.2026 | v0.23.1 veröffentlicht (Claude), Commit `784e438` | fmt/clippy/Workspace-Tests grün |
| 06.12.2026 | Bildwahl nach Wasserseite, Commit `3098d44`, Übergabe an Codex | Workspace-Tests grün, Bildvergleich AE 0 |
| 17.12.2026 | Zweite Fassung von Codex (PR #35) übernommen, v0.23.2 veröffentlicht, Commit `3e28d12` | Spielansicht Zoom 4/8/32, CI grün |

## Paket GB3 – Auslegerboot mit Schwimmer vorn rechts

```yaml devhub-paket
id: GB3
titel: "Auslegerboot mit Schwimmer vorn rechts"
agent: codex
zustand: erledigt
naechster: keiner
haengt_ab_von: ["P3"]
branch: codex/outrigger-front
commit: b4d984bab2cbeb4554c9b7a5e3c09a93777eadc9
revier: ["tools/nature/export_outrigger.py", "assets/nature/objects/manifest.json", "assets/nature/objects/boat_outrigger_beached_front_f0.png", "assets/nature/objects/boat_outrigger_beached_front_f0@fern.png", "art/nature/outrigger-beached/front.png", "art/nature/outrigger-beached/front-prompt.txt", "art/nature/outrigger-beached/front-proof.png"]
pruefstufe: getestet
tests:
  - art: automatisch
    befehl: "python tools/nature/export_outrigger.py"
    datum: 2026-12-17
    umgebung: Windows, Python
    ergebnis: "Bildprüfung und Wiederholungsexport bestanden. Anker identisch, Grundbild unverändert."
    erfolgreich: true
  - art: automatisch
    befehl: "rustc --edition 2024 crates/app/build.rs (Objektgruppe) und cargo test -p nig-core --test people outrigger_image_faces_the_water -- --exact"
    datum: 2026-12-17
    umgebung: "Linux, isolierter Rust-Container auf dem Heimserver, Kern separat gebaut"
    ergebnis: "Beide Ausrichtungen mit je zwei Bildstufen eingebettet. 1 Test zur Wasserseite bestanden."
    erfolgreich: true
frage: null
aktualisiert: 2026-12-17T21:10Z
```

- **Problem** – Für Ufer mit Meer im Vordergrund fehlte die zweite Ansicht.
- **Funktioniert** – Das Spiel kann jetzt die Frontansicht und ihre Fernstufe mit den bisherigen Ankern verwenden. Der gemeinsame Export erzeugt beide Ansichten.
- **Offen** – Vollständiger Release-Build und Sichtprüfung der neuen Ansicht im Spiel stehen aus.
- **Nächster Schritt** – Claude prüft Seed 2024, Jahr 51, Feld 73,36 bei Zoom 4/8/32 und die Alterung.
- **Verantwortlich** – Codex → Claude. Branch und Arbeitscommit siehe oben.
- **Tests** – Bildprüfung und Wiederholungsexport bestanden. Anker identisch, Grundbild unverändert.

### Verlauf GB3
| Datum | Änderung | Test |
| --- | --- | --- |
| 17.12.2026 | Auslegerboot mit Schwimmer vorn rechts (12624f8) | Bildprüfung und Wiederholungsexport bestanden. Anker identisch, Grundbild unverändert. |
| 17.12.2026 | Nach Prüfung der Zuständigkeit bleibt 16.3 bei P3. Frontfassung und Prüfblatt liegen in GB3. | Bilddateien unverändert |
| 17.12.2026 | Rust-Prüfung mit dem Buildskript und separatem Kern | Vier PNGs eingebettet, Test zur Uferseite bestanden |
| 17.12.2026 | Angenommen durch Merge PR #35 (`61a2f1d`, Squash, Claude nach Freigabe von Dennis vom 18.10.2026). Claude: Spielansicht Seed 2024 Jahr 51 Feld 73,36 bei Zoom 4/8/32 – Schwimmer zum Wasser, Licht und Größe passen; GitHub-Prüfungen Windows/Linux/macOS grün | Spielansicht und CI |

## Paket P4 – Besuche zwischen den Inseln

```yaml devhub-paket
id: P4
titel: "Besuche zwischen den Inseln: Wissen wandert (v0.24.0)"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: [P2]
branch: claude/vibrant-meitner-8r0hoc
commit: 3a5a1d2d1dcaf71c78792f444a3e4f3d710cb3d4
revier: [Cargo.toml, Cargo.lock, crates/core/src/people/voyages.rs, crates/core/src/people/tools.rs, crates/core/src/people.rs, crates/core/src/sim.rs, crates/core/tests/people.rs, crates/core/tests/simulation.rs, docs/CHANGELOG.md, docs/ROADMAP.md, decisions/0012-from-one-island-to-a-world.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo fmt --all; cargo clippy --release --all-targets -- -D warnings; cargo test --release --workspace -- --test-threads=2"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün, neu visitors_bring_knowledge_home; Einzelinsel-Referenzwert unverändert"
    erfolgreich: true
  - befehl: "SEEDS=2024 YEARS=100 cargo test --release -p nig-core --test zz_voyage -- --ignored --nocapture"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "erster Besuch nach Möweneiland; zwei Heimkehrten mit beigebrachtem Körbeflechten; Isa bleibt bei Rasko; 35 Menschen auf drei Inseln nach 100 Jahren"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-22T14:00Z
```

- **Problem:** Wissen kam bisher nur mit Leuten, die ganz umzogen, auf andere Inseln.
- **Funktioniert:** Lager mit Auslegerboot schicken etwa alle drei Jahre zwei, drei Leute für 10–20 Tage zu Besuch in ein bewohntes Lager auf einer gesehenen Nachbarinsel. Gast und Gastgeber schauen einander Werkzeuge mit 5 %/Tag ab; wer drüben einen Partner findet, bleibt; Heimkehr ins eigene Lager. Chronik: erster Besuch und Heimkehr mit neuem Wissen. Spielstand-Format 22.
- **Offen:** Pflanzen als Fracht, Handel. Gäste sind im Bild nicht als Gäste gekennzeichnet (nur in der Lebensgeschichte).
- **Nächster Schritt:** – (abgeschlossen)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf P4
| Datum | Änderung | Test |
| --- | --- | --- |
| 22.12.2026 | Besuche gebaut (Claude), Commit `3a5a1d2`, Übergabe an Dennis | Workspace-Tests grün, Probe Seed 2024 × 100 Jahre |
| 22.12.2026 | Angenommen durch Merge PR #36 (`7b7535d`), Dennis | – (Merge ist Annahme, kein Test) |

## Paket P5 – Nutzpflanzen je Insel

```yaml devhub-paket
id: P5
titel: "Inseln verschieden wie auf der Erde, Schritt 1: Nutzpflanzen, Saatgut reist mit Menschen (v0.25.0)"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: [P4]
branch: claude/vibrant-meitner-8r0hoc
commit: ea952ccc84924d03c294915d46cbba22b082670c
revier: [Cargo.toml, Cargo.lock, crates/core/src/crops.rs, crates/core/src/lib.rs, crates/core/src/world.rs, crates/core/src/people.rs, crates/core/src/people/gardens.rs, crates/core/src/people/voyages.rs, crates/core/src/appearance.rs, crates/core/src/sim.rs, crates/core/tests/people.rs, crates/core/tests/simulation.rs, crates/app/src/main.rs, crates/app/src/view.rs, docs/CHANGELOG.md, docs/ROADMAP.md, docs/gestaltung.md, decisions/0013-islands-differ-like-the-earth.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo fmt --all --check; cargo clippy --release --all-targets -- -D warnings; cargo test --release --workspace -- --test-threads=2"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün, neu islands_have_their_own_crops und seeds_travel_with_people; Einzelinsel-Referenzwert unverändert"
    erfolgreich: true
  - befehl: "SEEDS=2024 YEARS=100 cargo test --release -p nig-core --test zz_voyage -- --ignored --nocapture"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "Siedler bringen Knollen nach Möweneiland und Sonnenwerder; Feld-Kasten zeigt „Getreide, Hülsen +Knollen“ (Bildschirmfoto Seed 2024, Jahr 51, Feld 73,36)"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-22T20:00Z
```

- **Problem:** Alle Inseln waren gleich; Fracht und Tausch hatten keinen Sinn (Dennis, 22.12.2026: „es soll ja mal wie auf der echten Erde sein“ → ADR 0013).
- **Funktioniert:** Drei Nutzpflanzen (Knollen, Wildgetreide, Hülsenfrüchte) mit eigenem Feuchte-/Wärmebedarf und Ertrag; wildes Vorkommen je Insel aus Strom `nutzpflanzen` (Startinsel immer Knollen); Gärten säen nur Verfügbares, jedes Frühjahr die passendste Art; Saatgut reist bei Umzug, Besuch und Heimkehr mit; Chronik meldet Neues; Feld-Kasten „Nutzpflanzen“; Gartenbild je Pflanze mit Rückfall. Spielstand-Format 23.
- **Offen:** Gartenbilder je Pflanze (Codex, gestaltung 16.14); Schritt 2 Rohstoffe nach Geologie; Schritt 3 Tausch.
- **Nächster Schritt:** – (abgeschlossen; Gartenbilder bei Codex, Rohstoffe als nächster Schritt von ADR 0013)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf P5
| Datum | Änderung | Test |
| --- | --- | --- |
| 22.12.2026 | Nutzpflanzen gebaut (Claude), Commit `ea952cc`, Übergabe an Dennis | Workspace-Tests grün, Probe Seed 2024 × 100 Jahre |
| 22.12.2026 | Angenommen durch Merge PR #37 (`91635f1`), Dennis | – (Merge ist Annahme, kein Test) |

## Paket P6 – Rohstoffe nach der Geologie

```yaml devhub-paket
id: P6
titel: "Inseln verschieden wie auf der Erde, Schritt 2: Feuerstein und Ton, Vorräte reisen mit (v0.26.0)"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: [P5]
branch: claude/vibrant-meitner-8r0hoc
commit: 94c139e1debd9760975de1f9851bc3a65f0beb1f
revier: [Cargo.toml, Cargo.lock, crates/core/src/materials.rs, crates/core/src/lib.rs, crates/core/src/world.rs, crates/core/src/people.rs, crates/core/src/people/supplies.rs, crates/core/src/people/camps.rs, crates/core/src/people/tools.rs, crates/core/src/people/voyages.rs, crates/core/src/sim.rs, crates/core/tests/people.rs, crates/core/tests/simulation.rs, crates/app/src/main.rs, docs/CHANGELOG.md, docs/ROADMAP.md, decisions/0013-islands-differ-like-the-earth.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo fmt --all --check; cargo clippy --release --all-targets -- -D warnings; cargo test --release --workspace -- --test-threads=2"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün, neu materials_differ_and_tools_need_them und flint_travels_and_runs_out; Einzelinsel-Referenzwert unverändert"
    erfolgreich: true
  - befehl: "zz_voyage-Probe Seeds 2024–2028 (80/100 Jahre), Vergleich mit v0.25.0"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "3 von 5 Welten unverändert; 2 Welten mit Inseln ohne Feuerstein kleiner (24→9, 17→11). Feld-Kasten zeigt „Ton, +Feuerstein“ (Seed 2024, Jahr 51, Feld 73,36)"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-22T23:00Z
```

- **Problem:** Werkzeuge entstanden überall gleich; die Inseln unterschieden sich nur in den Pflanzen (ADR 0013, Schritt 2).
- **Funktioniert:** Feuerstein (Chance steigt mit Inselhöhe) und Ton je Insel aus Strom `rohstoffe`, Startinsel hat beides; Steinbeil/Tongefäß nur mit Rohstoff erfunden und wirksam; Vorrat reist bei Umzug, Besuch, Heimkehr mit (6 Jahre), Chronik meldet Ankunft und Ende; Feld-Kasten „Rohstoffe“. Spielstand-Format 24.
- **Offen:** Abstimmung, ob Inseln ohne Feuerstein zu hart sind (Dennis); Schritt 3 gezielter Tausch.
- **Nächster Schritt:** – (abgeschlossen; Schritt 3 Tausch folgt)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf P6
| Datum | Änderung | Test |
| --- | --- | --- |
| 22.12.2026 | Rohstoffe gebaut (Claude), Commit `94c139e`, Übergabe an Dennis | Workspace-Tests grün, Vergleich 5 Seeds |
| 22.12.2026 | Angenommen durch Merge PR #38 (`e2bbb0e`), Dennis | – (Merge ist Annahme, kein Test) |

## Paket P7 – Tausch zwischen den Inseln

```yaml devhub-paket
id: P7
titel: "Inseln verschieden wie auf der Erde, Schritt 3: Tausch bei Besuchen (v0.27.0)"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: [P6]
branch: claude/vibrant-meitner-8r0hoc
commit: db68e0c80075a17f2f5eab7311c24b3b6d98348e
revier: [Cargo.toml, Cargo.lock, crates/core/src/people.rs, crates/core/src/people/supplies.rs, crates/core/src/people/voyages.rs, crates/core/src/sim.rs, crates/core/tests/people.rs, crates/core/tests/simulation.rs, docs/CHANGELOG.md, docs/ROADMAP.md, decisions/0013-islands-differ-like-the-earth.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo fmt --all --check; cargo clippy --release --all-targets -- -D warnings; cargo test --release --workspace -- --test-threads=2"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün, neu islands_trade_what_the_other_lacks; Einzelinsel-Referenzwert unverändert"
    erfolgreich: true
  - befehl: "zz_voyage-Probe Seeds 2024, 2025, 2027, 2028, 2029 (80/100 Jahre)"
    datum: 2026-12-22
    umgebung: Cloud-Container (Linux)
    ergebnis: "Seed 2024: 38 Menschen auf 3 Inseln (v0.26: 9); 2025: 53 auf 3; 2029: 60 auf 4; 2028 unverändert; 2027 stirbt fast aus (nur 1 Tausch, kleine Bevölkerung). 4–5 Tauschmeldungen je 100 Jahre"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-22T21:10Z
```

- **Problem:** Inseln unterschieden sich in Pflanzen und Rohstoffen, aber nur zufällige Besuche brachten etwas hinüber (ADR 0013, Schritt 3).
- **Funktioniert:** Tauschfahrten, wenn drüben etwas fehlt (Rohstoff, Saatgut, Vorräte bei Knappheit); beide Seiten geben, was der anderen fehlt; Chronik meldet ersten Tausch je Inselpaar und Neues; Heimkehr-Sätze in Einzahl korrekt. Spielstand-Format 25.
- **Offen:** Anzeige des Tauschs in der Oberfläche (z. B. Zähler im Insel-Kasten), falls gewünscht.
- **Nächster Schritt:** – (abgeschlossen; ADR 0013 umgesetzt)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf P7
| Datum | Änderung | Test |
| --- | --- | --- |
| 22.12.2026 | Tausch gebaut (Claude), Commit `db68e0c`, Übergabe an Dennis | Workspace-Tests grün, Probe 5 Seeds |
| 22.12.2026 | Angenommen durch Merge PR #39 (`5ef02e9`), Dennis | – (Merge ist Annahme, kein Test) |

## Paket GB6 – Gemäßigter Mischwald

```yaml devhub-paket
id: GB6
titel: Gemäßigter Mischwald
agent: codex
zustand: uebergabe
naechster: dennis
haengt_ab_von: []
branch: codex/mischwald
commit: 61dbae2bc31bfd1a30f001b8169a1e4561f73fba
revier: [art/nature/mischwald/**, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cd art/nature/mischwald && sha256sum *.png > /tmp/wald.sha && bash export.sh && sha256sum -c /tmp/wald.sha"
    datum: 2026-12-22
    umgebung: Linux Cloud
    ergebnis: "Export bytegleich"
    erfolgreich: true
```

- **Problem:** Unterschiedliche Wuchsformen in der Ferne erkennbar halten.
- **Funktioniert:** Größenvergleich für Eiche, Birke und Fichte.
- **Offen:** Dichte Gruppen und Kamerabewegung im Spiel.
- **Nächster Schritt:** Dennis beurteilt die Kronen und die Höhe der Eiche.
- **Verantwortlich / Branch+Commit:** Codex, codex/mischwald, 61dbae2
- **Tests:** Maße geprüft, Wiederholungsexport identisch.

### Verlauf

| Datum | Änderung | Prüfung |
| --- | --- | --- |
| 2026-12-22 | Drei Entwürfe | Größenvergleich und Export |

## Paket WZ – Weltkarte und Klimazonen

```yaml devhub-paket
id: WZ
titel: Weltkarte und Klimazonen als langfristiges Ziel
agent: codex
zustand: uebergabe
naechster: claude
haengt_ab_von: []
branch: codex/weltklima-ziel
commit: 43919d1d3cf80e5c040b38c9697e0a8def48ed3f
revier: [README.md, docs/gestaltung.md, versionsstand.md]
pruefstufe: keine
tests: []
```

- **Problem:** Die Vision beschrieb nur die Ausgangsinsel.
- **Funktioniert:** Projektvision und Gestaltung ordnen Klimazonen als langfristiges Ziel ein.
- **Offen:** Einteilung der Regionen und technische Umsetzung.
- **Nächster Schritt:** Claude prüft die Dokumentation. Die Ausbreitung der Siedler bleibt vorrangig.
- **Verantwortlich / Branch+Commit:** Codex, codex/weltklima-ziel, 43919d1
- **Tests:** Nur Dokumentation, Format und Verweis geprüft.

### Verlauf

| Datum | Änderung | Prüfung |
| --- | --- | --- |
| 2026-12-22 | Langfristiges Ziel ergänzt | Dokumentation |

## Paket GB5 – Baum und Busch im Vergleich

```yaml devhub-paket
id: GB5
titel: Baum und Busch im Vergleich
agent: codex
zustand: uebergabe
naechster: dennis
haengt_ab_von: []
branch: codex/vegetation-vergleich
commit: 68828213a9015f0bec0887396c58d03acd7eceae
revier: [art/nature/vegetation-ab/**, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cd art/nature/vegetation-ab && bash vergleich.sh && python check.py"
    datum: 2026-12-22
    umgebung: Linux Cloud
    ergebnis: "Maße und Alpha geprüft, geringere Konturverhältnisse in beiden Stufen"
    erfolgreich: true
```

- **Problem:** Kleinteilige Vegetationskonturen.
- **Funktioniert:** Vergleichsblatt mit Haupt- und Fernansichten.
- **Offen / nächster Schritt:** Dennis beurteilt Kronenform. Bewegung im Spiel ungeprüft.
- **Verantwortlich / Branch+Commit:** Codex, codex/vegetation-vergleich, 6882821
- **Tests:** Export und Konturvergleich bestanden.

### Verlauf

| Datum | Änderung | Prüfung |
| --- | --- | --- |
| 2026-12-22 | Entwurf vorgelegt | Bildvergleich |

## Paket GB4 – Gärten je Nutzpflanze

```yaml devhub-paket
id: GB4
titel: Gärten je Nutzpflanze
agent: codex
zustand: uebergabe
naechster: claude
haengt_ab_von: [P5]
branch: codex/garden-crops
commit: b23aabfed7ad737adeca60ad27d41bb532a472bc
revier: [assets/nature/ground/**, art/nature/garden-style-b/**, tools/nature/export_gardens.py, tools/nature/check_gardens.py, docs/gestaltung.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "python tools/nature/export_gardens.py && python tools/nature/check_gardens.py"
    datum: 2026-12-22
    umgebung: Linux Cloud
    ergebnis: "56 unterschiedliche Gartenbilder, gleiche Maske, 1373 historische PNGs unverändert"
    erfolgreich: true
```

- **Problem:** Bisher sahen alle drei Arten gleich aus.
- **Funktioniert:** Je vier Varianten ab Keimung bis Reife, gemeinsame Bilder für Winter und Stoppeln.
- **Offen / nächster Schritt:** Claude prüft Wachstum und Reife der drei Arten im Spiel bei Zoom 8.
- **Verantwortlich / Branch+Commit:** Codex, `codex/garden-crops`, `b23aabf`.
- **Tests:** Export und Bildprüfung bestanden, zweiter Export per SHA-256 verglichen.

### Verlauf

| Datum | Änderung | Prüfung |
| --- | --- | --- |
| 22.12.2026 | 36 Nutzpflanzenbilder übergeben | Bildprüfung und Wiederholungsexport |

## Paket K1 – Drehbare Kamera

```yaml devhub-paket
id: K1
titel: "Isometrische Ansicht mit Q/E in Vierteldrehungen drehen (v0.28.0)"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: []
branch: claude/vibrant-meitner-8r0hoc
commit: 208b7a2671aa2e5aad6681827de6cce16547b466
revier: [Cargo.toml, Cargo.lock, CLAUDE.md, crates/app/src/view.rs, crates/app/src/main.rs, crates/core/src/appearance.rs, docs/CHANGELOG.md, docs/gestaltung.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo fmt --all --check; cargo clippy --release --all-targets -- -D warnings; cargo test --release --workspace"
    datum: 2026-12-23
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün, neu every_rotation_draws_back_to_front und four_turns_return_home; Simulation unverändert"
    erfolgreich: true
  - befehl: "nature-in-a-glass --seed 2024 --groesse inselwelt --years 10 --menschen --bei 95,21 --danach 40 --select 73,36 --zoom 6 --drehen 0..3"
    datum: 2026-12-23
    umgebung: Cloud-Container (xvfb)
    ergebnis: "vier Blickrichtungen, Wände und Ufer richtig, gewähltes Feld bleibt in der Mitte"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-23T12:00Z
```

- **Problem:** Hänge und Wälder verdeckten Gärten und Lager. Wunsch von Dennis am 22.12.2026: „scroll und dreh mechanik für die Kamera“.
- **Funktioniert:** Q/E drehen in Vierteldrehungen um die Bildmitte. Zeichenreihenfolge, Wände, Wasserfälle und Bachrichtungen folgen der Blickrichtung. Die Kartenansicht bleibt ungedreht. Startoption `--drehen`. Verschieben (Ziehen) gab es schon.
- **Offen:** Bäume vor dem gewählten Feld durchsichtig machen (Idee). Gerichtete Bilder (Boot, Licht) bei Bedarf je Blickrichtung (gestaltung 16.15).
- **Nächster Schritt:** – (abgeschlossen; weiches Gelände folgt als K2)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf K1
| Datum | Änderung | Test |
| --- | --- | --- |
| 23.12.2026 | Drehbare Kamera gebaut (Claude), Commit `208b7a2`, Übergabe an Dennis | Workspace-Tests grün, Bilder in 4 Richtungen |
| 23.12.2026 | Angenommen durch Merge PR #44 (`3045e46`), Dennis | – (Merge ist Annahme, kein Test) |

## Paket K2 – Weiches Gelände

```yaml devhub-paket
id: K2
titel: "Weiches Gelände (Hänge, Strände, Übergänge, Klippen nur an Fels und Steilküste) und natürlichere Tierbewegung (v0.29.0)"
agent: claude
zustand: erledigt
naechster: keiner
haengt_ab_von: [K1]
branch: claude/vibrant-meitner-8r0hoc
commit: 1bbd0572d8bae5c93db362b4dc3ddd43bc2c3ee4
revier: [Cargo.toml, Cargo.lock, CLAUDE.md, crates/app/src/view.rs, crates/app/src/view/relief.rs, crates/app/src/main.rs, crates/core/src/appearance.rs, docs/CHANGELOG.md, docs/gestaltung.md, versionsstand.md]
pruefstufe: getestet
tests:
  - befehl: "cargo fmt --all --check; cargo clippy --release --all-targets -- -D warnings; cargo test --release --workspace"
    datum: 2026-12-23
    umgebung: Cloud-Container (Linux)
    ergebnis: "alles grün, neu smooth_corners_meet_their_neighbors, beaches_reach_the_sea_and_soil_never_walls, ground_at_hits_the_corners; Simulation unverändert"
    erfolgreich: true
  - befehl: "nature-in-a-glass --seed 2024 --groesse inselwelt --years 10 --menschen --bei 95,21 --danach 40 --select 67,43 --zoom 8|3 [--kantig] [--drehen 2] [--layer hoehe]"
    datum: 2026-12-23
    umgebung: Cloud-Container (xvfb)
    ergebnis: "Hänge geschlossen ohne Lücken und Fugen, Strände flach ins Meer, Felswand nur am Gipfel, Böden und Licht fließend, Hütten und Bäume auf dem Hang"
    erfolgreich: true
frage: null
aktualisiert: 2026-12-24T02:20Z
```

- **Problem:** Die Insel bestand aus Klötzchen; Dennis wünscht am 23.12.2026 weichere Formen, „wirklich wie 3D-Welt langsam“, ruhig beim Drehen und Zoomen.
- **Funktioniert:** Geglättetes Relief (`crates/app/src/view/relief.rs`), Eckhöhen je Gitterpunkt, Strände auf Meereshöhe, Wände nur im Gebirge (>15 m) und an Steilküsten (>8 m), Böden, Überlagerungen und Licht je Ecke verblendet, Fußpunkte auf dem Hang. Taste G / `--kantig` für die alte Ansicht. Nur Darstellung, Kern unverändert. Zweite Runde auf Wunsch von Dennis: „bessere Übergänge, sanfteres Gefälle, Strand, Klippen wo wirklich Klippen sind“.
- **Tiere:** Auf Wunsch von Dennis („bei den Hirschen fehlen mir natürliche Bewegungen“) gehen Hirsche, Wölfe und Füchse bei 1 Std/s in Etappen mit Fresspausen, Schrittbild nach Strecke, Blickrichtung aus der Bewegung im Bild (`wander` in view.rs; `AnimalSprite.prev_pos`/`key` neu, nur Darstellung). Mehr Bewegungsbilder bei Codex (gestaltung 16.17).
- **Offen:** Kartenansicht und Farbebenen ohne Verblendung (nur Hänge). Einzelne Erdkanten neben Felsvorsprüngen.
- **Nächster Schritt:** – (abgeschlossen)
- **Verantwortlich:** Claude → Dennis · **Branch/Commit:** siehe Block · **Tests:** siehe Block.

### Verlauf K2
| Datum | Änderung | Test |
| --- | --- | --- |
| 23.12.2026 | Probe auf Wunsch von Dennis („Probe bauen“), danach ausgebaut („Weiter ausbauen“) | Bilder vorher/nachher |
| 23.12.2026 | Weiches Gelände gebaut (Claude), Commit `dde3a11`, Übergabe an Dennis | Workspace-Tests grün, Bilder Zoom 3/8, gedreht, Farbebene |
| 23.12.2026 | Zweite Runde: Glättung, Strände, Übergänge, Klippen nur an Fels/Steilküste, Seen im Hang, Tierbewegung; Commit `1bbd057`, Übergabe an Dennis | Workspace-Tests grün, Bilder Inselwelt und Seed 42, Hirsch-Bildfolge |
| 24.12.2026 | Angenommen durch Merge PR #45 (`cc9f70a`), Dennis | – (Merge ist Annahme, kein Test) |

## Historie

Inhalt von `versionsstand.md` bis 22.11.2026, **unverändert übernommen**:

# Versionsstand – Nature_in_a_glass

> **Stand:** 17.11.2026 · **Version:** 0.22.1 (Einbäume auf dem Meer) · **Branch:** `main`

## Auf einen Blick

| Frage | Antwort |
| --- | --- |
| **Zuletzt erledigt** | PR #26 auf v0.22.0 aktualisiert: 88 Einbaum-/Jagd-/Hirschbilder fest in assets/nature, einschließlich Weltmaßen, Ankern und Fernstufen. Beide Voll-Exportwege erhalten das Paket. Claudes Darstellungs-/Kerncode unverändert. |
| **Getestet** | 119 Rust-/15 Python-Tests, fmt, strenges Workspace-Clippy und Release-Bau bestanden. 88er-Matrix, Quell-/Bildhashes, alte Assets/Manifestdaten, wiederholte Menschen-/Tierexporte und 21 App-Tests nach Exportprüfung. Sechs echte eingebettete Spielansichten auf großer Insel bei Zoom 8/32: Boote, natürlicher Jagdtag und erlegter Hirsch. |
| **Problem** | Auf gemeinsam genutzten Meerfeldern überlagern sich einzelne Boote trotz des kleinen vorgesehenen Versatzes. Im Küstenfoto dokumentiert; Platzierungsbeobachtung für Claude. |
| **Offen für Codex** | Visuelle Abnahme durch Claude; aktuelles Prüfpaket `art/nature/canoe-and-hunt-style-b/README.md`, native Bilder in `v0.22-integration/`. |
| **Offen für Dennis** | – |
| **Nächster Schritt** | Claude prüft den aktualisierten PR #26 im Spiel und übernimmt die eingebetteten Bilder bei visueller Freigabe. |

## Zusammenarbeit Claude / Codex

- **Claude:** Simulation, technische Schnittstellen, Tests und Integration.
- **Codex:** Assets, Sprites, Texturen und visuelle Darstellung gemäß `docs/gestaltung.md`.
- `docs/gestaltung.md` bleibt verbindliche Gestaltungsspezifikation, **nicht** das laufende Statusprotokoll.
- **Nach Arbeitsende:** diese Datei mit erledigter Änderung, offenem Problem, Branch/Commit, Testbefehl und Ergebnis aktualisieren. Bei Unklarheit keine Erfolgsmeldung erfinden; Status `ungeprüft` setzen.

## Änderungsprotokoll

| Datum | Änderung | Code-Test |
| --- | --- | --- |
| 17.11.2026 | Codex: Einbaum/Jagd (PR #26) auf v0.22.0 integriert, Basis `a39bb5b`. | 119 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau, alte Assets unverändert, reproduzierbare Voll-Exporte; echte Boote/Jagd/erlegter Hirsch bei Zoom 8/32. Überlagerungen gemeinsamer Bootsplätze dokumentiert; visuelle Abnahme offen. |
| 17.11.2026 | Codex: HUD im Seekartenstil auf v0.21.0, Branch `codex/observer-hud-chart-style`, Basis `53d5d51`. | 117 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau, native Ankunfts-/Haken-/Bewohnerproben und Pixelprüfungen bestanden. Visuelle Abnahme offen. |
| 16.11.2026 | Codex: Inselwelt geprüft, Seekartenschrift für Inselnamen, Branch `codex/islandworld-cartography`, Basis `66d829e` (v0.19.0). | 114 Rust-/15 Python-Tests, fmt, App-Clippy, Release-Bau; 24 native Aufnahmen, Umlaute, ruhige Pausenansicht und unveränderte Bildbereiche außerhalb der Namen. Workspace-Clippy: vorhandener Kernfehler. Visuelle Abnahme offen. |
| 16.11.2026 | Codex: 140 Werkzeugbilder, Branch `codex/people-tools-style-b`, Basis `af87656` (v0.13.0). | 109 Rust-/15 Python-Tests, fmt, Clippy; Vollständigkeit, Maße, unveränderte Kinder/Elternbilder und wiederholter Export geprüft. Visuelle Abnahme offen. |
| 16.11.2026 | Codex: 90 Wandwasserbilder und Nutzung alter Atlasreihen-Lücken, Branch `codex/stream-drops-style-b`, Basis `3ac3bc1`. | 103 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau; 120 RGBA-Anschlüsse und unveränderter Bestand. Nasse/trockene Spielansichten im Prüfpaket; visuelle Abnahme offen. |
| 16.11.2026 | Codex: 20 Gartenbilder nach Gestaltung 17.9, Branch `codex/garden-style-b`, Basis `cc542e8`. | 100 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau; Alpha-/Manifest-/Bestandsprüfung und zwei wiederholbare Exportwege. Sommer-/Ernteprüfung Seed 300, Feld 25/20, Zoom 8/32 im Prüfpaket; visuelle Abnahme offen. |
| 16.11.2026 | Codex: 40 Fischfangbilder und Vorschlag Wandwasserformat 16.9, Branch `codex/fishing-people-style-b`, Basis `0edb584`. | 97 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau; eingebettete Ansicht und deklarierte Bildaustauschprobe Zoom 8/32. Export-/Maß-/Bestandsprüfung. Technische Zustandsauswahl offen bei Claude. Prüfpaket dokumentiert Darstellungsprobe getrennt von echter Fischfangaktivität. |
| 16.11.2026 | Codex: 54 Bach-/Bachbettstücke nach 16.8, Branch `codex/stream-beds-style-b`, Basis `2f0e187`. | 94 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau; Gegenprofile und alle 768 Knotenkonfigurationen geprüft; Spielvergleich Seed 2024 +12 Jahre +240 Tage, 19/33; Höhenstufen-Verdeckung dokumentiert. |
| 16.11.2026 | Codex: Meer-/Flachwasser-/Teichanimation mit vier Varianten, 4×500 ms, Branch `codex/water-style-b`, Basis `0d959fe`. | 93 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau; Vollatlasgrenze und Wasser-/Spielvergleich geprüft. Visuelle Abnahme offen. |
| 16.11.2026 | Codex: vollständiges Tierpaket mit eigenen Fernzyklen, Spuren und Kadavern; Branch `codex/animals-style-b`, Basis `7d9dcc5`. | Export-/Referenzmaß-/Phasenprüfung und Atlas-/Spielvergleich im Tier-Prüfpaket; visuelle Abnahme offen. |
| 16.11.2026 | Codex: Korrektur der bei Zoom 4/8 unlesbaren Landschaft; 32 breite Fernkronen, Nahbilder unverändert. Branch `codex/landscape-far-crowns`, Basis `d6fc0bf`. | Atlas-Auswahl-/Maßstabsregression sowie tatsächlicher Vorher-/Nachher-Vergleich im Fernkronen-Prüfpaket; erneute Abnahme offen. |
| 16.11.2026 | Codex: Landschaft nach Gestaltung 18, Schritt 3; Branch `codex/landscape-style-b`, Basis `8043787` (v0.8.5). | Technische Export-/Maßstabsprüfung und Spielvergleich siehe Landschaft-Prüfpaket; visuelle Abnahme offen. |
| 16.11.2026 | Codex: Erwachsenenmaß 90 %, kompakte Tätigkeiten, größere Hütteneingänge. Branch `codex/people-scale-and-hut-doors`, Basis `0f81511`. | Unveränderte Kinder/Anker/Farben und wiederholbare Exporte geprüft; Spielvergleich Seed 2024 Zoom 8/32 im Prüfpaket. |
| 16.11.2026 | Codex: übrige Menschenbilder vollständig auf Stil B umgestellt; 230 Erwachsenen-, 150 Kinder- und zehn Totenbilder. Freigegebenes `_build` pixelgleich auf breiterer Leinwand, Marker unverändert. Branch `codex/people-style-b`, Basis `73ccfd6`. | 89 Rust-/15 Python-Tests, fmt, Clippy, Release-Bau; technische Vollständigkeit, Exportwiederholung und Spielvergleich. Visuelle Schleifen-/Detailabnahme offen. |
| 16.11.2026 | Codex: Feuerstelle 6→9 im Weltmaß, proportional und mit festen Fußpunkten; nächster Auftrag: übrige Menschenbilder im neuen Stil. | 89 Rust-Tests, fmt, Clippy und Release-Bau bestanden; tatsächlicher Vergleich Zoom 8/32 geprüft. |
| 16.11.2026 | Codex: feste 120×232-Skalierung entfernt; beide Hütten proportional neu exportiert, Leinwand/Manifest angepasst. Die übrigen 47 Motive bleiben bytegleich. | Quell-/Exportproportionen und wiederholter Export geprüft; tatsächlicher Vorher-/Nachher-Spielvergleich bei Zoom 8/32, ohne `--bilder`. Visuelle Abnahme durch Claude noch offen. |
| 16.11.2026 | Codex: Lager-Draft mit neun Einzelbildern, 40 `_build`-Phasen, Manifesten und Prüfpaket; Übergabe an Claude: Bewuchs auf Lagerfeldern verdeckt teilweise Hütten. Stilumstellung aller Bildgruppen in Gestaltung 18 festgehalten. | 89 Rust-Tests, fmt, strenges Clippy und Release-Bau bestanden; Dateiprüfung aller 49 PNGs; eingebettete Bilder ohne `--bilder` bei Zoom 4/8/32, Windschutz, Holztragen und kalter Feuerstelle angesehen. Keine Änderungen am Kern/Renderer, visuelle Freigabe offen. |
| 16.11.2026 | v0.16.0 Einbaum (Claude) | alle Tests grün; Langlauf 32 Inseln mit und ohne Einbaum |
| 16.11.2026 | v0.15.0 Tongefäß, Rollen (Claude) | alle Tests grün; Langlauf 16 Inseln mit Wild: 11 überleben |
| 16.11.2026 | v0.14.0 Jagd (Claude) | alle Tests grün; Langlauf 16 Inseln mit Wild |
| 16.11.2026 | v0.13.0 Werkzeuge, Umzüge, Durstkorrektur (Claude) | alle Tests grün; Langlauf 16 Inseln × 120 Jahre: 13 überleben |
| 16.11.2026 | v0.12.0 Dörfer, Atlas in die Breite (Claude) | alle Tests grün; Langlauf 8 Inseln × 130 Jahre: 6 überleben, 2 Dörfer |
| 16.11.2026 | v0.11.0 Lager teilen sich (Claude) | alle Tests grün; Langlauf 8 Inseln × 130 Jahre: 6 überleben |
| 16.11.2026 | v0.10.0 Gärten, Holz von weiter her (Claude) | alle Tests grün; Langlauf 8 Inseln × 120 Jahre: 6 überleben |
| 16.11.2026 | v0.9.0 Fischfang, Fehler beim Verdursten an trockenen Teichen behoben (Claude) | alle Tests grün; Langläufe 8 Inseln × 120 Jahre |
| 16.11.2026 | v0.8.1 Flammen und Glutsaum aus PR #10 eingebunden | Spielbild Seed 7 Zoom 8 |
| 16.11.2026 | v0.8.0 Lagerplätze (Claude) | fmt, clippy, alle Tests grün; Spielbild Zoom 8/2 angesehen |
| 29.10.2026 | Erste gemeinsame, lesbare Übergabe aus den vorhandenen Projektberichten erstellt | Nicht ausgeführt |
