//! SQLite-Anbindung: Schema anlegen und bereitstellen.

use anyhow::Context;
use rusqlite::Connection;

const SCHEMA: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS dokument (
    id          INTEGER PRIMARY KEY,
    titel       TEXT NOT NULL,
    erstellt    TEXT,                -- Dokumentdatum (ISO)
    angelegt    TEXT NOT NULL DEFAULT (datetime('now')),
    typ_id      INTEGER REFERENCES dokument_typ(id),
    inhalt      TEXT,                -- OCR-Volltext
    archiv_pfad TEXT NOT NULL,
    sha256      TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS dokument_typ (
    id    INTEGER PRIMARY KEY,
    name  TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS tag (
    id    INTEGER PRIMARY KEY,
    name  TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS dokument_tag (
    dokument_id INTEGER NOT NULL REFERENCES dokument(id) ON DELETE CASCADE,
    tag_id      INTEGER NOT NULL REFERENCES tag(id)      ON DELETE CASCADE,
    PRIMARY KEY (dokument_id, tag_id)
);

-- Stichworte je Dokument (editierbar in der Vorschau).
CREATE TABLE IF NOT EXISTS dokument_stichwort (
    dokument_id INTEGER NOT NULL REFERENCES dokument(id) ON DELETE CASCADE,
    wort        TEXT NOT NULL,
    PRIMARY KEY (dokument_id, wort)
);

-- Auto-Regeln / späteres LLM: Vorschläge, die der Nutzer annimmt oder ablehnt.
CREATE TABLE IF NOT EXISTS vorschlaege (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    dokument_id  INTEGER NOT NULL REFERENCES dokument(id) ON DELETE CASCADE,
    typ_id       INTEGER REFERENCES dokument_typ(id),
    tag_ids      TEXT NOT NULL DEFAULT '',
    begruendung  TEXT NOT NULL DEFAULT '',
    status       TEXT NOT NULL DEFAULT 'offen'
);

-- Volltextsuche (Phase 1)
CREATE VIRTUAL TABLE IF NOT EXISTS dokument_fts USING fts5(
    titel, inhalt, content='dokument', content_rowid='id'
);

CREATE TRIGGER IF NOT EXISTS dokument_ad AFTER INSERT ON dokument BEGIN
    INSERT INTO dokument_fts(rowid, titel, inhalt) VALUES (new.id, new.titel, new.inhalt);
END;
CREATE TRIGGER IF NOT EXISTS dokument_au AFTER UPDATE OF titel, inhalt ON dokument BEGIN
    INSERT INTO dokument_fts(dokument_fts, rowid, titel, inhalt) VALUES ('delete', old.id, old.titel, old.inhalt);
    INSERT INTO dokument_fts(rowid, titel, inhalt) VALUES (new.id, new.titel, new.inhalt);
END;
CREATE TRIGGER IF NOT EXISTS dokument_lo AFTER DELETE ON dokument BEGIN
    INSERT INTO dokument_fts(dokument_fts, rowid, titel, inhalt) VALUES ('delete', old.id, old.titel, old.inhalt);
END;

INSERT OR IGNORE INTO dokument_typ (name) VALUES ('Rechnung'), ('Vertrag'), ('Bank'), ('Versicherung'), ('Sonstiges');

-- Bekannte Mail-Konten (Name + ermittelte Adresse), unabhängig davon, ob
-- schon Dokumente vorliegen: die Mail-Leiste zeigt jedes bekannte Konto.
CREATE TABLE IF NOT EXISTS mail_konten (
    konto TEXT PRIMARY KEY,
    addy  TEXT NOT NULL DEFAULT ''
);

-- Die Ordnerstruktur je Konto (vom Runner gemeldet), damit die Sidebar
-- auch Konten mit noch nicht importierten Mails vollständig zeigt.
CREATE TABLE IF NOT EXISTS mail_ordner (
    konto  TEXT NOT NULL,
    ordner TEXT NOT NULL,
    PRIMARY KEY (konto, ordner)
);

-- Verknuepfungen Dokument <-> Dokument (Roadmap D): Beziehungen zwischen
-- Eintraegen, gepflegt ueber die Detail-Ansicht; beide Richtungen zaehlen
-- als eine Kante.
CREATE TABLE IF NOT EXISTS verknuepfung (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    von      INTEGER NOT NULL REFERENCES dokument(id) ON DELETE CASCADE,
    zu       INTEGER NOT NULL REFERENCES dokument(id) ON DELETE CASCADE,
    art      TEXT NOT NULL DEFAULT 'verwandt',
    notiz    TEXT NOT NULL DEFAULT '',
    angelegt TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX IF NOT EXISTS idx_verknuepfung_von ON verknuepfung(von);
CREATE INDEX IF NOT EXISTS idx_verknuepfung_zu ON verknuepfung(zu);
"#;

pub fn oeffnen_und_schema(db_pfad: &std::path::Path) -> anyhow::Result<Connection> {
    let conn = Connection::open(db_pfad)
        .with_context(|| format!("SQLite kann nicht geoeffnet werden: {}", db_pfad.display()))?;
    conn.execute_batch(SCHEMA)
        .context("Datenbankschema konnte nicht angelegt werden")?;
    // Migration: KI-Vorschläge tragen ihre Stichworte sauber in eigener Spalte mit.
    let hat_spalte: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('vorschlaege') WHERE name = 'stichworte'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false);
    if !hat_spalte {
        conn.execute(
            "ALTER TABLE vorschlaege ADD COLUMN stichworte TEXT NOT NULL DEFAULT ''",
            [],
        )
        .context("Spalte stichworte konnte nicht angelegt werden")?;
    }
    // Migration: imported Mails tragen Herkunft und Konto in eigenen Spalten,
    // damit die Navigation sie nach Konten sortieren kann.
    for (spalte, def) in [
        ("herkunft", "TEXT NOT NULL DEFAULT 'datei'"),
        ("mail_konto", "TEXT NOT NULL DEFAULT ''"),
        ("mail_ordner", "TEXT NOT NULL DEFAULT ''"),
        ("mail_quote", "TEXT NOT NULL DEFAULT ''"),
        ("mail_addy", "TEXT NOT NULL DEFAULT ''"),
    ] {
        let vorhanden: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('dokument') WHERE name = ?1",
                [spalte],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);
        if !vorhanden {
            conn.execute(
                &format!("ALTER TABLE dokument ADD COLUMN {spalte} {def}"),
                [],
            )
            .with_context(|| format!("Spalte {spalte} konnte nicht angelegt werden"))?;
        }
    }
    Ok(conn)
}