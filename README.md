# Kartoteka

A plain-file reference manager and PDF/EPUB library for writing in Typst. Part of the
**Fond** suite (with Zerkalo, the Typst writing app, and Skrizhal). Documents open in
[Pereplyot](https://github.com/calstfrancis/pereplyot), the PDF/EPUB reader. Kartoteka
(Картотека) is the card catalogue: the inventory that lets you find anything in the fond.

**Plain files are the source of truth.** Your library is Hayagriva YAML, Markdown notes,
and JSON annotation sidecars in a git repo — human-readable, editable in `vim`, with no
opaque database. The search index and metadata cache are disposable and rebuild from the
files with one command. `library.yml` is regenerated on every write, so
`#bibliography("library.yml")` in Typst is always current.

> Status: **0.21.0 "Spoken Index"**. A full GTK4/libadwaita desktop app (`kartoteka-gtk`)
> ships alongside the headless CLI (`kartoteka`), distributed as a flatpak — see **Install**
> below. `CHANGELOG.md` is the record of what has shipped; `docs/UX-REVIEW.md` is the current
> list of what to improve next.

## Features

- A plain-file library — Hayagriva YAML entries, Markdown notes — that lives in a git
  repository and stays readable without Kartoteka.
- Multiple notes per entry — a primary note plus any number of lighter child notes, each
  listed by a title derived from its own first line and indexed for search individually —
  plus standalone notes not attached to any entry (hamburger menu → "Standalone notes…").
  All note editors autosave as you type; nothing is lost by closing the dialog.
- A sortable spreadsheet view of your entries, with optional columns for tags,
  status, and any custom field you define; drag-to-reorder columns and bulk actions
  (tag/collection/delete) across a multi-selection.
- A Bookshelf view — a cover-grid alternative to the spreadsheet, showing just your book
  entries with cover art (fetched by ISBN from OpenLibrary and cached locally) and a
  reading-status badge, for when Kartoteka is doing double duty as a reading tracker.
- Import from Zotero, Mendeley or EndNote (BibTeX/Better BibTeX, RIS or CSL JSON exports, plus
  the Zotero SQLite store for collections and notes), or add a reference by pasting a DOI, link,
  ISBN or BibTeX record, or by searching a title. Drop a PDF or EPUB in and it identifies itself.
- Paste a link to a podcast episode, radio interview, or video and it comes in as one, ready to
  cite: show or channel, host or interviewer, the person interviewed, date, and running time.
  Kartoteka reads the page's structured data (schema.org JSON-LD and microdata, which covers
  YouTube and most podcast platforms) and CBC's player data. When the host and guest are worked
  out from the episode's description instead, the new entry opens so you can check them.
