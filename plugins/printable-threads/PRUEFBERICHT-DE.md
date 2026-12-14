# Printable Threads 0.3.0 – Prüfbericht

Geprüft mit den unveränderten offiziellen Linux-x86_64-Binärdateien von SolidCraft **0.42.0**, Quellcode-Tag `v0.42.0`, Commit `1b1e940cc48e4d1d5d01971a4be20e2e55647066`. Die Version bleibt eine installierbare WASM-Komponente mit Host-WIT `craft:plugin@0.1.0` und Capability `commands@0.1`. Native Endgeometrie wird von SolidCraft erzeugt.

## Behobene Anlauf-Verweigerung

Die gemeldete Zeichenfolge wurde an echter CAD-Geometrie reproduziert: ein Ring mit gültiger ebener oberer Bohrungsmündung und einer Verrundung bzw. Fase an der unteren Bohrungskante. Alle aktuellen Flächenlabels waren eindeutig. Blend-Flächennamen enthalten selbst ein `|`, etwa `F3:blend(F1:bottom|F2:side)`. Der vorherige Code trennte den gesamten Edge-Namen an jedem `|`, erzeugte dabei nicht existierende Flächenfragmente und meldete fälschlich Mehrdeutigkeit.

Die Korrektur behandelt aktuelle vollständige Flächennamen als ungeteilte Bezeichner. Eine Edge-Zuordnung wird nur akzeptiert, wenn genau eine vollständige Kombination aktueller Flächennamen passt. Dabei bleiben Unicode, verschachtelte Blend-Namen, ältere Blend-Schreibweisen und nummerierte Kanten erhalten. Ein vollständiger Rohname wird vor dem Entfernen eines `~number`-Kantensuffixes geprüft. Tatsächlich mehrdeutige Zuordnungen werden weiter abgelehnt. Die geometrische Öffnungsprüfung verwendet danach weiterhin analytische Ebenenwerte, keine Mesh-Normalen oder Mesh-Schwerpunkte.

Reproduktions- und Regressionstests bestätigen: oberer Eingang mit unterer Verrundung/Fase funktioniert; ein Blindlochboden mit einer entfernten koplanaren Stufe wird weiter vollständig zurückgenommen. Beide Varianten hinterlassen bei Erfolg genau ein modelliertes Thread-Feature und das zugehörige Cone-Feature. Die Kegelfläche ist analytisch 45°.

## Startende bei unterschiedlicher Tiefe

Der neue Hauptdialog besitzt **Top**, **Bottom** und **Picked end**. Top/Bottom werden aus Weltkoordinaten und der exakten vollständigen Zylinderextent bestimmt, unabhängig vom Vorzeichen der intern gespeicherten Achse. Bei nicht waagerechter Achse wird Z benutzt, sonst Y, dann X. Picked end behält die alte Nähe-zum-Klick-Logik. Das gewählte Ende wird über `from` ausdrücklich an den nativen Befehl übergeben.

Echte Host-Prüfungen mit Länge 5 mm und Klickpunkten unten:

| Ausgang | Top | Bottom |
|---|---|---|
| Zylinder Z=0..20 | Gewinde Z=15..20 | Gewinde Z=0..5 |
| Zylinder Z=0..5 | Gewinde Z=0..5 | Gewinde Z=0..5 |
| Zwei Löcher mit Mündung Z=20 und Tiefen 20/5 | Beide Gewinde Z=15..20 | Lang Z=0..5, kurz Z=15..20 |

Achsen mit umgekehrtem nativem Z-Vorzeichen, waagerechter X-Achse und negativer Y-Achse wurden ebenfalls anhand der resultierenden Weltkoordinaten geprüft. `External start override` erlaubt in einer gemischten Auswahl ein anderes Ende für außen; der Fall innen Top/außen Bottom mit Anlaufhilfe an einem gemeinsamen Körper wurde geprüft.

## Eine Aktion mit automatischer Seitenerkennung

Das Manifest enthält genau einen Eintrag `thread`, sichtbar als **Printable thread**. SolidCraft 0.42.0 würde auch Einträge ohne Menü-Slot im Plugin-Menü anzeigen; die früheren getrennten Manifest-Einträge sind daher ersetzt.

Die Innen-/Außenerkennung kommt aus dem nativen `ThreadInfo.internal` einer kurzzeitig kosmetischen Prüfung am tatsächlichen Zylinderdurchmesser. Diese Prüfung schneidet keine Geometrie und wird wieder aus der Timeline gelöscht. Damit werden auch gemischte Innen-/Außenauswahlen in einem gemeinsamen Aufruf unterstützt.

Eine gemischte Gruppe verwendet gemeinsame Nennmaße und Steigung sowie getrennte radiale Spielwerte. Bei automatischem Durchmesser dienen die gewählten Außenzylinder als gemeinsame Nennmaßreferenz. Das wurde mit einer Ø10,2-mm-Bohrung und einem Ø12-mm-Schaft geprüft: M12.7×1,75 innen und M12×1,75 außen. Mehrere unterschiedliche äußere Referenzdurchmesser in einer gemischten Gruppe werden abgelehnt, statt unpassende Partner zu erzeugen. Auch das kombinierte Spiel darf den radialen Eingriff nicht vollständig entfernen.

