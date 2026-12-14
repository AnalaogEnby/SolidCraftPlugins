# Printable Threads 0.3.0 für SolidCraft 0.42.0

## Installieren

Die ZIP von unserer Download-Seite laden und in SolidCraft über **Plugins →
Install plugin…** installieren. Die vorhandene Version ersetzen und SolidCraft
anschließend einmal neu starten. Vorhandene Gewindefeatures behalten ihre Werte.

## Ein Menüeintrag für innen und außen

1. Eine oder mehrere zylindrische Flächen auswählen, maximal 32. Gemischte Innen-
   und Außenflächen sind möglich.
2. **Printable thread** öffnen. Der native CAD-Evaluator erkennt die Seite jeder
   Fläche automatisch.
3. Nennmaß, Steigung, Länge und Spiel einstellen; Startende ausdrücklich wählen.
4. Optional die 45°-Anlaufhilfe einschalten, dann **Run**.

Alle Zieloperationen gehören zu einem gemeinsamen Undo-Schritt. Ein Fehler nimmt
auch bereits berechnete Zieloperationen dieses Aufrufs zurück.

## Start bei unterschiedlich tiefen Bohrungen

**Start end = Top** ist jetzt der Standard. Bei senkrechten Zylindern ist das
jeweils das Ende mit höherer Welt-Z-Koordinate. Bottom wählt das andere Ende.
Picked end verwendet wie bisher den dem Klickpunkt näheren Endpunkt.

Bei waagerechter Achse wird die höhere Y-Koordinate benutzt, bei einer ebenfalls
zu Y senkrechten Achse die höhere X-Koordinate. Die Definition ist unabhängig vom
Vorzeichen der intern gespeicherten Zylinderachse.

Beispiel: Zylinder von Z=0 bis 20 und von Z=0 bis 5, Gewindelänge jeweils 5:

| Start | Langer Zylinder | Kurzer Zylinder |
|---|---|---|
| Top | Z=15 bis 20 | Z=0 bis 5 |
| Bottom | Z=0 bis 5 | Z=0 bis 5 |

Wenn stattdessen beide Bohrungen bei Z=20 münden und 20 bzw. 5 mm tief sind,
liegen beide Top-Gewinde bei Z=15 bis 20. Der Klickpunkt darf die ausdrückliche
Top-/Bottom-Wahl nicht umkehren.

**External start override** kann für Außengewinde ein anderes Ende bestimmen.
Für dein Bauteil mit Innengewinde oben und Außengewinde unten:

- **Start end: Top**
- **External start override: Bottom**

Mit einer Anlaufhilfe muss das gewählte Ende offen/frei sein. Ein Blindlochboden
wird weiterhin abgelehnt. Ohne Anlaufhilfe kann Bottom auch ein begrenztes Gewinde
am unteren Ende erzeugen, soweit der native Gewindebefehl die Geometrie zulässt.

## Passende Innen- und Außengewinde

In einer gemischten Auswahl werden gemeinsame Nennmaße und Steigung verwendet.
Die Spielwerte sind getrennt:

| Feld | Dein M60×3-Fall |
|---|---|
| Sizing mode | Manual |
| Nominal diameter | `60` |
| Pitch | `3` |
| Thread length | gewünschte Länge, z. B. `5` oder `20` |
| Internal radial clearance | `0.35` |
| External radial clearance | `0` |

Das Ergebnis ist innen **M60.7x3**, außen **M60x3**, entsprechend deinem erprobten
radialen Zusatzspiel. Bei `diameter=auto` in gemischter Auswahl wird der gemeinsame
Nenndurchmesser vom Außenzylinder übernommen. So kann eine kleinere Kernbohrung
zum selben Nenngewinde gehören. Mehrere äußere Referenzdurchmesser müssen dabei
übereinstimmen; eine gemischte Gruppe ist für ein gemeinsames Nennmaß gedacht.

## Automatische Werte im Hauptdialog

**Sizing mode = Auto** berechnet Nenndurchmesser, Regelsteigung und Spiel beim
Klick auf Run. **Thread length bleibt wie eingegeben**: Auch im Auto-Modus ist
also eine Begrenzung auf 5 mm möglich. `length=auto` nimmt die ganze Fläche.
In Manual können einzelne Maßfelder weiterhin `auto` enthalten.

Wichtig: Ein echter **Auto-Button, der den bereits geöffneten Dialog vorbefüllt,
ist mit der Plugin-API von SolidCraft 0.42.0 nicht möglich**. Gastcode startet erst
bei Run; Feld-Callbacks oder eine eigene Plugin-Oberfläche fehlen. Der Auto-Modus
ist eine unterstützte Alternative, aber kein Vorbefüllen. Dafür müsste SolidCraft
selbst erweitert werden.

Aus glatten Flächen kann die gewünschte Steigung nicht erkannt werden. Auto
verwendet eine ISO-Regelsteigung. **M60 ergibt dabei 5,5 mm; für M60×3 Manual mit
Pitch `3` benutzen.** Bei reiner Innenauswahl setzt die automatische Durchmesserwahl
ein nominales Ausgangsmaß voraus; die Absicht hinter einer Kernbohrung bleibt
sonst unbekannt.

Das automatische innere Spiel beginnt bei 0,35 mm und wird bei kleinen Steigungen
auf die halbe radiale Profiltiefe begrenzt. Es ist ein geometrisch begrenzter
PLA-Startwert, keine garantierte Druckpassung. Physisch erprobt sind bisher nur
deine M60×3-PLA-Teile mit horizontalen Druckachsen.

## Parameter und Ausdrücke

Alle Text-Maßfelder akzeptieren Zahlen in mm, Parameter oder Längenausdrücke, zum
Beispiel `GewindeLaenge`, `GewindeLaenge / 2` oder `0.35 mm` (Dezimalpunkt).

- Explizite Länge und Anlauftiefe bleiben nativ verknüpft und berechnen sich bei
  Parameteränderungen neu.
- Durchmesser, Steigung und Spiel werden beim Ausführen ausgewertet. Die native
  Gewindebezeichnung bleibt danach fest; bei Änderungen diese Operation neu erzeugen.
- Auto-Werte entstehen beim Run und sind ebenfalls keine dauerhafte Größenregel.

## Behobener Anlauf-Fehler

0.2.0 konnte bei Fasen/Verrundungen im Körper fälschlich melden, die Zylinder-
Grenznamen seien mehrdeutig. Interne Blend-Namen enthalten selbst `|`; dieser
Inhalt wurde falsch getrennt. 0.3.0 berücksichtigt vollständige aktuelle Namen.
Die Öffnungsprüfung bleibt aktiv; tatsächliche Mehrdeutigkeit und blinde Enden
werden nicht ungeprüft akzeptiert.
