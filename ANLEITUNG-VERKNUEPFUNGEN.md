# Anleitung: Verknüpfungen zwischen Dokumenten

Stand 20.12.2026. Roadmap-Punkt D: Beziehungen zwischen Einträgen, gepflegt
in der Detail-Ansicht – der Index bleibt ruhig, die Kanten kommen von Hand.

## Was eine Verknüpfung ist

Eine Kante zwischen zwei Dokumenten mit einer Art (Standard: `verwandt`)
und einer freien Notiz. **Eine Kante gilt in beide Richtungen:** Wer
A↔B verknüpft, sieht die Beziehung in beiden Detail-Ansichten; Dubletten in
irgendeiner Richtung lehnt der Server ab.

## Pflegen

1. Dokument öffnen (Detail-Säule rechts).
2. Abschnitt **Verknüpfungen**: vorhandene Kanten erscheinen als Chips mit
   Partner-Nummer und Titel; der Klick auf das × entfernt die Kante.
3. Neue Kante: Ziel-Dokument-ID eintragen (steht oben in derselben Säule als
   „Dokument-ID") und **Verknüpfen** drücken.

Die IDs sind bewusst Nummern: sie sind eindeutig, kurz und stehen schon im
Detail-Kopf – keine Suchmaschinung, die erst gesucht werden müsste.

## Technik

- Tabelle `verknuepfung` in der Datenbank (von, zu, art, notiz, angelegt),
  Indizes auf beide Seiten; Löschen eines Dokuments nimmt seine Kanten mit.
- Endpunkte: `GET/POST /api/dokumente/{id}/verknuepfungen`,
  `DELETE /api/dokumente/{id}/verknuepfungen/{vid}`.
- Die Sicherung zieht die Tabelle mit: sie liegt in der Datenbank, und die
  Datenbank reist mit Archiv und Config in Sicherung und Migrations-Bündel.

## Ausblick

Spätere Stufen (Roadmap D, zweite Hälfte): Vorschlags-Queue kann Kanten
ebenfalls vorschlagen (z. B. gleicher Gegenüber oder ähnliche Hash-Nachbarn),
und die grafische Aufarbeitung zeichnet die Kanten ein. Bis dahin bleibt es
bei der Handarbeit – ehrlicher als halbe Automatik.