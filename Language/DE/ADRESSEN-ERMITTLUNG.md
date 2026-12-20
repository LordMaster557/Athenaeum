# Mail-Adressen ermitteln – Rezept für Nachbauten (Outlook & Co.)

Die Mail-Leiste zeigt Menschen Adressen, keine technischen Ordnernamen
(`imap.gmail-2.com`). Woher die Adresse kommt und wie man das Prinzip auf
andere Mail-Programme überträgt – hier festgehalten.

## Grundidee

Die eigene Adresse steht **in den Mails selbst**, nicht in der Konto-Konfiguration:

- **Eingehende Mails** nennen die eigene Adresse im `To:`-Feld.
- **Gesendete Mails** (Sent/Gesendet) nennen sie im `From:`-Feld.
- Konto-Konfigurationen enthalten dagegen oft Aliasse, Anzeigenamen oder
  Server-Kürzel – tauglich als Anzeige ist das selten.

## Thunderbird-Rezept (Athenaeum-Helper, `tbtest.rs`)

1. **Ablage:** `Profil/ImapMail/<konto>/…`. Mehrere Konten auf demselben
   Server bekommenSuffixe (`imap.gmail-1.com`); der Ordnername ist daher
   nur ein technischer Name, keine Adresse.
2. **Ordner-Priorität:** erst `INBOX`, dann Sent-Ordner, dann beliebige
   andere Ordner – so findet man die Adresse auch bei vollen Inboxen.
3. **Lesefenster gestuft:** vom Dateiende 256 KB → 8 MB → ganze Datei.
   Riesige Anhänge können den letzten Mail-Trenner weit nach hinten
   schieben; ein starres Fenster bleibt sonst leer aus.
4. **Mbox-Trenner:** Zeilen, die mit `From ` beginnen, markieren den Start
   einer Mail. Die **letzten fünf** Mails werden herangezogen.
5. **Adress-Zugriff:** pro Mail die erste Adresse aus `To:` (eingehende)
   bzw. `From:` (gesendete), per Zeichenlauf gesucht (Local-Part-Zeichen,
   `@`, Domain-Zeichen, Punkt in der Domain verlangt) – bewusst ohne
   Regex-Abhängigkeit.
6. **Mehrheitsentscheid:** gewinnt die Adresse, die am häufigsten unter den
   fünf Mails vorkommt. Grund: Die *erste* Adresse einer
   Mehr-Empfänger-Zeile kann eine Verteilerliste oder ein
   Noreply-Konto sein (`Strata@noreply.github.com` hat uns bei den Tests
   einmal täuschen wollen); die eigene Adresse steht dagegen in jeder
   eingehenden Mail.
7. **Fallback:** ist nichts ermittelbar, steht im Chip der Ordnername.
   Der Import läuft trotzdem – die Adresse ist Anzeige, keine Bedingung.

## Übertragung auf Outlook und andere Programme

- **Outlook (.pst/.ost):** keine Klartext-Dateien, direkte Dateselektüre
  funktioniert nicht. Zwei Wege:
  - **COM (Windows, Outlook installiert):** `Outlook.Application`-Objekt →
    Namespace → `GetDefaultFolder` (Inbox / SentItems) → `Items` →
    letzte Treffer; Adresse aus `To:` bzw. `SenderEmailAddress`. Dasselbe
    Mehrheitsrezept über fünf Mails anwenden.
  - **Microsoft Graph (ohne Outlook-Installation):**
    `mailFolders/inbox/messages?$top=5` bzw. SentItems; Felder
    `toRecipients` / `from` auswerten, gleich voten.
- **Andere mbox-basierte Programme:** identisch zum Thunderbird-Rezept
  (mbox-Format, `From `-Trenner, gestufte Fenster, Mehrheitsentscheid).
- **IMAP-kompatible Server ohne Client:** Liste der Ordner per IMAP,
  letzte 5 Mails per FETCH (BODY[HEADER.FIELDS (TO FROM)]) – gleiches Votum.

## UI-Verhalten der Leiste (Mitgelesen beim Feilen)

- **Chip-Breite richtet sich nach dem Namen** (`flex:0 0 auto`,
  Obergrenze 420 px, Auslassungspunkte bei sehr langen Namen).
- **Umbruch:** `flex-wrap:wrap` – wird die Fensterbreite erreicht, geht
  die nächste Reihe **unter** der aktuellen weiter; nichts läuft nach
  rechts weg und nichts scrollt seitlich.
- **Klick-Logik:** Klick auf einen Chip begrenzt die Ansicht auf dieses
  Konto; erneuter Klick auf denselben Chip hebt wieder auf.
- **Quelle:** das Quellen-Label (`✉ Thunderbird`) sitzt fest links vor
  den Chips; künftige Quellen (z. B. Outlook) bekommen je eine eigene
  Leiste darunter.