Alle Ziele werden in einer Host-Transaktion bearbeitet. Undo/Redo, geschlossene Körper, native modellierte Definitionen, Auswahlbereinigung und Fehler-Rollback wurden geprüft.

## Automatik im Dialog: konkrete Host-Grenze

**Ein echter Auto-Button, der Werte in den bereits geöffneten Dialog schreibt, ist in der Plugin-API von SolidCraft 0.42.0 nicht verfügbar.** Die WIT besitzt keine UI-Schnittstelle oder Feld-Callbacks. Die native Formularimplementierung kennt nur Zahlen, Ganzzahlen, Text, Checkboxen und feste Auswahllisten. Felder werden beim Öffnen aus statischen Manifestdefaults aufgebaut. Gastcode läuft erst bei Run; Ergebnisse werden nicht zurück in die Formulareingaben übernommen.

Belege: `crates/craft-plugin/wit/plugin.wit:1–54`, `crates/ui-egui/src/plugin_menu.rs:89–174`, `:593–644` und `:685–692`. Ein tatsächlicher Hosttest verweigert `ui@0.1` mit „needs ui 0.1, which this version of SolidCraft does not have“. Eine Manifest-`actions`-Deklaration wird ebenfalls verweigert.

0.3.0 bietet deshalb **Sizing mode = Auto** als unterstützte Alternative: Nennmaß, Regelsteigung und Spiel werden beim Ausführen berechnet. **Die explizite Längeneingabe bleibt dabei erhalten.** Die finale Komponente wurde sowohl mit Auto+Länge5 als auch Auto+`length=auto` geprüft. Es gibt keinen vorgetäuschten Auto-Vorbefüllungsbutton. Für einen echten solchen Button müsste der SolidCraft-Host erweitert werden.

Bei M60 schlägt die automatische ISO-Regelsteigung 5,5 mm vor. Für den erprobten Feingewindefall M60×3 daher Manual mit Pitch3 verwenden. Ein glatter Zylinder verrät keine gewünschte Feingewindesteigung. Das automatische innere Spiel ist der empirische 0,35-mm-Startwert, bei kleinen Steigungen auf die halbe native radiale Profiltiefe begrenzt. Eine universelle physische Passung wird daraus nicht abgeleitet.

## Parameter

Numerische Textwerte werden ausdrücklich als mm behandelt. Parameter und Längenausdrücke sind weiterhin möglich. Explizite Länge und Anlauftiefe bleiben native Expressions und können automatisch neu berechnen. Durchmesser, Steigung und Spiel werden bei Run ausgewertet und als feste Gewindebezeichnung gespeichert; für deren spätere Änderungen ist eine neue Plugin-Operation erforderlich. Die native Thread-Featuredefinition bietet keine getrennten D/P-Expressions. Diese Einschränkung wurde bereits mit Quellcode und tatsächlichen Neuberechnungen in 0.2 geprüft und bleibt unverändert.

## Validierung und Belege

- **40 Rust-Tests** einschließlich vollständiger Flächennamen, Startwahl mit Achsenvorzeichen, gemeinsamer Aktion, getrennten Spielwerten und Erhaltung einer expliziten Länge im Auto-Modus; Formatprüfung und Clippy mit `-D warnings` bestanden.
- **14 vollständige Laufzeitprüfungen** des neuen Ablaufs plus **6 gezielte Prüfungen der finalen Komponente** nach der lokal begrenzten Korrektur „Auto erhält explizite Länge“. Die jeweiligen Build-Belege werden getrennt gespeichert. Größen, Top/Bottom/Picked, mehrere Tiefen, Achsenvorzeichen, gemischte Partner, gemeinsamer Körper, Anlaufhilfe, Blend-Regression, Blindboden und Rollback wurden mit tatsächlichen CAD-Features geprüft.
- Zusätzlich reproduzierte Tests des ursprünglichen Fehlers in 0.2.0 und dessen lokalem Korrekturstand 0.2.1. 0.2.1 wurde als Zwischenstand getestet und nicht separat veröffentlicht; die Korrektur ist in 0.3 enthalten.
- **Laufende native GUI**: genau ein Ribbon-/Menüeintrag; gemischte Innen-/Außenauswahl, Länge5, innen Top/außen Bottom und beide Anlaufhilfen über den Dialog ausgeführt. Ein geschlossener Körper, ein gemeinsamer Undo-Schritt, anschließend Speichern als native `.sc`-Datei. GUI-Volumen 120073,4641646727 mm³.
- Endgültiges Paket nach Hinzufügen der Dokumentation über den Installer geprüft. Komponente und Manifest sind die verifizierten Bytes; Versionen 0.1.0 und 0.2.0 bleiben unverändert archiviert.

Rohdaten, Screenshots und reproduzierbare Skripte stehen unter `evidence/`, native Beispiele unter `examples/`. Getestet auf der offiziellen Linux-Binärdatei mit isoliertem Profil und Softwaregrafik, nicht auf dem CachyOS-Rechner des Anwenders. Es wurde kein neuer physischer Probedruck der Anlaufhilfe durchgeführt. Native Kernel- und Laufzeitgrenzen können weiterhin einen Aufruf verweigern; es werden dann keine Teiländerungen dieses Aufrufs übernommen.
