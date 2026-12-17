# SolidCraftPlugins

Plugins für SolidCraft Desktop. Jedes Plugin hat unten einen eigenen Abschnitt mit Anleitung
und Link zu seinen Releases.

| Plugin | Version | SolidCraft | Releases |
|---|---|---|---|
| [STL2SKETCH](#stl2sketch) | 0.1.1 | ab 0.67.0 | [alle STL2SKETCH-Releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=STL2SKETCH&expanded=true) |
| [Printable Threads](#printable-threads) | 0.3.0 | 0.42.0 | [alle Printable-Threads-Releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Printable+Threads%22&expanded=true) |

Jeder Release trägt den Plugin-Namen im Titel („STL2SKETCH 0.1.1“, „Printable Threads 0.3.0“)
und im Tag (`stl2sketch-v<version>` bzw. `printable-threads-v<version>`). Die Links oben suchen
in der Releaseliste nach dem Plugin-Namen; GitHubs Release-Suche durchsucht Titel und Notes,
nicht den Tag.

---

## STL2SKETCH

Aus einer ebenen Seite einer importierten STL eine Skizze machen, die genau auf dieser Seite
liegt, um an die STL anzubauen (anextrudieren, ausschneiden, weiterzeichnen).

**Releases:** [alle STL2SKETCH-Releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=STL2SKETCH&expanded=true) ·
[aktuell: 0.1.1](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/stl2sketch-v0.1.1)

### Installieren

1. Aus dem [Release](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/stl2sketch-v0.1.1)
   `solidcraft-stl2sketch-0.1.1.zip` herunterladen.
2. In SolidCraft (ab **0.67.0**) **File › Plugins…** öffnen und **Install plugin…** wählen.
3. Die ZIP auswählen und die Freigabe bestätigen.
4. Im Model-Tab erscheint unter **Plugins** der Knopf **STL to sketch**.

### Benutzen

1. STL einfügen (**Insert › Mesh** bzw. Datei importieren).
2. **STL to sketch** anklicken.
3. Eine ebene Seite der STL anklicken, am besten etwa in ihrer Mitte.
4. Optional einen Namen für die Skizze eingeben. **Section depth** (Schnitttiefe) auf 0,02 mm lassen.
5. **Create sketch** drücken.

Es entsteht eine Skizze „STL2SKETCH <Körpername>“ auf der Seite. Ihre Normale zeigt aus dem
Material heraus, ein Extrudieren in positiver Richtung baut also an die STL an. Ein einziges
Undo macht alles rückgängig.

### Gut zu wissen

- Die Kontur ist der Schnitt der STL knapp unter der Seite, mit Linien und Bögen angenähert.
  Bei senkrechten Wänden ist das genau die Kontur der Seite; Fasen oder Schrägen verschieben
  sie um etwa die Schnitttiefe.
- Alles, was in dieser Ebene liegt, kommt in die Skizze, nicht nur die angeklickte Fläche.
- Die Skizze ist freie Geometrie und folgt der STL nicht, wenn diese ersetzt wird.
- Ein Klick zu nah an einer Kante oder auf eine gewölbte Stelle bricht mit einer Meldung ab
  und ändert nichts.
- Bei groben Scan-Meshes kann eine größere Schnitttiefe (z. B. 0,2 mm) helfen.

Mehr: [Anleitung](plugins/stl2sketch/ANLEITUNG-DE.md) ·
[technisches README (englisch)](plugins/stl2sketch/README.md) ·
[Changelog](plugins/stl2sketch/CHANGELOG.md)

### Bauen und prüfen

```sh
bash tools/bootstrap.sh
cd plugins/stl2sketch
bash scripts/check.sh
bash build.sh          # dist/solidcraft-stl2sketch-<version>.zip
```

---

## Printable Threads

Modellierte metrische Innen- und Außengewinde für SolidCraft 0.42.0 mit radialem Druckspiel,
Mehrfachauswahl, Top/Bottom-Start, automatischer Seitenerkennung und optionaler Anlaufhilfe.

**Releases:** [alle Printable-Threads-Releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Printable+Threads%22&expanded=true) ·
[aktuell: 0.3.0](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/printable-threads-v0.3.0)

### Installieren

1. Aus dem [Release](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/printable-threads-v0.3.0)
   `solidcraft-printable-threads-0.3.0.zip` herunterladen. Dieselbe unveränderte Datei liegt
   auch im Repository unter [releases/0.3.0/](releases/0.3.0/solidcraft-printable-threads-0.3.0.zip).
2. In SolidCraft **Plugins › Install plugin…** wählen und die ZIP installieren. Eine vorhandene
   Version ersetzen und SolidCraft danach einmal neu starten.
3. Menüeintrag: **Printable thread**.

Die [bisherige Downloadseite](https://solidcraft-printable-threads-download.mapletoffee4.chatgpt.site/)
bleibt als zusätzlicher Downloadweg bestehen; Git-Pushes ändern sie nicht.

### Benutzen

1. Eine oder mehrere zylindrische Flächen auswählen (maximal 32, innen und außen gemischt möglich).
2. **Printable thread** öffnen. Die Seite jeder Fläche (innen/außen) wird automatisch erkannt.
3. Nennmaß, Steigung, Länge und Spiel einstellen; das Startende ausdrücklich wählen
   (**Top** ist Standard, **External start override** kann für Außengewinde ein anderes Ende setzen).
4. Optional die 45°-Anlaufhilfe einschalten, dann **Run**.

Alle Gewinde eines Aufrufs sind ein gemeinsamer Undo-Schritt; ein Fehler nimmt den ganzen Aufruf zurück.

Erprobter FDM-Startfall: **M60×3**, innen **0,35 mm radial**, außen 0.
Bei M60 ergibt Auto die Regelsteigung 5,5 mm; für M60×3 ausdrücklich Manual/Pitch 3 wählen.

Mehr: [ausführliche Anleitung](plugins/printable-threads/ANLEITUNG-DE.md) ·
[Prüfbericht](plugins/printable-threads/PRUEFBERICHT-DE.md) ·
[Changelog](plugins/printable-threads/CHANGELOG.md)

### Bauen und prüfen

Der ursprüngliche Release entstand mit Rust 1.100.0, wit-bindgen 0.46.0 und wasm-tools 1.263.0;
`Cargo.lock` ist versioniert.

```sh
bash tools/bootstrap.sh
cd plugins/printable-threads
bash scripts/check.sh
bash build.sh
```

Das ZIP entsteht unter `plugins/printable-threads/dist/`. Ein neuer Build ist nicht automatisch
bytegleich zum historischen Download.

### Tests mit echtem CAD-Host

Den offiziellen SolidCraft 0.42.0-CLI separat installieren; er ist nicht im Repository enthalten.

```sh
python3 tools/prepare-original.py  # alternativ vorher build.sh ausführen
SOLIDCRAFT_CLI=/absoluter/pfad/solidcraft-cli bash tools/test-host.sh
```

Laufzeitprotokolle und isolierte App-Daten landen unter `plugins/printable-threads/test-output/`
(ignoriert), `THREAD_TEST_OUTPUT` kann das Ziel ändern. Der Hosttest prüft echte native
Gewindefeatures, Starts, Innen-/Außenerkennung, Anlauf und Rollback; Rust-Tests allein ersetzen
diese CAD-Prüfung nicht. Historische Nachweise liegen unter `evidence/`, Beispieldesigns unter
`examples/`.

---

## Für beide Plugins

### Voraussetzungen

Rust mit rustup, Cargo, Python 3, Git und für die WASM-Paketierung wasm-tools
(`tools/bootstrap.sh` installiert es). Der Build erzeugt zuerst ein Core-WASM und wandelt es
dann in eine **WASM-Komponente** um; ein Core-WASM allein ist nicht installierbar.
`WASM_TOOLS` kann einen abweichenden Programmpfad vorgeben.

### Releases veröffentlichen

Im Actions-Tab **Release › Run workflow** starten und das Plugin wählen. Der Workflow liest die
Version aus `plugins/<plugin>/plugin.json`, setzt den Tag `<plugin>-v<version>` und veröffentlicht
den Release mit ZIP und SHA-256-Datei. Die Release-Notes kommen aus
`plugins/<plugin>/release-notes/<version>.md`. Der Release-Titel ist „<Name> <Version>“ aus
`plugin.json`, darum erscheinen neue Releases automatisch in den gefilterten Links oben. Release-Notes
eines Plugins sollten den Namen des anderen Plugins nicht erwähnen, sonst taucht der Release in
beiden Listen auf.

### Struktur

- `plugins/stl2sketch/`: STL2SKETCH, eigenes Rust-Crate mit Manifest, WIT, Tests und Doku.
- `plugins/printable-threads/`: Printable Threads, Rust-Quellcode, Manifest, WIT, Tests und Doku.
- `tools/`: Setup, Vorbereitung des Originalreleases und Host-Teststarter.
- `releases/0.3.0/`: unveränderter veröffentlichter Printable-Threads-Download plus Prüfsumme.
- `.github/workflows/check.yml`: je Plugin Rust-Tests, Format, Clippy, Archivprüfung,
  WASM-Komponenten-Build und ZIP-Artefakt.
- `.github/workflows/release.yml`: Release je Plugin mit Tag `<plugin>-v<version>`.

Die Quellen von Printable Threads wurden aus der veröffentlichten 0.3.0-ZIP wiederhergestellt
und deren SHA-256 geprüft. Lizenz: MIT; WIT und Drittanbieter-Lizenzen sind je Plugin separat
dokumentiert. Technische Regeln und bekannte Grenzen stehen in [AGENTS.md](AGENTS.md).