- Podcast episodes, interviews, TV/video episodes, videos and audio recordings are item types
  of their own, with Interviewer and Running time fields, so they cite correctly in Chicago,
  APA, MLA and SBL (e.g. "Hao, Karen. "Empire of AI." Interview by Nahlah Ayed. *Ideas*. CBC
  Radio, 2026. 54:00.").
- The full Zotero/Mendeley field set: series and number in series, edition, short title and
  journal abbreviation, number of volumes and pages, original publication, language,
  ISSN/PMID/PMCID/arXiv, archive and call number, access date, Extra and abstract. All of them
  are stored as plain Hayagriva, so they print in citations. The form shows what the kind of
  work needs plus anything with a value; "All fields" shows the rest. Imports from Zotero,
  Mendeley and BibTeX, and DOI and ISBN lookups, fill them in.
- A creator can hold several roles in one row (say, Editor and Commentator), including Series
  Editor.
- Zotero's item types: magazine and newspaper articles, encyclopedia entries, preprints, letters,
  presentations, lecture slides (with the course, and the week or class they're for, both
  printed and searchable), forum posts, films, artwork, maps, software, datasets, patents, legal cases,
  statutes and bills, alongside books, chapters, articles, theses, reports, web pages and
  recordings. Each one cites correctly in Chicago, APA, MLA and SBL. Record-keeping fields no
  style prints (Rights, Library catalog, Scale, …) are kept in the entry's note.
- Change a citation key in place. The note, annotations, collections and relations follow, and
  Kartoteka tells you which of your project's Typst documents still cite the old key
  (`kartoteka rename-key` from the command line).
- Attachments are automatically renamed to a human-readable "Author Year - Title.ext" from
  the entry's citation info, instead of keeping a download's original filename; a
  "Rename attachments to citations…" action (hamburger menu, or `kartoteka
  rename-attachments`) backfills attachments added before this existed.
- Reads PDFs and EPUBs in [Pereplyot](https://github.com/calstfrancis/pereplyot), a
  separate reader app (install it from the same flatpak repo), with highlights, notes,
  reading position, and page numbering saved straight into this library. "Annotations…"
  opens the entry's highlights and notes there too. Without Pereplyot, "Read" falls back
  to your default document viewer.
- Nestable collections you can rename, reparent, and delete from the sidebar, with
  drag-and-drop to file entries into them from either the spreadsheet or Bookshelf view.
- `kartoteka-gtk FILE…` adds PDFs, EPUBs, folders or bibliographies to the open library, like
  dropping them on the window — even when Kartoteka is already running.
- A guided "Set up backup…" wizard walks through GitHub sign-in, repository creation,
  and enabling automatic backups in one flow.
- Consistent printed-page numbering (with a manual override for scans with no embedded
  page labels) across the reader, the Annotations dialog, and the CLI.
- Typed relations and a knowledge-graph layer — link entries to people, concepts, and
  schools of thought, not just to each other — visualized as an interactive relations
  map, either centered on one entry or across the whole library, with most-connected/
  most-cited analytics.
- Exact and fuzzy duplicate detection, with one-click merging.
- Bibliography output in SBL, Chicago, Turabian, APA, MLA and every other bundled CSL style
  (`kartoteka styles` lists them), for a collection or the whole library, and annotated Typst
  documents.
- Full-text search over metadata, notes, annotations, and PDF/EPUB text.
- Sync via git, GitHub, or WebDAV.

## Layout

- `crates/fond-bib` — Hayagriva model, on-disk layout, citation keys, `library.yml` (MIT)
- `crates/fond-vault` — in-process git (vendored libgit2) + filesystem watching (MIT)
- `fond-doc` and `fond-annot` — PDF/EPUB access and the annotation sidecar format (MIT), now in [`fond-core`](https://github.com/calstfrancis/fond-core) so Pereplyot and the suite share one source
- `crates/fond-index` — tantivy full-text search + derived cache (MIT)
- `kartoteka-cli` — the headless `kartoteka` binary (proprietary)
- `kartoteka-ui-gtk` — the GTK4/libadwaita desktop app, `kartoteka-gtk` (proprietary)

The `fond-*` crates are shared with the rest of Fond and stay UI-framework-agnostic.

## Install

The desktop app is distributed as a flatpak from Cal's self-hosted repo:

```sh
flatpak remote-add --user calstfrancis \
  https://calstfrancis.github.io/flatpak/calstfrancis.flatpakrepo
flatpak install calstfrancis io.github.calstfrancis.Kartoteka
```

See `packaging/PACKAGING.md` for building the flatpak yourself.

## Try the CLI

```sh
cargo build
kartoteka init my-library
printf '_:\n  type: book\n  title: The Destiny of Man\n  author: Berdyaev, Nikolai\n  date: 1937\n' \
  | kartoteka -L my-library add
kartoteka -L my-library list
kartoteka -L my-library fsck
```

## Porog search

`kartoteka-gtk --search-json WORDS` (flatpak: `flatpak run --command=kartoteka-search io.github.calstfrancis.Kartoteka WORDS`) searches the configured library's existing index and prints `{"schema":1,"hits":[{key,title,author,year}]}`, or `{"schema":1,"error":"…"}`. It never builds the index. `kartoteka-gtk kartoteka:KEY` selects that reference.

`kartoteka-gtk --whats-new-json` (flatpak command `kartoteka-whats-new`) prints the newest release's name and changes as one line of JSON, for the What's New icon on this app's row in Porog.

## Porog status file

Kartoteka writes `~/.local/share/fond/status/kartoteka.json` (the `fond-status` format from `fond-core`) with the number of references in the open library. Porog, the Fond suite launcher, reads it for Kartoteka's row. The write is on `fond-status`'s own worker thread, never the GTK thread.

## Documentation

`docs/ARCHITECTURE.md`, `docs/DATA-MODEL.md`, `docs/LICENSES.md`, `docs/UX-REVIEW.md`,
`packaging/PACKAGING.md`, `CHANGELOG.md`. `docs/STATUS.md` records how the milestone docs
(`M2`–`M5-SPEC.md`, `NOTES-SPEC.md`) fit together; the original brief (`ROADMAP.md`) is no longer
in the tree.

## Licensing

The application (`kartoteka-*`) is proprietary; the shared `crates/fond-*` libraries are
MIT. See `LICENSE` and each crate's `LICENSE`, and `docs/LICENSES.md` for the dependency
audit.
