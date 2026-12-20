# UI-Vertrag von Athenaeum

Dieser Vertrag hält fest, wie die Weboberfläche aussieht und funktioniert –
**die Windows-App muss dieselbe Designsprache und dieselben Antworten auf
Bedienung bieten** (WebView oder native Umsetzung nach diesem Bild).
Verabschiedet am 19.12.2026 nach mehreren Gestaltungs- und Layout-Runden.

## 1. Designsprache

- Glas-Karten auf dunklem Grund (Plum-Nacht – im deutschen Fließtext:
  Pflaume), Akzent in Gold (`--akzent`),
  Haarlinien-Ränder, dezenter Licht-Sweep (`glas-lauf`) auf Karten und Kopf
- Sekundäre Aktionen als Mini-Chips/Icon-Knöpfe (`button.mini`), destruktive
  Aktionen als `gefahr`-Knöpfe, ruhige Aktionen als `sekundaer`
- Sichtbarer Fokus (`:focus-visible`), Auswahl Hervorhebung (`::selection`),
  schmale, gold angedeutete Scrollbalken
- Keine rein dekorativen Sprünge: Typografie bleibt Inter/System, Zeilenhöhen
  ruhig und lesbar

## 2. Dialoge und Rückfragen – keine Browser-Popups

| Anlass | Lösung |
|---|---|
| Freitext-Eingabe (Umbenennen, Zusammenlegen …) | `eingabeDialog()` – Glas-Karte, Enter bestätigt, Esc/Klick daneben bricht ab |
| Rückfrage vor löschartigen Schritten | `bestaetigung()` – Glas-Karte mit Frage, „Löschen"- und „Abbrechen"-Knopf |
| Hinweise und Fehlermeldungen | `hinweis()` – Haus-Toast unten rechts, mit Schließen-Kreuz |

`confirm()`, `prompt()` und `alert()` sind im Code verboten (Lint-Gedanke:
grep nach `confirm(` liefert nur Kommentare).

## 3. Layout-Vertrag

- **App-Rahmen:** der Hauptbereich ist begrenzt und rollt nur, wenn Inhalt
  über den Rand laufen würde; die Seite selbst bleibt ruhig
- **Sidebar (Bereiche/Typen):** bleibt oben verankert (sticky), bekommt einen
  eigenen Scrollbalken, sobald die Liste länger als der Raum ist;
  Verwalten-Modus mit Mini-Icon-Köpfen (✎  ⇆ ✕)
- **Vorschläge-Karte:** wächst mit dem Inhalt, **bewusst ohne inneren
  Scrollbalken** (Fehlerhistorie 19.12.: aufpoppender/verschwindender Balken
  beim Hovern); höchstens vier Vorschläge stehen inline, der Rest wartet
  hinter „Alle … zeigen"/„Weniger zeigen" – die Seite rollt wie üblich
- **Dokumentenliste:** bewusst lang (clamp 960–1600 px je nach Fensterhöhe),
  eigener Scrollbalken für die Zeilen; die Scroll-Länge des Hauptfensters
  richtet sich nach dieser Liste bzw. der Bereichsliste
- **Vorschaufenster (Detail):** wächst mit dem Inhalt – keine Viewport-Kappe,
  kein internes Scrollfenster; die Knöpfe „Original öffnen / Löschen /
  Schließen" schließen direkt an den Inhalt an; beim Öffnen rollt das
  Hauptfenster sanft zur Karte (`scrollIntoView`)
- **Responsive:** Spalten wachsen mit der Fensterbreite (Rahmen bis 1560 px,
  Vorschauspalte clamp 300–420 px); unter 900 px stapelt sich alles und die
  Seite rollt natürlich
- **Greifzone und Scrollbalken:** rechts ein Rand von 34 px; die Balken sind
  schlanke goldene Pillen (10-px-Spalte, ~6 px sichtbar, runde Enden,
  sanfter Hover-Übergang) als eigene Webkit-Regeln – die Standard-Property
  `scrollbar-width` bleibt bewusst weg, damit Chrome/Edge nicht auf den
  auto-hide-Overlay des Betriebssystems wechseln (Fehlerhistorie 19.12.)

## 4. Ein-Knopf-Automatik (App-Akzeptanzkriterium)

