# STL2SKETCH – Anleitung

Mit STL2SKETCH machst du aus einer ebenen Seite einer importierten STL eine Skizze, die genau
auf dieser Seite liegt. Daran kannst du weitermodellieren, zum Beispiel etwas anextrudieren.

## Installieren

1. In SolidCraft (ab **0.67.0**) **File › Plugins…** öffnen und **Install plugin…** wählen.
2. `solidcraft-stl2sketch-0.1.0.zip` auswählen und die Freigabe bestätigen.
3. Im Model-Tab erscheint unter **Plugins** der Knopf **STL to sketch**.

## Benutzen

1. STL einfügen (**Insert › Mesh** bzw. Datei importieren).
2. **STL to sketch** anklicken.
3. Eine ebene Seite der STL anklicken, am besten etwa in ihrer Mitte.
4. Optional einen Namen für die Skizze eingeben. **Section depth** (Schnitttiefe) auf 0,02 mm lassen.
5. **Create sketch** drücken.

Es entsteht eine Skizze „STL2SKETCH <Körpername>“ auf der Seite. Ihre Normale zeigt aus dem
Material heraus: Ein Extrudieren in positiver Richtung baut also an die STL an. Rückgängig macht
alles ein einziges Undo.

## Gut zu wissen

- Die Kontur ist der Schnitt der STL knapp unter der Seite, mit Linien und Bögen angenähert.
  Bei senkrechten Wänden ist das genau die Kontur der Seite; Fasen oder Schrägen verschieben
  sie um etwa die Schnitttiefe.
- Alles, was in dieser Ebene liegt, kommt in die Skizze, nicht nur die angeklickte Fläche.
- Die Skizze ist normale, freie Geometrie und folgt der STL nicht, wenn diese ersetzt wird.
- Klickst du zu nah an eine Kante oder auf eine gewölbte Stelle, bricht das Plugin mit einer
  Meldung ab und ändert nichts.
- Bei groben Scan-Meshes kann eine etwas größere Schnitttiefe (z. B. 0,2 mm) helfen.
- Eine ebene Fläche eines normalen Volumenkörpers geht auch: Dann entsteht direkt eine Skizze
  auf der Fläche mit projizierten Kanten.
