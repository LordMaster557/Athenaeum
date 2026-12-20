# Anleitung: Verknüpfungen zwischen Dokumenten

Stand 20.12.2026. Roadmap-Punkt D: Beziehungen zwischen Einträgen, gepflegt
in der Detail-Ansicht – der Index bleibt ruhig, die Verknüpfungen kommen von Hand.

## Was eine Verknüpfung ist

Eine Verknüpfung verbindet zwei Dokumente mit einer Art (Standard:
`verwandt`) und einer freien Notiz. Technisch ist sie eine Kante im
Graphen-Sinn – hier einfach die Beziehung selbst. **Sie gilt in beide
Richtungen:** Wer
A↔B verknüpft, sieht die Beziehung in beiden Detail-Ansichten; Dubletten in
irgendeiner Richtung lehnt der Server ab.

## Pflegen

1. Dokument öffnen (Detail-Säule rechts).
2. Abschnitt **Verknüpfungen**: vorhandene Verknüpfungen erscheinen als Chips mit
   Partner-Nummer und Titel; der Klick auf das × entfernt die Verknüpfung.
3. Neue Verknüpfung: im Feld **„Dokument suchen und verknüpfen"** ein paar
   Buchstaben des Titels tippen; unter dem Feld erscheinen die Treffer mit
   Nummer und Titel – ein Klick setzt die Verknüpfung. Die Dokument-ID (steht oben
   in derselben Säule) ist nur noch Behelf, falls ein Titel nicht auffindbar
   ist.

Die Treffersuche läuft über `/api/dokumente/titel?q=…` (Titel-Teilsuche,
höchstens zwölf Zeilen) und bewusst nicht über die Volltextsuche: beim
Verknüpfen will man Dokumente benennen, nicht Inhalte durchsuchen.

## Technik

- Tabelle `verknuepfung` in der Datenbank (von, zu, art, notiz, angelegt),
  Indizes auf beide Seiten; Löschen eines Dokuments nimmt seine Verknüpfungen mit.
- Endpunkte: `GET/POST /api/dokumente/{id}/verknuepfungen`,
  `DELETE /api/dokumente/{id}/verknuepfungen/{vid}`.
- Die Sicherung zieht die Tabelle mit: sie liegt in der Datenbank, und die
  Datenbank reist mit Archiv und Config in Sicherung und Migrations-Bündel.

## Ausblick

Spätere Stufen (Roadmap D, zweite Hälfte): Vorschlags-Queue kann Verknüpfungen
ebenfalls vorschlagen (z. B. gleicher Gegenüber oder ähnliche Hash-Nachbarn),
und die grafische Aufarbeitung zeichnet die Verknüpfungen ein. Bis dahin bleibt es
bei der Handarbeit – ehrlicher als halbe Automatik.