Der Mail-Weg muss sich im Betrieb wie ein einziger Knopf anfühlen:

- **Ein Knopfdruck** („Mails abrufen") löst den kompletten Ablauf aus –
  Auftrag, Thunderbird-Lesen, Lieferung, Einzug, Ergebnis-Meldung in der
  App-Oberfläche. Kein Terminal, kein `cargo`, kein manuelles Starten des
  Helpers; die App trägt den Runner in sich.
- **Sichtbarer Fortschritt:** der Knopf zeigt, was gerade passiert (liest,
  liefert, übernimmt), und meldet Zahlen am Ende – dieselbe Semantik wie
  die Queue heute, nur ohne Zwischenhände.
- **Im Fehlerfall:** bleibt ein Schritt aus (Thunderbird zu, Ordner fehlt),
  sagt die App klar warum – der Auftrag geht dabei nicht verloren (Queue).
- Der heute nötige Helper (`tbtest --helper`) ist ausdrücklich nur die
  **Brücke bis zur App**; sobald die App den Runner trägt, tritt er zurück.

## 5. Mail-Leiste und kontextabhängige Sidebar (Stand 19.12.)

- **Zweispalter-Layout:** links das Quellen-Label („✉ Thunderbird", 200-px-
  Spalte, größer und fetter als die Chips), dann ein goldener Trenner über
  die volle Leistenhöhe, rechts die Postfächer-Chips in einer eigenen,
  umbruchfähigen Spalte – umgebrochene Zeilen bleiben rechts der Trennlinie.
- **Chips:** Breite richtet sich nach dem Namen (max. 420 px, Auslassung
  bei sehr langen); Beschriftung die Konten-Adresse, notfalls der
  Kontenname; Klick begrenzt die Ansicht auf das Konto, erneuter Klick hebt
  auf. Der Knopf „Mails abrufen" bleibt immer sichtbar (Queue-Auslöser,
  unabhängig von einer direkten IMAP-Konfiguration).
- **Kontext-Sidebar:** Ist ein Konto gewählt, werden die „Bereiche" zu den
  **Ordnern dieses Kontos** (Vereinigung aus Dokumenten und der vom Helper
  gemeldeten Thunderbird-Struktur, Zähler inklusive; leere Ordner stehen mit
  0 dabei). Verwalten/Neuanlage entfallen im Mail-Kontext. „Alle Dokumente"
  setzt Konto- und Ordnerfilter zurück.
- **Gruppen-Liste:** Im Mail-Kontext steht die Dokumentenliste alphabetisch
  nach Ordnern gruppiert (Zähler in der Kopfzeile), Anhänge inklusive;
  jeder Eintrag trägt den Chip „✉ Mail".

## 6. Für die Windows-App

- WebView-Variante: dieselbe `index.html` bzw. dieselben CSS-Variablen
  verwenden, damit Vertrag und Look garantiert synchron bleiben
- Native Variante: diese Punkte als Akzeptanzkriterien führen (Dialogkarte,
  Toast, fünf Vorschläge, lange Liste, Inhaltswachstum der Vorschau,
  Responsive-Verhalten)
- **Fenster (Entscheid 20.12.):** skalierbares Fenster in derselben
  Designsprache; Tray-Präsenz mit denselben Icons und Schriftbild
  (EB Garamond/Inter, Gold-Akzent)
- **Menüband oben (Entscheid 20.12.):** Kontextmenüband wie im Web, ergänzt
  um Konfiguration und Hilfe: Drucker/Scanner einrichten (siehe
  ANLEITUNG-SCANNER.md, bewusst ohne Herstellertreiber), Postfächer und
  Mail-Konten (IMAP bzw. Thunderbird-Runner), G-Mail-Wege, sowie Hilfe
  inklusive der Dokus (ANLEITUNG-*, ADRESSEN-ERMITTLUNG, UI-Vertrag)
- **Ein-Knopf-Prinzip:** derselbe Knopf „Mails abrufen" mit derselben
  Queue-Semantik; der in der App wohnende Runner (Crate
  `athenaeum-runner`) arbeitet den Auftrag ab, der Konsolen-Helfer tritt
  zurück (siehe §4)