# SolidCraftPlugins

Plugins für SolidCraft Desktop:

- **Printable Threads 0.3.0** (SolidCraft 0.42.0), siehe unten.
- **STL2SKETCH 0.1.1** (SolidCraft ab 0.67.0): aus einer ebenen Seite einer importierten STL
  eine Skizze auf genau dieser Seite machen, um an die STL anzubauen.
  [Anleitung](plugins/stl2sketch/ANLEITUNG-DE.md) · [README](plugins/stl2sketch/README.md).
  Bauen: `cd plugins/stl2sketch && bash scripts/check.sh && bash build.sh`.

## Printable Threads

Printable Threads 0.3.0 für SolidCraft 0.42.0 Desktop:
modellierte metrische Innen-/Außengewinde mit radialem Druckspiel, Mehrfachauswahl,
Top/Bottom-Start, automatischer Seitenerkennung und optionaler Anlaufhilfe.

## Installieren

Die originale, unveränderte [ZIP für Version0.3.0](releases/0.3.0/solidcraft-printable-threads-0.3.0.zip)
herunterladen und in **Plugins → Install plugin…** installieren. Menüeintrag: **Printable thread**.
[Deutsche Anleitung](plugins/printable-threads/ANLEITUNG-DE.md) ·
[Prüfbericht](plugins/printable-threads/PRUEFBERICHT-DE.md) ·
[Übergabe für Agenten](AGENTS.md).
Die [bestehende Downloadseite](https://solidcraft-printable-threads-download.mapletoffee4.chatgpt.site/)
bleibt der bisherige Downloadweg; der dortige Veröffentlichungsstand wird durch Git-Pushes nicht geändert.

Erprobter FDM-Startfall: **M60×3**, innen **0,35mm radial**, außen0.
Bei M60 ergibt Auto die Regelsteigung5,5mm; für M60×3 ausdrücklich Manual/Pitch3 wählen.

## Entwickeln und prüfen

Benötigt: Rust mit rustup, Cargo, Python3, Git und für die WASM-Paketierung wasm-tools.
Der ursprüngliche Release entstand mit Rust1.100.0, wit-bindgen0.46.0 und wasm-tools1.263.0;
`Cargo.lock` ist versioniert. Die CI prüft die aktuelle stabile Rust-Version.

```sh
bash tools/bootstrap.sh
cd plugins/printable-threads
bash scripts/check.sh
bash build.sh
```

Das ZIP entsteht unter `plugins/printable-threads/dist/`. Der Build erzeugt zuerst ein
Core-WASM und wandelt es anschließend in eine **WASM-Komponente** um. Ein Core-WASM allein
ist nicht installierbar. `WASM_TOOLS` kann einen abweichenden Programmpfad vorgeben.
Ein neuer Build ist nicht automatisch bytegleich zum historischen Download.

## Tests mit echtem CAD-Host

Den offiziellen SolidCraft0.42.0-CLI separat installieren; er ist nicht im Repository enthalten.

```sh
python3 tools/prepare-original.py  # alternativ vorher build.sh ausführen
SOLIDCRAFT_CLI=/absoluter/pfad/solidcraft-cli bash tools/test-host.sh
```

Laufzeitprotokolle und isolierte App-Daten landen unter `plugins/printable-threads/test-output/`
(ignoriert). `THREAD_TEST_OUTPUT` kann das Ziel ändern. Der Hosttest prüft echte native
Gewindefeatures, Starts, Innen-/Außenerkennung, Anlauf und Rollback; Rust-Tests allein ersetzen
diese CAD-Prüfung nicht. Historische Nachweise liegen unter `evidence/`, Beispieldesigns unter
`examples/`. Alte Belege können ursprüngliche Arbeitsverzeichnisse enthalten und sind kein
Nachweis für einen neuen Build.

## Struktur und Herkunft

- `plugins/printable-threads/`: vollständiger Rust-Quellcode, Manifest, WIT, Tests und Dokumentation.
- `tools/`: Setup, Vorbereitung des Originalreleases und Host-Teststarter.
- `releases/0.3.0/`: unveränderter veröffentlichter Download plus Prüfsumme.
- `plugins/stl2sketch/`: STL2SKETCH, eigenes Rust-Crate mit Manifest, WIT 0.1, Tests und Doku.
- `.github/workflows/check.yml`: je Plugin Rust-Tests, Format, Clippy, Archivprüfung, WASM-Komponenten-Build und ZIP-Artefakt.

Quellen und Artefakte wurden aus der veröffentlichten0.3.0-ZIP wiederhergestellt und deren
SHA-256 geprüft. Lizenz: MIT;
WIT und Drittanbieter-Lizenzen sind separat dokumentiert. Weitere technische Regeln und
bekannte Grenzen stehen in `AGENTS.md`.
