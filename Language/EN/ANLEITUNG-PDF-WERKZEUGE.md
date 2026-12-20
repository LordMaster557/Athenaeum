# Guide: PDF tools

As of 20 December 2026. Roadmap point F: cut pages out, reorder them and
string documents together – with `qpdf` on the server, the result as a new
document in the pipeline.

## The three tools

1. **Split:** enter a page range (`1-3`, `4-end`, `2-`) and split – from
   it arises a new document „… – pages 1-3".
2. **Rebuild:** enter a page list (`3,1,2`) – sorts, shortens or extends;
   the result is called „… – rebuilt".
3. **Merge:** in the field „Search more documents" type a title and click
   hits – every click hangs the number on (comma-separated, reorderable by
   hand), then **Merge**; the documents string themselves in this order
   into a „Merge (n documents).pdf".

All three run on PDFs; for other file formats the server calmly reports
that the tools only work on PDFs.

## Basic idea

The **original stays untouched**: every tool produces its own document
with its own hash, its own text layer, its own rules and its own
suggestions. Duplicates are recognised by the pipeline anyway – whoever
runs the same cutting tool twice gets the existing document back.

## Technique

- Endpoints: `POST /api/pdf/teilen`, `POST /api/pdf/umbauen`,
  `POST /api/pdf/zusammenfuehren` (JSON with `id`/`seiten` resp. `ids`).
- Under the hood: `qpdf --empty --pages <file[n] [pages]> -- <target>`;
  the target bytes go directly into `ingest::ingest`.
- Working files lie in the server's temp folder and are removed after the
  ingest.
- Prerequisite on the server: `qpdf` (Debian/Raspberry Pi:
  `sudo apt-get install -y qpdf`; Windows development: via choco/scoop or
  the installer package).

## Interface

The detail column shows the section **PDF tools** only for PDFs: field for
pages (split/rebuild share the field), field for merge IDs, and two
confirmations per tool run. The new documents appear after refreshing the
list.

## Outlook

Later stage: preview of page counts before the cut (qpdf can deliver the
page count) and a page-thumbnail strip for selection per click instead of
per number entry. Until then: number field, honest and exact.