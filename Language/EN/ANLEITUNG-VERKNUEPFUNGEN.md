# Guide: Links between documents

As of 20 December 2026. Roadmap point D: relations between entries,
maintained in the detail view – the index stays quiet, the links come by
hand.

## What a link is

A link connects two documents with a kind (default: `verwandt`) and a free
note. Technically it is an edge in the graph sense – here simply the
relation itself. **It counts in both directions:** Whoever
links A↔B sees the relation in both detail views; duplicates in
any direction the server rejects.

## Maintaining

1. Open document (detail column on the right).
2. Section **Links**: existing links appear as chips with
   partner number and title; the click on the × removes the link.
3. New link: in the field **„Search a document and link it"** type a few
   letters of the title; below the field the hits appear with
   number and title – one click sets the link. The document ID (shown above
   in the same column) is only a fallback in case a title is not findable.

The hit search runs over `/api/dokumente/titel?q=…` (title partial search,
at most twelve rows) and deliberately not over the full-text search: when
linking one wants to name documents, not to search contents.

## Technique

- Table `verknuepfung` in the database (von, zu, art, notiz, angelegt),
  indexes on both sides; deleting a document takes its links with it.
- Endpoints: `GET/POST /api/dokumente/{id}/verknuepfungen`,
  `DELETE /api/dokumente/{id}/verknuepfungen/{vid}`.
- The backup pulls the table along: it lies in the database, and the
  database travels with archive and config into backup and migration bundle.

## Outlook

Later stages (roadmap D, second half): the suggestion queue can also
suggest links (e.g. same counterpart or similar hash neighbours),
and the graphical workup draws the links in. Until then it stays
with the handwork – more honest than half-automatic.