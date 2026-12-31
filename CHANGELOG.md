# Changelog

All notable changes to Kartoteka are recorded here. Kartoteka is part of the Fond suite.

## [Unreleased]

## [0.34.2] "Locked Drawer" — 2026-12-31 — A safer link to the keyring

### Security
- **A safer link to the keyring.** The GitHub sign-in that every Fond app shares now reaches your system keyring through zbus 6.12, so a single message on the session bus can no longer cut Kartoteka off from your saved sign-in or make it use up memory (RUSTSEC-2026-0740). Your sign-in carries over as it is.

## [0.34.1] "Drawer Reopened" — 2026-12-31 — Moving into the Fond folder again

### Fixed
- **Moving into the Fond folder again.** After switching back to the old library, moving in again stopped because the Fond folder already had a copy. It now picks that copy up: files changed in the old library since come in, files changed only in the Fond copy stay as they are, and if a file changed in both places nothing is copied and the file is named. A file in the Fond copy is replaced only when its version is already in the Fond folder's backup, and the old library is never changed. The same goes for a computer whose Fond folder already has the library from another computer.
- When it picks up a copy, the search index and caches follow the old library they were built from.

## [0.34.0] "Shared Drawer" — 2026-12-28 — Your library in the Fond folder

### Added
- **Move into your Fond folder.** Once you have chosen a Fond name in Porog (menu, Your Fond), Backup… has a Fond folder… row that moves your library into `Documents/fond-<name>/Kartoteka`, backed up with your other Fond work to one private repository, `fond-<name>`, made at the first backup. The move backs up the old library one last time if it has a GitHub backup, checks there's room, copies it with its PDFs and EPUBs, checks every file byte for byte, and only then switches. The old library and its repository are not changed or deleted, and Use Old Library Again switches back without deleting anything either.
- In the Fond folder, Save a version, Back up to GitHub and automatic backups commit only Kartoteka's own files, and a backup brings in another computer's changes only where nothing changed here. PDFs, EPUBs and the search index still stay out of GitHub. The title shows the library as "My Library (Fond folder)", and the status bar's last backup counts only Kartoteka's own changes.

### Fixed
- **Kartoteka never commits another app's files.** A library put inside a Fond folder by hand, or a library folder that is a Fond folder, is refused by Save a version and the backups, rather than committed as part of the Fond folder's repository.

## [0.33.1] "Sound Lock" — 2026-12-27 — A safer link to the keyring

### Security
- **The GitHub sign-in's keyring connection is up to date.** The shared Fond GitHub sign-in now talks to the system keyring through zbus 6.9, clear of RUSTSEC-2026-0724, where one malformed D-Bus message could cut the app off from the keyring for the rest of the session. Your saved sign-in carries over as it is. Kartoteka's saved WebDAV password moves to the same keyring connection and still reads.

## [0.33.0] "Clear Index" — 2026-12-27 — An entry pane that reads like a property sheet, and a clearer list

### Changed
- **The entry pane reads like a property sheet.** Each field's name sits on the left and its value on the right, so every value starts at the same place and a card is about half as tall as before. A book's whole Source card and the start of Your reading now fit without scrolling. Long field names, such as "Location in archive", take two lines instead of pushing their value out of line.
- **Volume, issue and pages share one line**, and so do a series and its number.
- **Hints in empty fields are in italics**, so "e.g. 2 or Revised" no longer looks like a value someone typed.
- **The Author column is short and clear:** "Okafor", "Rivera and Okafor", or "Petrov et al." for three or more, the way reference managers show it. Before, names ran together as "Rivera, Alex, Okafor, Jor…". Hover over a name to see every author in full.
- **Titles get more room in the list.** The Key, Author, Year and Files columns are a little narrower, and a long title shows in full when you hover over it. The Key column can still be dragged wider.
- **Quieter list rows.** Alternate rows stay shaded, and the extra lines between rows are gone.

## [0.32.0] "Common Key" — 2026-12-16 — One GitHub sign-in for the Fond apps, and Pereplyot opens straight away

### Changed
- **One GitHub sign-in for the Fond apps.** Signing in to GitHub in Kartoteka now signs Sputnik and Zerkalo in too, and the other way round. If you were already signed in, nothing changes: Kartoteka picks up your existing sign-in.

### Fixed
- **Read and Review… open Pereplyot straight away and bring it to the front.** Kartoteka no longer checks whether Pereplyot is installed on every click, which froze the window, and Pereplyot's window now opens in front instead of behind Kartoteka or only flashing in the taskbar.

## [0.31.0] "Narrow Drawer" — 2026-12-15 — A tidier entry pane, a narrow-window layout, and the last backup time

### Changed
- **The entry pane is grouped into cards.** Fields sit under short headings (Source, Your reading, Files, Related, Note), each a caption over a value you edit in place. A line under the title names who wrote the work, when, and what kind of work it is.
- **Creators show as one line**, like "Alex Rivera and Jordan Okafor", with the full editor a click away.
- **Empty DOI, ISBN and URL rows stay out of the way** unless the kind of work usually has them; "Show all fields" brings everything back.
- **Fewer rows in the entry menu.** Collections, relations, annotations, opening a file and opening a DOI now sit beside what they act on. Read is the main button, and Notes shows how many notes the entry has.

### Added
- **A layout for narrow windows.** Below about 860 pixels wide, Kartoteka shows the collections, the list or the entry one at a time, with a back button and a sidebar button in the header. The window can now shrink to 360 pixels wide.
- **The status bar says when the library was last backed up**, such as "Backed up 22 min ago".

## [0.30.1] "Self-Starter" — 2026-12-13 — Maintenance release

- **No changes to the app itself.** The screenshots shown in GNOME Software and other app stores are refreshed to show the 0.30.0 window, and the build tooling is updated. Releases now publish themselves once a new version reaches the main branch.

## [0.30.0] "Tidy Drawer" — 2026-12-12 — A quieter window: one short menu, Preferences, and a Notebook in the sidebar

### Added

- **Preferences** (Ctrl+,, or the main menu). Style (follow system, light or dark) lives here now, with Columns, Custom fields, Backup, Move library and Rename attachments to citations.
- **A Notebook in the sidebar**, under your collections: Notes, People and ideas, Tasks, Tags and the Relations map are each one click away instead of hidden under "More tools".
- **A library switcher in the title.** Click the library's name at the top of the window to switch to a recent library, start a new one, open another, or reload this one from disk (F5 or Ctrl+R).
- **A star beside the search field** saves the current search to the sidebar.
- **Add a folder of PDFs** from the Add box (+), beside Add a PDF, Add an EPUB and Enter by hand.

### Changed

- **The main menu is down from about 30 rows to 8:** Import, Export bibliography, Find duplicates, Backup, Repair search, Preferences, Keyboard shortcuts and About. Everything that left it has a place above, and every keyboard shortcut still works.
- **The header is simpler.** The Open and Reload buttons are gone (both are in the library switcher). List and Bookshelf are now a pair of toggles, so you can see which view is on, and the select button uses GNOME's usual selection icon.
- **The status bar shows how many entries are listed** ("12 of 240 entries" while you search or look at a collection) and says when automatic backup is on. The library's folder is in its tooltip.

## [0.29.0] "Sorted Deck" — 2026-12-07 — Slides told apart by week and class, and search that finds them

### Added

- **Week or class for slides.** Slides have a "Week or class" field. Type `8` and it cites as "Lecture slides, week 8"; type `Class 12` or `Lecture 3` and it cites as "Lecture slides, class 12". It prints in every style, SBL included: "Lecture slides, week 8. HIST 210: The Russian Empire, Example University, Toronto, March 4, 2026." The Type row keeps just the format ("Lecture slides", "PowerPoint slides"), and the week stays when you change it.
- **Find slides by class or week.** The search box now matches the course (or journal, book or show) an entry is in, and its description, so `HIST 210` lists every deck for that class and `week 8` finds that week's. In a scoped search, `container:` and `genre:` search those two on their own.
- **A "Published in" column** for the library list, off by default, under Columns. It shows each deck's course, so sorting by it groups slides by class.

### Changed

- Slides and presentations no longer show the Volume, Issue and Pages row unless one of them already has a value; for them those print only as a stray "Vol." or "no.".

## [0.28.0] "Lantern Slide" — 2026-12-05 — Slides as a kind of work, and presentations that keep their meeting in Chicago

### Added

- **Slides** is a kind of work, for lecture slides and other presentation decks (PowerPoint, Keynote, Google Slides, a PDF). Give it the course as "Course or event" and the institution and city as "Place", and it cites the way Chicago asks: "Example, Jane. “The Emancipation of the Serfs.” Lecture slides. HIST 210: The Russian Empire, Example University, Toronto, March 4, 2026. URL." APA prints "[Lecture slides]" after the title. The Type field holds the description, so it can say "PowerPoint slides" instead. RIS files' `SLIDE` records now import as Slides.

### Fixed

- **Presentations keep their meeting's name in Chicago.** For a presentation, the Location field used to be stored as a place of publication, and a publisher together with a URL made Chicago leave out the meeting entirely. The Location field is now called Place for presentations and slides, and it is stored as the event's place, which every style prints after the event. An empty Publisher row is hidden for these two kinds. An older presentation moves its place over the next time you change it. Imports put a presentation's publisher in front of its place ("Example Society, Toronto").

## [0.27.0] "Full Register" — 2026-12-01 — The full field set, every Zotero item type, and editable citation keys

### Added

- **Every field Zotero and Mendeley keep.** The citation form now has Series and Number in series, Short title, Journal abbreviation, Edition, Number of volumes, Number of pages, Chapter number, Original publication (date, title, publisher, place), Language, ISSN, PMID, PMCID, arXiv ID, Number (report, patent or docket), Accessed, Authority/organization, Archive, Location in archive, Call number, Extra and Abstract. All of them are stored as plain Hayagriva in the entry, so they reach citations and Typst: a book's series prints as "Library of Theology 12" in Chicago, MLA and SBL, and an original date as "(1937) 1999". The form stays short: a field shows when it has a value or when the kind of work usually needs it (a book's series and edition, a web page's access date), and "All fields" at the bottom shows the rest. That choice is remembered.
- **One person, several roles.** Each creator row now has a role button that opens a list of checkboxes, so someone who edited a volume and wrote its commentary is one row, "Editor, Commentator", instead of two rows with the same name typed twice. On disk they're listed under each role, which is how Hayagriva expects it. An editor who is also the translator prints as "Ed. & Trans." in APA and SBL.
- **Series Editor** is a role. It is stored on the series rather than on the work itself, which is where citation styles look for it.
- **Fifteen more kinds of work**, so the Type list now covers Zotero's: Magazine article, Encyclopedia or dictionary entry, Report section, Preprint, Letter, Email, Presentation, Forum post, Film, Artwork, Map, Software, Dataset, Patent, Legal case, Statute and Bill. Each is written the way that cites correctly in Chicago, APA, MLA and SBL. A case cites as "Doe v. Roe, 410 U.S. 113 (Supreme Court 1973)", with "v." kept lowercase. The Type list now has a search box.
- **A Type field** (Hayagriva's genre) for the description printed after the title: "PhD diss.", "Oil on canvas", "Lecture". **Version** for software and datasets.
- **Record-keeping fields** that no citation style prints: Rights, Library catalog, Medium/format, Scale, System, Programming language, Country, Legal status, Code, Section, Session, Legislative body, Department and Reprint edition. They're kept in the note's frontmatter, under `record:`, so the entry stays pure Hayagriva.
- **Change a citation key.** The pencil next to the key renames it. The entry's note, child notes, annotations, collections and relations follow, and the editor names any project document that still cites the old key. It doesn't edit your Typst files. From the command line: `kartoteka rename-key OLD NEW`.
- **Imports and lookups fill the new fields.**
  - Zotero's CSL-JSON and RIS exports bring in every field above, all of Zotero's item types, series editors, directors and interviewers.
  - BibTeX (pasted, looked up by DOI or arXiv ID, or imported) now keeps a book's series number as its number in the series. Before, Hayagriva filed it as the book's issue. BibTeX also brings in the journal abbreviation, page count, PMID and original publication, and Better BibTeX's types for magazine and newspaper articles, letters, films, cases, software and datasets.
  - An ISBN lookup brings in the series and language.
  - A page added from a link records today as its access date.

### Changed

- **Date takes a full date.** The Year field is now Date, and shows and accepts `1999-05-03` as well as `1999`. A full date was already kept on disk but showed as just the year.
- **A series no longer shows as "Published in".** A book imported from BibTeX with a `series` field used to show the series name under "Published in". It now shows under Series, and the volume number stays separate from the series number.
- **Merging duplicates** also fills in an empty short title, edition, number of volumes or pages, language, abstract, ISSN, PMID, PMCID, arXiv ID, version, call number or record field from the duplicates.
- **Conference papers, blog posts, web pages and newspaper articles cite their container.** The shapes Kartoteka used to write for these four dropped the proceedings, blog, site or newspaper name in every style. An entry in an old shape shows as before, and is rewritten into the new shape the next time you change one of its fields. Opening it, or tabbing through, writes nothing.
- **A book's series is stored as an `anthology`** whenever its series is edited or imported. In BibTeX's shape (a `book`), Hayagriva could misread it as a multi-volume set.

### Known limitations

- Chicago and MLA print an editor who is also the translator twice ("Edited and translated by…" two times). The data is right and APA and SBL print it once. The doubling happens in Hayagriva's rendering of those two styles, so Typst shows it too.
- Commentator, annotator, foreword and similar roles are kept and shown, but no citation style prints them, because CSL has no place for them.
- Some kinds of work are written exactly like another, because that is how they cite correctly in Hayagriva:
  - a magazine article like a newspaper article;
  - an encyclopedia entry and a conference paper like a book chapter;
  - a bill like a statute.

  The kind you pick is remembered in the note (`record: {item-type: …}`). If you edit an entry by hand without it, the entry shows as the other kind and still cites the same.
- Hayagriva can't cite a statute's code and section ("42 U.S.C. § 1983"), so Code and Section are record-only.
- Chicago (notes) leaves sermons, emails, forum posts and presentations out of its bibliography, as the Chicago Manual says to. Their notes print normally.

## [0.26.1] "Current Card" — 2026-11-20 — library.yml keeps up with every edit

### Fixed

- **`library.yml` now follows every change to an entry.** Editing a source's fields (adding a date, fixing a title), deleting a source, or "Refresh from source book" changed the entry's own file but left `library.yml` as it was, so a document reading the vault through `#bibliography("library.yml")` — Zerkalo, or Typst on its own — kept printing the old details until something else (an import or a merge) rewrote it. Each of these now rewrites `library.yml` straight away.

## [0.26.0] "Direct Address" — 2026-11-18 — Add by URL

### Added

- **Add by URL.** Menu → "Add by URL…" (Ctrl+Shift+U) opens a box that takes one web address and nothing else. It does what pasting the link into the Add box does: reads the page's citation details and fetches its PDF if it links one. Text that is not a web address is told so instead of being searched for.

## [0.25.0] "Labelled Drawer" — 2026-11-17 — What's new, for Porog

### Added

- **What's new, for Porog.** `kartoteka-gtk --whats-new-json` (the flatpak command `kartoteka-whats-new`) prints the newest release's name and what changed as one line of JSON. Porog shows it from the icon on Kartoteka's row. It opens no window and changes nothing in Kartoteka itself.

### Changed

- Built against the newest shared Fond library revision, so the Fond apps agree on one copy of it.

## [0.24.0] "Open Drawer" — 2026-11-11 — Porog support

### Added

- **Porog can show the size of your library.** Kartoteka now keeps a small status file, `~/.local/share/fond/status/kartoteka.json`, holding a line such as "412 references". Porog, the Fond suite launcher, reads it for Kartoteka's row. The number is as of the last time Kartoteka ran. Nothing else reads the file, and deleting it is harmless.

- **Porog can search your library.** `kartoteka-gtk --search-json WORDS` (the flatpak command `kartoteka-search`) prints the matching references as one line of JSON, from the search index Kartoteka already keeps. It opens no window, writes nothing and never builds the index. Opening `kartoteka:KEY` (what Porog's results hand over) selects that reference in the running window.

## [0.23.2] "Tight Seal" — 2026-11-09 — SQLite security update

- **Updated the bundled SQLite (rusqlite 0.40 → 0.41).** The old copy could return stale memory contents when handed a crafted database and write-ahead-log pair (RUSTSEC-2026-0459). Needs a local crafted file, but the library database is opened by Zerkalo too, so both move together.

## [0.23.1] "Whole Cloth" — 2026-10-26 — Whole names, anthology pieces

- **Fixed: a one-field name lost its first words in the bibliography.** A creator entered as a
  single name with spaces ("Symeon the New Theologian", an organization) was saved as a bare YAML
  string, which Hayagriva re-split into given and family on the next read — so citations printed
  only "New Theologian". Such names are now saved in the `{name: …}` form. An entry already saved
  the old way needs its creator re-entered once (retype the name as a single name and save).
- **A piece in an anthology is now a proper type, "Anthology piece".** It was shown as the raw
  Hayagriva name `anthos`, with the "Published in" / Volume / Issue / Pages row hidden. It now
  appears in the type list like the others and always shows that row, so you can enter the pages
  the poem or article runs on.

## [0.23.0] "Marked Slip" — 2026-10-16 — Add a file with a say in it

- **"Add this file" dialog.** A PDF or EPUB handed over from another app (Pereplyot's "Add to
  Kartoteka", or `kartoteka-gtk FILE`) now opens a dialog instead of being added on a guess. It
  reads the file for a DOI, ISBN or embedded title and fills in the details; a lookup box takes a
  DOI, link, ISBN, BibTeX record or a title (with a list of matches) and replaces them; every field
  can be typed over by hand. Nothing is added until you press Add, and a file whose DOI or ISBN is
  already in the library can be attached to that entry instead. Dropping files onto the window is
  unchanged.

## [0.22.0] "Open Folio" — 2026-10-10 — Hand Kartoteka a file from another app

- **Files on the command line.** `kartoteka-gtk FILE…` (a PDF, an EPUB, a folder of PDFs or a
  bibliography) adds them to the open library exactly as dropping them on the window does, also
  when Kartoteka is already running. Pereplyot's *Add to Kartoteka* uses it.
- Picks up fond-core's fixes: text extraction (and so the full-text index) now reads rotated
  pages and pages with an offset crop box in full instead of coming back empty or short, and
  annotation sidecars written by a newer app keep their unknown kinds and fields when this
  version loads and saves them.

## [0.21.0] "Spoken Index" — 2026-10-03 — Podcasts, interviews and videos from a link

- **Paste a link to a podcast episode, interview or video, and it comes in as one.** Pasting
  a link used to read only a page's basic tags, so a CBC Radio episode page came in as a web
  article by "CBC". Kartoteka now reads the page's structured data too (schema.org JSON-LD and
  microdata, which YouTube and most podcast platforms provide), and the player data on CBC
  pages. Pasting `https://www.cbc.ca/radio/ideas/karen-hao-empire-of-ai-9.7142134` gives an
  interview with Karen Hao by Nahlah Ayed, from *Ideas*, CBC Radio, 31 July 2026, running
  54:00. A YouTube link gives the video, its channel, upload date and length. When the host and
  guest had to be worked out from the episode's description, the new entry opens and a note
  asks you to check them.
- **New item types: Podcast episode, Interview, TV or video episode, Video, Audio
  recording.** Each is stored so citation styles can print it properly: an episode keeps its
  show (Hayagriva drops the show name of a plain audio/video entry, so episodes are saved as a
  part of their show), and an interview names its interviewer ("Interview by Nahlah Ayed",
  which Chicago, MLA and SBL print after the title and APA in brackets). New **Interviewer** and
  **Running time** fields appear for these types, in the editor and in New item. A running time
  can be typed as `54:00`, `1:02:03`, `54 min` or `1h 2m`. For these types "Published in" reads
  "Show / series".
- Pasted news articles that name their authors only in structured data now get those authors.

## [0.20.1] "Ready Shelf" — 2026-10-03 — Every title-search result can be added

- **Fixed: some title-search results couldn't be added ("needs at least an author or a
  title").** Picking a result fetched its full record afresh. For some books and chapters,
  Crossref's record has no title of its own and often no author either, so it was refused even
  though the result you picked showed both. Anything the fetched record leaves out (title,
  authors, year) is now filled in from the result you picked. If the full record can't be
  fetched at all, the result is still added with the details the search showed, and a note
  asks you to check them over. Picking a result is never refused for a missing field.

## [0.20.0] "Open Stacks" — 2026-10-03 — Import from Zotero, Mendeley and EndNote exports (RIS, CSL JSON)

- **Import from RIS and CSL-JSON, not just BibTeX.** Zotero, Mendeley, EndNote and every
  publisher's "Export citation" button can produce RIS; Zotero and Better BibTeX can export CSL
  JSON. Import now reads both, chosen by file type (also `kartoteka import --from FILE`), and a
  `.bib`, `.ris` or `.json` file dropped onto the window opens Import with it already chosen.
  CSL JSON from Better BibTeX keeps your existing citation keys, so documents that cite them
  keep working; RIS entries get new keys (listed when the import is short). Anything already in
  the library — same key, DOI or ISBN — is skipped, so importing the same export twice adds
  nothing. Keywords become tags. The Import window now explains how to export from Zotero and
  finds your Zotero data folder (`~/Zotero`) on its own.

## [0.19.0] "Front Desk" — 2026-10-03 — One Add box, a shorter menu, citing with pages

- **Search as you type ignores accents and word order.** `zizek` finds Žižek, and `power black`
  finds "Black Theology and Black Power"; each word you type just has to appear somewhere in the
  title, author, key, tags or year. (Quoted-field searches like `author:cone` are unchanged.)
- **Fixed: "Used in" missed citations written as `#cite(<key>)`.** Only `@key` was counted, so
  any source cited with the function form — including `#cite(<key>, supplement: [p. 3])` and
  `#cite(form: "prose", <key>)` — showed as unused. A `<label>` that merely defines a label
  (`= Intro <intro>`) is still not mistaken for a citation.
- **Edit a reference's journal, volume, issue, pages and URL in place.** The editor had no way
  to correct these, so an article added by DOI with incomplete data stayed that way. A new
  "Published in" row (plus Volume / Issue / Pages and URL) appears for articles, chapters and
  papers, and for anything that already has a value. Volume and issue are saved back to where
  the entry already keeps them, so existing files don't change shape.
- **The citation key is always visible on the card**, directly under the title, with a button
  that copies `@key` — it was previously folded away inside "Details".
- **Export bibliography works in a library with no collections** ("All entries" is now the
  first choice), and offers every citation style Kartoteka can render — SBL, Chicago, Turabian,
  APA, MLA first, then the rest — instead of four. In the CLI, `kartoteka styles [filter]` lists
  them, `bib` and `annotated-bib` take `--all`, `turabian` is a recognised name, and a mistyped
  style now suggests close matches.
- **A shorter main menu, and one Backup window.** The menu used to list about 35 actions. It now
  shows the everyday ones — New/Open library, Add a reference, Import, Cite, Export, Tags, Find
  duplicates, Backup — and a "More tools" row that expands the rest in place (and remembers
  whether you left it open). The six separate backup entries became a single **Backup…** window
  that says in a sentence what each option does and what it leaves out: *Save a copy* and
  *WebDAV* include your PDFs and EPUBs, *GitHub* does not. The git-specific options sit under
  "For people who use git". "Nodes…" is now "People & ideas…" and "Reindex search" is "Repair
  search".
- **Highlights as Typst.** `kartoteka annots <key> --typst` prints an entry's highlights ready to
  paste into a Zerkalo document: each passage is a block quote cited `@key[p. 12]` (the PDF's
  printed page number when it has one), with your own comments after it. Markup characters in
  the text are escaped so a stray `#` or `]` can't break the document. (Not yet compiled with the
  Typst compiler — worth a quick paste into a real document.)
- **A note with a relation Kartoteka doesn't recognise no longer breaks.** A newer version (or a
  hand edit) may record a relationship type this version has never heard of; such a note used to
  fail to load, which also stopped "Repair" and kept attachments from being cleaned up safely.
  It now opens normally, and the unrecognised relation is written back untouched whenever you
  save, so an older install can never erase a newer one's data. A *known* relation with a real
  mistake (no target) is still reported.
- **The detail card fits at the default window size.** The creator row's occasional controls
  (single name field, swap names, move up/down) moved behind a "⋮" button, leaving the name
  fields and delete; the default list/detail split gives the card more room. Previously the right
  edge was clipped.
- **Right-click a reference → "Copy citation (@key)".**
- **One Add box for everything.** The "+" button now takes whatever you have: paste a DOI, a
  link (a `doi.org` or publisher link, an arXiv link, any web page), an ISBN, or a BibTeX record
  — or type a title and choose from matches (articles from Crossref, books from OpenLibrary).
  It says what it recognised ("DOI 10.…", "ISBN 978…") and never adds on a guess: plain words
  only search. A reference already in your library isn't added twice — you're taken to it
  instead — and a newly added one is selected, with its citation key showing. Replaces "Acquire…"
  and "Add from URL…".
- **Cite a page, not just a source.** The Cite picker (Ctrl+K) has an optional Page box:
  type `12` and it copies `@key[p. 12]`; `12-14` gives `@key[pp. 12–14]`; roman numerals
  (`xiv`) work; anything else (`ch. 3`) is used as typed. Enter in either box copies.
- **Backup now says what it doesn't hold.** GitHub backups keep your references, notes and
  highlights but not your PDF and EPUB files (they're too large for GitHub); the backup
  dialogs say so and point to "Save a copy…" and WebDAV, which do include them.
- **Drag in more than PDFs.** Dropping an EPUB adds it, dropping a folder adds its PDFs, and a
  dropped `.bib` points you to Import instead of failing with "Only PDF files can be dropped".

## [0.18.2] "Lending Desk" — 2026-09-29

- **"Annotations…" now opens in Pereplyot**, like "Read" already does, instead of a copy of
  the dialog built into Kartoteka. It's the same dialog, but it's always the version from
  whichever Pereplyot is installed (including its new colour labels), and "Go to page"
  opens the passage in Pereplyot.
- **Documents opened from Kartoteka show their library title in Pereplyot**, rather than
  whatever title the file's own metadata has.
- **Kartoteka no longer builds in any part of Pereplyot**, so it never needs a new release
  just to keep up with Pereplyot's. It also stops writing Pereplyot's History list itself:
  Pereplyot records the documents it opens.
- **Needs Pereplyot 0.8.0 or later** — older versions don't understand the new launch
  options and won't open anything. `flatpak update` brings both up to date together.

## [0.18.1] "Steady Passage" — 2026-09-23

- **Fixed: "Read" silently did nothing.** The Pereplyot launch (`flatpak run
  io.github.calstfrancis.Pereplyot`, added in 0.18.0) inserted a stray `--` before
  Pereplyot's own `--vault=`/`--key=` flags. `flatpak run` doesn't need that separator —
  it forwards everything after the app ID to Pereplyot verbatim — so the `--` arrived as
  Pereplyot's literal first argument, which its parser rejected, exiting immediately
  before ever showing a window. Removed.

## [0.18.0] "Steady Hand" — 2026-09-22

- **"Read" launches Pereplyot** (`flatpak-spawn --host flatpak run io.github.calstfrancis.Pereplyot`)
  instead of embedding the `fond-read-gtk` reader crate in-process. The embedded copy was
  pinned to Pereplyot's own `v0.2.0` while Pereplyot itself had moved on to a real feature
  pass (bookmarks, rotate, invert-colours, EPUB reading themes, and more, in `v0.3.0`) — one
  reader implementation to keep current, not a pinned copy that silently drifts stale.
  Pereplyot is launched with `--vault=<library root> --key=<citation key>`, so annotations,
  reading position, and the page-numbering override all still land in this vault's
  `notes/<key>.md`/`annots/<key>.json` exactly as before. If Pereplyot isn't installed,
  falls back to the same system-default-handler launch "Open externally" already used
  (`gtk4::FileLauncher`).
- The "Annotations…" review dialog (list highlights, jump to one, delete) is unaffected —
  still an in-process `fond-read-gtk` feature, not the full reader UI this change replaces.
- `fond-read-gtk` bumped to Pereplyot's `v0.4.0` tag (still a dependency, for
  `fond_read_gtk::history`'s shared cross-app reading log and the annotations dialog above).

## [0.17.2] "Sound Footing" — 2026-09-21 — Audit fixes: backups, data integrity, search, CLI, release pipeline

Fixes from a full audit of the codebase (fond-bib, fond-index, fond-doc, fond-vault, the CLI,
packaging and CI). Grouped by what they protect.

### Backups
- **A push GitHub rejected was reported as "Pushed".** The rejection only shows up in a
  libgit2 callback that was never set; `push_github` now turns it into an error, fails fast on
  a revoked token instead of retrying, refuses to push from a detached HEAD, and no longer
  turns any HEAD error into a parentless root commit (which orphaned history).
  *The server-side-decline path itself can't be exercised by a local test (libgit2's file
  transport skips server hooks); the client-side non-fast-forward case is tested.*
- **Deleted entries were never removed from commits** (`stage_all` only added/updated), so
  they came back on restore. Deletions are staged now, and `stage()` on a removed path records
  the removal instead of failing.

### Data integrity
- **Merging duplicates destroyed most of the merged-away entry.** It kept tags, attachments,
  prose and annotations and dropped rating, read status, dates, progress, tasks, custom fields,
  cite prefs, relations, book-part provenance, child notes, the AI sidecar, and any DOI/ISBN the
  target lacked — and left other records' edges, `related` lists and `derived_from_book`
  pointing at the deleted key. All of that is now carried over or re-pointed.
- **`fsck --fix`** deleted valid inverse edges whenever any note failed to parse; it now
  refuses to repair in that state.
- **Deleting an entry** could delete an attachment another (unreadable) note still owned; it now
  keeps every blob if any note can't be read, and ignores hand-edited hashes that would point
  outside `attachments/`. It also cleans legacy `related:` entries and `derived_from_book`.
- **`fsck`** no longer aborts at the first corrupt file or panics on a non-ASCII stray filename.
  New checks: orphaned notes/annotations/AI files, dangling or cyclic collection parents,
  dangling `related`/`derived_from_book`, and entries still carrying the old top-level
  `location:`. Several categories it counted but never printed are now printed.
- Every record write is atomic (temp file + rename); a crash mid-save can no longer truncate the
  entry or note being edited. Note and node files keep frontmatter keys they don't model, and
  `custom-fields` is written in a stable order. A batch add writes nothing if any entry in it
  can't be keyed.
- Collections: reparenting to a nonexistent collection is rejected. Zotero import keyed
  collections by name, so same-named subcollections overwrote each other and picked the wrong
  parent, and re-importing overwrote existing collections and duplicated notes; all fixed.

### Search
- **The first GUI edit after a CLI `reindex` wiped PDF/EPUB body-text search.** Extracted text
  is now cached by content hash under `.kartoteka/textcache/`, and every rebuild reads it.
  "Reindex search" extracts what's missing on a worker thread.
- A failed rebuild left search with no index at all (the old one was deleted first). The new
  index is built beside the old and swapped in only when complete, and one unparseable entry no
  longer aborts it.

### Citations and metadata
- Chapters got `nodate` in their keys (the parent book's year wasn't consulted); fixed. The
  ISBN lookup now writes `edition` (not `note`, which styles don't render as an edition),
  appends subtitles, reads OCLC/LCCN from the edition record, falls back to the work's authors,
  and reports a failed author lookup instead of silently omitting the author.
- Editing a conference's publisher no longer deletes its event `location`.
- Cyrillic, Greek and Hebrew titles/authors are transliterated for citation keys instead of
  making the entry unaddable; unfoldable text (CJK) falls back to `entry<year>`.
- PDF text: one unreadable page no longer discards the whole document. EPUB: non-UTF-8
  chapters are decoded rather than dropped, a zip-bomb size cap, and ISBN-10 check digit `X`
  keeps its case. Imported multi-line highlights keep one quad per line instead of one big
  rectangle (*compile-checked and covered by a new test, which skips here because no PDFium is
  installed on this machine*).

### CLI
- `delete` with no `--yes` and no terminal now fails (it printed "Cancelled." and exited 0);
  `search` exits 1 on no matches; contradictory `acquire`/`add-pdf` flags are a usage error;
  keys like `../x` are rejected; `-o` won't overwrite an existing file without `--force` (or the
  stored PDF ever); `add-pdf`/`acquire` refresh the search index; a failed attach no longer
  leaves the entry it just created; `list` skips an unreadable entry with a warning.

### Release pipeline
- **The release flatpak was built from `main`, not the tag.** CI now pins the manifest to the
  tagged commit (and `publish-flatpak-local.sh` does too), so a later push to `main` — or
  re-running an old tag's workflow — can't ship untested code under the old version.
- The CI gate also requires `version-consistency`, uses the newest run of each check (a stale
  re-run no longer decides the outcome), paginates, and applies to manual dispatch. Secrets are
  passed through `env:`, steps run with `pipefail`, and workflow tokens are least-privilege.
  CI runs clippy and tests with the `acquire` feature and a PDFium pinned to the flatpak's.
- Publish scripts refuse a dirty tree or a tag not at HEAD, no longer swallow a failed tag push,
  and read the version from `[package]` only.

### Known, deliberately not changed
- A relation predicate this version doesn't know still makes that note fail to parse.
- Scanned (image-only) PDFs still index as empty — there is no OCR.
- Changing a date's year drops its month/day.
- The flatpak still has `--filesystem=home`.

- **Fixed: the window could freeze if the system keyring (secret-service) was slow.** Six
  places read or wrote the GitHub token / WebDAV password directly on the UI thread — the
  Back up dialog, the WebDAV dialog, the GitHub sign-in and backup wizards, "Push to
  GitHub", and (worst) every automatic-backup tick, despite its own doc comment saying it
  ran off the main thread. All keyring access now happens on worker threads.

- **Fixed: editing an existing entry's creators could crash the app.** Clicking "Single
  field", or a row's up/down reorder buttons, held a lock on internal state while notifying
  the rest of the form of the change — and that notification itself needed the same lock,
  so it panicked every time (confirmed: 100% reproducible on any entry being edited in
  place, not intermittent). Also fixed the disruptive side effect that made this crash easy
  to stumble into: saving *any* citation field used to reload the whole library and rebuild
  the entire detail pane, including the creator editor you were actively typing into — so
  adding a second creator (type a last name, tab to first name) looked like the first-name
  field had vanished, because the widget really was destroyed and rebuilt mid-edit. A save
  now just updates the one entry's cached summary in place, leaving the editor alone.
- **Fixed: the Location field (added in 0.17.0) was written to the wrong place in the YAML,
  so it never showed up in rendered citations.** It was written as the entry's own top-level
  `location:` field, but most citation styles' "place of publication" element (CSL
  `publisher-place`, Zotero's "Place") reads a *nested* `publisher.location` instead — the
  top-level field feeds a different, rarely-used CSL variable (`event-place`, for a
  conference/exhibition). Confirmed against Hayagriva's real CSL rendering: with the old
  shape, a style that reads `publisher-place` silently rendered no location at all,
  regardless of what was typed in; with the fix, it renders correctly. This affected every
  path that ever set a location — manual entry, and every ISBN lookup done before this fix,
  even in prior releases.
  - **If you already have entries with a location that isn't showing up in citations:**
    opening that entry now still shows the location in the editor (it falls back to the old
    field so nothing looks lost), and simply re-saving it (touch the Location field, even to
    the same value, and let it save) migrates it to the correct spot and removes the old
    stray field. There's no bulk fixup — this happens per entry, when you touch it.
  - Also worth knowing, independent of this bug: several modern citation style editions
    (current Chicago, APA 7th, and the SBL Handbook of Style's own 2nd edition, per an SBL
    style-guide update) have deliberately dropped place-of-publication from their
    bibliography format entirely. If you're using one of those styles, no location will
    render even now that the field is fixed — that's the style's own current guidance, not
    a bug here. Older-edition or other styles that still include it will now show it
    correctly.

## [0.17.1] "Firm Grip" — 2026-09-19 — Fixed drag-and-drop into collections

- **Fixed: dragging an entry onto a collection gave no visual feedback and, from most
  columns, didn't work at all.** Only the Key column had a drag source wired up — dragging
  from Title, Author, or Year (the more natural columns to grab) silently did nothing. Every
  column now supports the drag, and `GtkDragSource`'s icon (blank by default) is set
  explicitly to a snapshot of the cell being dragged, so picking up a row now visibly looks
  like it's being picked up. Same fix applied to the Bookshelf grid's cover cards.

## [0.17.0] "Steady Shelf" — 2026-09-19 — Fixed lookup/search/creator-entry bugs, added a location field and a Sermon type

- **Fixed: ISBN lookup returned a bare 404 for every ISBN.** OpenLibrary retired the old
  "Books API" (`api/books?bibkeys=...&jscmd=data`) this lookup used. It now goes through
  OpenLibrary's per-edition endpoint instead, resolving author names with one extra
  request each.
- **Fixed: the "Add creator" button appeared to do nothing after the first click.** A
  second (or later) creator row really was being added, but a GTK4 layout quirk in the
  creator list's scroll area kept it allocated zero height, so it was invisible. The list
  now reserves enough height for three rows up front and scrolls normally past that.
- **Fixed: the Last/First name fields in a creator row were squeezed unreadably narrow**
  in the "New item" and "Create book part" dialogs — both dialogs are wider now, and the
  name fields have a sane minimum width regardless of dialog size.
- **Fixed: the live search box couldn't find anything by a partial name** (e.g. typing
  "Dosto" while it was still filling in "Dostoevsky") — a bare search now matches
  title/author/key as you type, in addition to the existing full-text search over
  tags/notes/PDF text. Field-scoped searches (`author:`, `tag:`, …) are unaffected.
- Added a **Location** field (city of publication) to the "New item" dialog and the
  inline citation editor — previously only settable via an ISBN lookup, now editable by
  hand too.
- Added a **Sermon** item type to the "New item" dialog's Type list. Hayagriva has no
  native sermon citation type, so this is stored as `manuscript` underneath (an
  unpublished written text) — the same as picking "Manuscript" directly.
- Dragging an entry onto a collection in the sidebar (or dragging a collection onto
  another to reparent it) now highlights the target row for as long as the drag hovers
  over it — previously there was no visual feedback at all, so it wasn't obvious a drop
  there would do anything.

## [0.16.2] "Open Ledger" — 2026-09-15 — Reading history now shared with Pereplyot/Sputnik

- Opening a PDF or EPUB now also records into the shared reading-history log
  (`fond_read_gtk::history`, new in Pereplyot v0.2.0) that Pereplyot's own History shelf
  reads from — so a document opened here shows up there too, not just documents opened
  through Pereplyot itself. Kartoteka's own annotation/progress storage is unaffected;
  this is purely an additional record, written alongside it.

## [0.16.1] "Borrowed Binding" — 2026-09-15 — The reader now lives in its own repo

- `fond-read-gtk` (the built-in PDF/EPUB reader) moved into its own standalone app and
  repo, [Pereplyot](https://github.com/calstfrancis/pereplyot) — Kartoteka now consumes it
  as a pinned git dependency instead of an in-workspace crate. No behavior change; this is
  purely where the reader's source lives. See that repo's `docs/READER-EXTRACTION.md` (in
  this repo) for the boundary this was built on.

## [0.16.0] "Plain Label" — 2026-09-15 — Human-readable attachment filenames

- **Attachments are now renamed to a readable "Author Year - Title" name automatically**,
  instead of keeping whatever the source file was called (a download slug, a scanner's
  default, `libgen_scan_293847.pdf`). Two or three-plus authors are shortened to "A & B" /
  "A et al."; long titles are cut at a word boundary rather than producing an unwieldy
  filename; a second attachment that would collide with the same name gets " (2)"
  appended. Applies wherever an attachment is added — Add PDF/EPUB, drag-and-drop, the
  "Attach…" action, and the CLI's `add-pdf`/`add-epub`. Falls back to the source file's own
  name when the entry has no usable author/title yet (e.g. attached before identification).
- **New: "Rename attachments to citations…"** (hamburger menu, or `kartoteka
  rename-attachments [key] [--dry-run]` on the CLI) backfills this naming onto attachments
  already stored under an old name — from before this existed, or added before their entry
  was identified. Safe to re-run; already-good names are left untouched.

## [0.15.0] "Clear Byline" — 2026-09-15 — Structured creators: types, single-field entry, reordering

- **Creator entry is fully structured now.** The one flat "Author(s)" text field is replaced
  everywhere it appeared (New item, the detail pane's inline citation editor, and "Create
  book part") by a proper creator list: each person gets their own row with a type (Author,
  Editor, Translator, Illustrator, and over a dozen others), can be reordered, and can be
  added or removed independently. The first creator on the list still determines the entry's
  sort/citation key, falling back to the first editor and then the first other creator for an
  entry with no plain author (an edited volume, say) — matching how citation styles already
  substitute a missing author.
- **Single-field entry**, for an organization or a name with no clear first/last split (e.g.
  "UNESCO") — a per-row toggle switches a creator between separate Last/First fields and one
  plain name field.
- **Per-row name-order swap**, to fix a name typed in the wrong field without retyping it.
- Storage is unchanged: entries are still plain Hayagriva YAML (`author:`/`editor:`/
  `affiliated:`), no Kartoteka-private keys — the new editor just reads and writes all three
  fields instead of only `author:`.
- Fixed: OpenLibrary ISBN lookups used to join multiple authors into a single bogus string
  ("Plato and Desmond Lee" as one literal name) rather than separate entries — this went
  unnoticed because most lookups are for a single author. Each author now lands as its own
  properly-split entry.

## [0.14.0] "Steady Reader" — 2026-09-14 — Tabs, and a reader that no longer crashes

- **Fixed: reading a second document could crash the app.** Every open PDF reader bound its
  own copy of the PDFium library; whichever reader closed first tore down PDFium's process-
  global state out from under every other reader still open, so simply closing one PDF while
  a second was open (or opening a second at all) risked a crash. PDFium is now bound once per
  process and shared, matching its own init/shutdown contract.
- **"Read" now opens a tab, not a new window.** PDF and EPUB readers open in one shared
  "Reader" window as tabs instead of each getting its own top-level window — reading several
  documents at once no longer means juggling separate windows, and (with the fix above)
  doesn't risk a crash. Each tab still has its own "Open in a new window" button in its
  header for anyone who wants a document on its own.

## [0.13.0] "Open Margin" — 2026-09-11 — Note-taking, fixed and made keyboard-friendly

- **Fixed: search could silently miss notes.** A search term that only appeared inside a
  child note's body (not the entry's title/author/tags/primary note) used to return zero
  results in the spreadsheet — the note was genuinely indexed, but the hit had no entry to
  resolve to and was dropped. It now resolves to the note's parent entry.
- **Notes now autosave.** The primary-note and child-note editors used to require an explicit
  Save click — closing the dialog (or clicking what used to be labeled "Cancel") silently
  discarded anything typed. Both editors now save on focus-out, the same way the PDF/EPUB
  annotation note field already did; the dismiss button is now labeled "Close" to match.
- **Standalone notes can finally be created.** The data model, `fsck`, and search index have
  supported item-less notes since 0.12.0 "Loose Leaf", but there was no way to make one from
  the app. Hamburger menu → "Standalone notes…" now lists, creates, and edits them.
- **"Edit note…" now shows a count** (e.g. "Edit note… (3)") when an entry has a non-empty
  primary note and/or child notes, so you don't have to open the dialog just to find out.
- **New note, faster:** Ctrl+Shift+E creates a new child note on the currently selected entry
  directly, without a stop at the notes list first.
- **Note-taking is now fully keyboard-doable.** The note body field used to swallow Tab as a
  literal tab character, trapping keyboard focus inside it — Tab now moves on to Save/Close
  like everywhere else. Escape closes every notes dialog (the list views and all three
  editors), autosaving first where there's anything to save.

## [0.12.1] "Common Shelf" — 2026-09-09 — The reader becomes a shared component

**Nothing changes for you in this release** — no new features, and the readers work exactly
as they did. What moved is underneath: the PDF and EPUB readers, and the annotations dialog,
now live in their own component (`fond-read-gtk`) rather than being buried inside Kartoteka's
main window. That is what lets a second Fond app open your documents, and take notes on them,
without the reader being written twice.

Two small things you might notice:

- The Annotations dialog now says "No annotations for this entry" when you have deleted all
  of an entry's annotations. Before, it opened an empty list.
- If an annotation cannot be saved because no library is open, that is now reported as an
  error rather than passing silently as though it had saved.

Behind that, the reader no longer has any access to your library: it is handed a document and
a small set of six operations (load and save annotations, save reading position, get and set
page numbering, show a message), and knows nothing about citation keys or notes. Everything
else about how it behaves is unchanged — the move was verified line-by-line against the
previous version.

## [0.12.0] "Loose Leaf" — 2026-09-09 — Multiple notes per entry

**An entry can now have more than one note.** Menu → "Edit note…" opens a small "Notes" list
instead of jumping straight to the note editor: "Primary note" (unchanged — reading progress,
citation preferences, tasks, and prose) always first, then any child notes you've added, each
titled from its own first line. A "+" in the list creates a new child note (just tags and a
Markdown body — the lighter fields that make sense more than once per entry); clicking one
opens it for editing, with a delete button. Child notes live in a new `notes/<key>/` directory
alongside the entry's existing `notes/<key>.md`, are covered by `fsck`, and are indexed for
search as their own results (so a hit can point at which note matched, not just the entry).

Standalone notes (not attached to any entry) are also supported at the data-model/`fsck`/
search-index layer, but have no creation UI yet — that's coming with a dedicated library-wide
Notes browsing view. See `docs/NOTES-SPEC.md` for the fuller plan this is Tier 1 of.

**Under the hood: upgraded to gtk4 0.11, libadwaita 0.9, glib 0.22 and webkit6 0.6.** Nothing
should look or behave differently — this moves Kartoteka onto the same GTK bindings Zerkalo
already uses, which is what lets the two share a reader later. It's a Rust-bindings change
only: the flatpak runtime is unchanged, so the actual GTK and WebKitGTK libraries are the same
ones as before. The one API that had to move was the worker-thread handoff every background
operation uses (`glib::MainContext::channel`, removed upstream), now a small `ui::worker` shim
with the same behaviour.

## [0.11.0] "Wide Margin" — 2026-09-06 — Notes sidebar moved to its own right-hand panel

**The PDF and EPUB readers' Notes/highlights list is now a separate sidebar on the right,
independent of the Contents (outline/TOC) sidebar on the left.** Previously the two shared
one sidebar slot via a toggle-exclusive Stack — opening Notes closed Contents and vice
versa. They're now two independent `Paned`s, so both can be open at once (Contents left,
document in the middle, Notes right) instead of forcing a choice between outline and
annotations. The Notes sidebar sizes itself from the
reader window's current width the moment it's first shown, then keeps that width fixed
(same as Contents does) as the window is resized.

## [0.10.0] "Open Folio" — 2026-09-06 — Two-page reader view, guided backup, collection editing, and page-number fixes

**New "Two-page" view in the PDF reader**, alongside the existing single-page and Continuous
modes — shows two facing pages side by side, like an open book. Navigation, zoom, search,
and jumping from the outline/notes sidebar all carry over automatically. Drawing a new
highlight or note still needs single-page or Continuous mode for now — Two-page is read-only
for creating new marks in this first pass.

**KEPUB (Kobo's EPUB variant) now opens correctly, including with no file extension.** A
`.kepub.epub` file already worked (the trailing `.epub` was enough to recognize it, and
Kartoteka's EPUB reader is generic ZIP+XML that already tolerates Kobo's extra markup with
no changes needed) — but a KEPUB downloaded with no extension at all, as sometimes happens
straight from Kobo's store, wasn't recognized as anything readable. Attachment-type
detection now falls back to sniffing the file's own bytes (ZIP magic + EPUB's `mimetype`
entry) when the filename doesn't say.

MOBI/AZW is not supported yet — unlike EPUB (which Kartoteka already parses by hand) it's a
completely different binary container needing a new dependency and a new reader module, and
the available Rust MOBI crate is thin and noticeably worse at preserving formatting than
EPUB's clean XHTML. Scoped as a separate follow-up rather than started here.

**A "Select text" drag now stays visibly highlighted after you release the mouse.**
Previously the selection vanished the instant the drag ended, leaving only a clipboard copy
as any trace it happened. It now stays marked on the page (in the same colour as the live
drag preview) until you make a new selection or turn it into a note.

**Right-click a selection for "Create note from selection…".** The reader's right-click menu
now offers this in place of the generic "Add note here" whenever there's an active selection
on the page — same note dialog either way, pre-filled with the quoted text as before, but
the resulting note now also carries the selection's real on-page region (previously a note
was always placed with no page mark at all, effectively invisible except in the sidebar
list). It shows up both in the "Notes and highlights" sidebar and as a highlight-style mark
on the page itself.

**Fixed: opening "Note…" or "Page #…" from inside the PDF reader blocked the main library
window instead of the reader itself.** The reader's own window was never modal — multiple
different documents could already be read side by side — but these two small dialogs it
opens were modal against the main library window rather than the reader, so using either one
left the reader interactive while blocking the library behind it. This is almost certainly
what read as "the reader forces itself over the library." Both are now modal against the
reader window they were opened from.

**Fixed: opening the same PDF/EPUB a second time now surfaces the existing reader instead of
opening a duplicate.** Two readers on the same file each kept their own in-memory
annotations/reading-progress snapshot and overwrote the whole file on save, so the second
window's save could silently clobber a highlight the first one just added. Trying to open a
document that's already open in a reader now just brings that window to the front. Opening
two *different* documents at once is unaffected and continues to work exactly as before.

**New "Set up backup…" wizard**, in the hamburger menu above the existing backup items.
GitHub sign-in, git commit, and push to GitHub already existed as three separate menu
actions the user had to find and run in the right order ("Sign in to GitHub…", then "Back
up (git commit)…" with its push switch); the wizard is a single guided dialog that does the
same thing as one flow — sign in (skipped if already signed in), choose a repository name
and visibility, commit and push, then offers to turn on automatic backups on the spot. The
four existing menu items are unchanged and still there as power-user shortcuts (e.g. a
one-off commit with a custom message without going through the whole wizard). No backend
changes — the wizard sequences the same `fond-vault`/GitHub OAuth calls those items already
use.

Restoring a library from GitHub onto a new machine is still not possible — `fond-vault` has
no pull/fetch/clone yet, only push. That's scoped as a separate follow-up, since it's the
first code path that could actually conflict or lose data, unlike everything above.

**New: right-click an entry in either the spreadsheet or the Bookshelf grid for a context
menu** — Collections…, Create book part… (book/anthology entries only), and Delete…. Neither
view had any right-click behavior before.

**Fixed: dragging a spreadsheet column border to resize it behaved backwards on the borders
next to Title.** The Title column was both `expand` (grows to fill leftover space) and
user-resizable — `GtkColumnView` keeps recomputing an expand column's width from leftover
space on every relayout, so a manual drag on its border got overridden mid-drag and read as
the column moving opposite to the pointer. Title no longer has its own drag handle; resizing
the fixed columns around it (Key, Author, Year, …) changes how much room Title has to expand
into, which is the correct and non-fighting way to affect its width.

**Collections can now be renamed, reparented, and deleted from the sidebar.** Right-click a
collection for a new menu: "Edit…" (rename and/or move it under a different parent, or back
to top level), "New collection…", and "Delete…" (its entries stay in the library and any
subcollections move to the top level — only the collection itself goes). None of this existed
before; a collection's name and parent were previously fixed once created.

**Drag a collection onto another to nest it.** Collection rows are now both drag sources and
drop targets for each other, so re-parenting is a drag rather than only possible at creation
time. Reparenting is rejected (with a toast) if it would nest a collection inside itself or
one of its own subcollections.

**The Bookshelf grid can now drag books onto collections, matching the spreadsheet.** Book
covers had no drag-and-drop at all before; dragging one onto a collection in the sidebar now
adds it, the same as dragging a row's Key column already did in the spreadsheet view.

**Fixed: creating two collections whose names produced the same slug used to silently
overwrite the first one.** "Theology" and "theology!!" both slugify to `theology`, and
`collections/theology.yml` would just get clobbered by whichever was created second, with no
warning. New collections now get a `-2`, `-3`, … suffix on a colliding slug instead.

**"Page N" now means the same thing everywhere annotations are shown, not just in the
reader's jump-to-page box.** The reader already resolved a PDF's own printed page numbers
(`/PageLabels`) for its bottom-left page-jump control; that same resolution — including a
manual `page_label_override` (see below) — now also drives the whole-library "Annotations…"
dialog (both the on-screen list and the exported Markdown) and the in-reader Notes/highlights
sidebar, plus `kartoteka annots` on the CLI. Previously these four spots always showed the
raw physical page position, which could disagree with what the reader itself displayed.

**New: manual page-numbering override for PDFs with no `/PageLabels` of their own.** Most
scanned or older PDFs declare no printed-page-number dictionary at all, so the reader had
no way to show anything but the raw file position for them. A new "Page #…" button in the
reader (next to "Note…") lets you tell it what number is printed on the current page —
every later page counts up from there, and earlier pages (covers, front matter) are left
unlabeled — the same idea as Zotero's page mapping, and it correctly handles numbering that
starts somewhere other than 1. Disabled when the PDF already has its own `/PageLabels`,
since those are authoritative. Stored per-entry as `page-label-override` in
`notes/<key>.md`.

## [0.9.1] "Clean Copy" — 2026-09-04 — Documentation maintenance

No functional or user-visible changes. Internal planning docs (`docs/M4-SPEC.md`,
`docs/STATUS.md`) corrected: they had gone stale claiming 4B (Zerkalo vault adoption —
live `@`-autocomplete over a Kartoteka vault via `fond-bib`/`fond-vault`) was still an
open item, when it actually shipped in Zerkalo v0.23.0 "Open Shelf" back on 2026-08-14.
M4 Tier 1 is now correctly recorded as fully complete.

## [0.9.0] "Call Slip" — 2026-09-04 — Library quick-switcher

**Hamburger menu now offers a one-click switch to recently opened libraries.** Below "Open
library…"/"Move library…", a "Switch to…" row appears for each library you've opened
recently (most-recent-first, currently open one excluded), so switching between two or
more libraries no longer needs the folder picker every time. The list is capped at 8 and
persists in `gui.json` (`recent_libraries`) across restarts.

## [0.8.0] "Dust Jacket" — 2026-09-03 — Bookshelf view

**New Bookshelf view: a cover-grid alternative to the entries spreadsheet.** A toggle in
the headerbar (next to the bulk-select toggle) swaps the entries pane between the
existing spreadsheet and a grid of book covers — narrowed to `type: book` entries, but
otherwise respecting whatever collection filter or search query is already active, so
it's a genuine second view of the same filtered set rather than a separate browsing mode.
Each card shows a "Reading"/"Read" badge sourced from the same `read-status` note
frontmatter the spreadsheet's Status column already reads, and cover art fetched by ISBN
from the OpenLibrary Covers API, cached locally at `.kartoteka/covers/<isbn>.jpg`
(gitignored, alongside `attachments/`) so a cover is only ever fetched once per book. A
book with no ISBN, or no cover found for its ISBN, gets a plain placeholder card with its
title and author rather than a broken image. The view choice persists across restarts
(`bookshelf_view` in `gui.json`).

**Fixed: a second startup crash from the same double-borrow class of bug 0.7.1 "Firm
Spine" fixed for `reorder_columns`.** Restoring the last-opened library on launch read
its path out of a borrowed config inside an `if let` scrutinee — Rust extends that
temporary's lifetime across the whole `if let` block, not just the condition — so the
borrow was still held while `open_library` ran, and any library whose custom-fields set
needed a column reorder during that same open (nothing to do with the Bookshelf feature
itself, but found while building and exercising it end-to-end) hit the identical
`RefCell already borrowed` panic-and-abort on every launch. Fixed the same way: bind the
cloned path to a variable first, so the borrow drops before `open_library` runs.

## [0.7.1] "Firm Spine" — 2026-08-27 — Startup crash fix

**Fixed: Kartoteka could fail to start (`RefCell already borrowed` panic → abort) on
every launch, not just when opening a library.** The 0.6.1 "Quiet Stack" fix closed this
same double-borrow hole in `open_library`, but the app window's own construction had an
identical one: it read the saved column order out of a borrowed config and passed it
straight into `reorder_columns`, which reorders the entries spreadsheet's columns —
and that synchronously fires GTK's `items-changed` signal, whose handler tries to
borrow the same config to persist the column order. The double borrow panicked inside
a GTK signal callback, which can't unwind, so the whole process aborted before a
window ever appeared. Any library with a saved column order hit this on every launch.
Fixed by copying the column order out of the config before touching the columns.

## [0.7.0] "Whole Volume" — 2026-08-24 — Whole-book EPUB search and reading-position resume

**Whole-book search in the EPUB reader.** The search bar's new "Whole book" toggle
switches from the existing chapter-scoped `Ctrl+F` search (which only ever sees the one
chapter currently loaded) to a search across every chapter at once, listing each match
as a chapter + excerpt you can click to jump straight to — the match itself gets
highlighted on arrival, the same as an ordinary in-chapter search would. Chapter text is
indexed lazily from the already-extracted chapter files the first time it's used.

**EPUB reading position now resumes.** The EPUB reader saves its scroll position (chapter
+ percent scrolled through that chapter) when you close it, and the "Read" button on an
entry with an EPUB attachment resumes there next time — the same resume-on-reopen the PDF
reader already had. `fond_bib::Progress` gained an optional `chapter_percent` field for
this; PDF entries are unaffected (it stays unset).

## [0.6.1] "Quiet Stack" — 2026-08-21 — Startup crash fix

**Fixed: Kartoteka could fail to start (`RefCell already borrowed` panic → abort) when
opening a library.** Opening a library re-syncs the optional custom-field spreadsheet
columns, which briefly held the app config borrowed while also removing/re-adding
columns on the entries view — and column changes synchronously fire GTK's
`items-changed` signal, whose handler tries to borrow the same config to save the
column order. The double borrow panicked inside a GTK signal callback, which can't
unwind, so the whole process aborted. Any library with a saved column order or a
custom field defined hit this on every launch. Fixed by dropping the config borrow
before touching the columns.

**Internal: releases now build and publish via GitHub Actions, not locally.**
`publish-flatpak.sh` now just pushes the commit and tag; `.github/workflows/release-flatpak.yml`
does the flatpak build, GPG-signing, and publish to the OSTree repo, matching Zerkalo's
setup (and refusing to publish unless CI passed for that commit). The old fully-local flow
still exists at `publish-flatpak-local.sh` as a fallback. No user-facing change; takes effect
starting with this release — 0.6.0 itself was already published via the old manual flow
before this landed. See `RELEASE-CI-SETUP.md` for the one-time secrets setup this needs.

## [0.6.0] "Deep Stacks" — 2026-08-20 — Optional columns, bulk actions, smarter duplicates, and a whole-library relations map

**Optional spreadsheet columns for Tags, Status, and custom fields.** Menu → "Columns…"
lets you turn on a Tags and/or Status column, plus one column per custom field you've
defined — off by default so the sheet stays uncluttered until you ask for them. Column
order (drag a header to reorder, as before) and which optional columns are visible are
now both remembered across sessions instead of resetting to Key/Title/Author/Year/Files
every launch.

**Bulk select.** The header's new "Select multiple" toggle adds a checkbox column and an
action bar for tagging, adding to a collection, or deleting several entries at once,
instead of one at a time in the detail pane.

**Date custom fields.** Custom Fields now offers a fourth type, Date, with a calendar
picker (stored as `YYYY-MM-DD`) — for things like "date read" or "date acquired" that
want a picker rather than a text box a typo could silently break sorting on.

**Smarter duplicate detection.** "Find duplicates…" now also lists "possible
duplicates" — entries with highly similar titles (a typo or a differently-punctuated
subtitle) that the existing exact DOI/ISBN/title+year matching missed. Shown separately
from exact matches since these are guesses, with the same per-group Merge button.

**Relations map: whole-library view + analytics.** Menu → "Relations map (whole
library)…" opens a bird's-eye map of everything connected to everything in your
library (not just one entry's neighbourhood), with a sidebar ranking the most-connected
and most-cited entries. Same click-to-expand/double-click-to-open interaction as the
entry-centered map.

**EPUB reader: in-chapter search and undo/redo.** Ctrl+F (or the header's search
button) opens a find bar that highlights and cycles matches in the current chapter,
same as a browser's. Undo/Redo (Ctrl+Z / Ctrl+Shift+Z, and header buttons) now cover
adding, editing, and deleting marks — matching the PDF reader's own undo/redo.

**Relations map (prototype), fleshed out.** An entry's "More" menu has "Relations
map…" — an entry-centered, force-directed visualization of its typed relations (cites,
influenced by, authored by, …), including the automatically-maintained inverse edges
(so it doubles as a backlinks view: who cites *this*, not just what this cites).
- Click a node to pull its own connections in too, expanding outward from the entry
  you started on.
- **Double-click a node to open it** — closes the map and selects that entry (or opens
  the node editor, for a person/school/concept/event/place).
- **Right-click a node to remove it** from the map (client-side only; doesn't touch
  your data) — for decluttering after expanding a few hops.
- **Reset button** in the header returns to just the starting entry's direct connections.
- **Edges are now directional** (arrowheads, matching the predicate label's own
  phrasing) and there's a **legend** for the node-kind colours.
- A soft cap (80 nodes) with an on-canvas notice, so an entry with a lot of connections
  can't turn the map into an unreadable, unresponsive tangle.

Still read-only otherwise — no editing relations or dragging a line to create one from
the map itself. Rendered in a `WebView` (Canvas 2D, a small hand-written force
simulation, no external resources) rather than hand-built in Cairo — the same
`WebView`-embedding pattern the EPUB reader uses, extended with a JS↔Rust message
channel (`UserContentManager`) for node clicks. Marked "(prototype)" in the UI; not
yet a finished feature.

**Re-arrangeable columns, remembered window sizing, more keyboard access.**
- The entries spreadsheet's columns can now be dragged by their headers to reorder them
  (native GTK behaviour; order is now remembered across sessions — see above).
- Window size/maximized state and both pane positions (collections sidebar, detail pane)
  are now remembered across sessions instead of resetting to the same defaults every launch.
- New keyboard shortcuts: Ctrl+N (New item), Ctrl+O (Open library), Ctrl+Shift+N (New
  library), Ctrl+F (focus search), Ctrl+? / F1 (Keyboard shortcuts — a new help dialog,
  also in the menu). Escape in the search field now clears it and returns focus to the list.
- The EPUB reader gets font-size controls (A-/A+ in the header) — text-only zoom, so
  images and layout width stay put while the text scales.


**EPUB reader: notes sidebar, more mark kinds.** The EPUB reader gets a persistent
Notes/highlights sidebar — every annotation in reading order, click to jump to it,
edit its comment inline, delete it — matching the PDF reader's own sidebar (Contents
moved into the same sidebar-toggle pattern alongside it). Marking text is no longer
highlight-only: a mode picker adds Underline and Strikeout, plus a colour picker for
highlights. See `EPUB-READER-PLAN.md` for the full parity plan and what's still ahead
(reading position tracking).

**Spreadsheet: read-only cells, zebra striping, more room by default.** Cells in the
entries spreadsheet are no longer editable in place — editing lives entirely in the
detail pane on the right now, matching how attachments/tags/notes already work. Rows
alternate with a subtle background tint to make wide rows easier to track across
columns, and the window opens with substantially more space given to the spreadsheet
(the detail pane starts narrower — drag the divider if you want it back).

**Custom fields.** Menu → "Custom fields…" lets you define your own fields — a name and
a type (Text, Number, or Tag/comma-separated, styled like the built-in Tags field) —
that then appear on every entry's detail pane. Values are per-entry as usual; the
definitions are library-wide and travel with the library (`custom-fields.yml` at the
library root, git-tracked like everything else).

**Move library…** (Menu) relocates the current library's folder — its git history and
search index included — to a new location, e.g. a different drive; updates the saved
path so it reopens there next time. A plain rename where possible, falling back to a
full copy for a cross-filesystem move.

**Create book part…** (an entry's "More" menu, on a Book/Anthology entry) starts a new
chapter/section entry — for one contributor's chapter in an edited anthology — that
credits the source book as its `parent:` (title, editor/author, publisher, date, ISBN…)
without duplicating those fields onto the new entry. Choose whether the book's listed
author(s) become the part's editor (the common case) or stay as author. Unlike a
copy-and-retype workflow, the part remembers where it came from: **"Refresh from source
book…"** on the resulting entry re-pulls the book's current fields on demand, so editing
the book later doesn't leave every chapter's citation quietly out of date.

**Friendlier for first-time and non-technical users.** A round of accessibility/onboarding
work:
- **First-run welcome page** instead of a blank window: "New library…" and "Open existing
  library…" front and centre, with a plain-language explanation of what a library is.
- **New library…** creates the folder and its layout for you (name + location), so you no
  longer need to go create an empty folder yourself before Kartoteka will let you in.
- **Empty-library and no-results states**: an empty library now shows quick "Acquire…" /
  "New item…" buttons instead of a blank pane; a search or collection with no matches says
  so instead of just going blank.
- **Save a copy…** (Menu) — a one-click, no-git-required backup: copies the whole library to
  a folder you choose. "Back up (git commit)…" is still there for versioned history and
  GitHub push, for anyone who wants it.
- **Plain-language error messages** in place of raw internal errors for the most common
  actions — opening a library, adding a reference (Acquire/New item/PDF/EPUB/URL), editing
  fields, saving notes/tags/collections/nodes — including a specific, actionable message
  when a first backup fails because git has no name/email configured yet.
- **Jargon explained in place**: hover text on the DOI/arXiv/ISBN picker, the citation-key
  column, and the search bar's `author:`/`title:`/`tag:`/`type:`/`year:` syntax; the Nodes
  feature now says up front that it's for tracking people, places, and other things
  connected to your references.

**Entries as a spreadsheet.** The entry list is now a sortable, Zotero-style spreadsheet
(`Key` / `Title` / `Author` / `Year` / a compact PDF/EPUB availability column) instead of a
card list — click a column header to sort by it, and double-click (or Enter on a focused
cell) any Title/Author/Year cell to edit it in place, no dialog needed. The citation key is
its own read-only column (it's also the on-disk filename); dragging it onto a collection in
the sidebar still adds the entry to that collection, same as before. The sidebar and detail
pane are unchanged.

**Automatic backups.** Menu → "Automatic backups…" turns on a periodic backup while a
library is open: commits any changes on a chosen interval (15 min / 30 min / hour / 4
hours), pushing to GitHub if already signed in with a repo configured, and mirroring to
WebDAV if that's set up too. Off by default; reuses whatever GitHub/WebDAV credentials are
already configured via the existing manual backup flows, so there's nothing new to set up.
Ticks are skipped when nothing has changed, and auto-backup never creates a new GitHub repo
on its own — that first push still happens through the explicit "Back up (git commit)…"
action.

## [0.5.1] "Sound Index" — 2026-08-19 — Dependency security updates and a search-index race fix

### Fixed

- **Fixed a rare, intermittent failure rebuilding the search index** — a background
  file-watcher thread tantivy sets up for search queries could still be touching the index
  directory at the moment something tried to delete and rebuild it, occasionally failing the
  rebuild outright. More likely to surface under load (e.g. background reindexing while other
  work is happening) than in everyday single-library use, but a real bug either way.

### Internal

- Updated `rusqlite` (0.32→0.40), `hayagriva` (0.9→0.10), and `quick-xml` (0.37→0.41) —
  closes two real CVSS-7.5 denial-of-service advisories in `quick-xml`
  (RUSTSEC-2026-0194, RUSTSEC-2026-0195) that a `cargo audit` pass turned up, reachable via
  EPUB text extraction. Two more `quick-xml` advisories remain, pulled in transitively via
  `citationberg`'s own pin — not fixable from here until `citationberg` bumps its own
  `quick-xml` dependency.

## [0.5.0] "Cross Reference" — 2026-08-14 — Nested collections and an editable-in-place detail pane

"Select text" mode (and highlighting/underlining/strikeout too) now works the way a real
text editor's click-drag selection does: dragging in a straight line down through a
paragraph selects each whole in-between line, not just the narrow column directly under the
pointer — only the first and last lines are trimmed to the exact start/end position. The
cursor switches to an I-beam in Select mode, and the live drag preview now shows the actual
line-aware selection (in a distinct blue tint for Select mode) instead of a plain rectangle.

Adding a note right after copying a text selection on the same page now pre-fills the note
with the selected text, quoted and tagged with its page number, instead of starting blank.

**Collections can now nest.** A collection can have a parent (set at creation, or by hand in
its `collections/<slug>.yml`), and the sidebar shows the resulting tree, indented — the
"Collections…" membership dialog reflects the same nesting. Drag an entry from the list
straight onto a collection in the sidebar to add it there, instead of only through the
membership dialog.

Each entry in the list now shows a small icon when a PDF and/or EPUB is available to open,
at a glance, without opening the entry first.

**The detail pane is directly editable — no dialog required.** Type, Title, Author(s), Year,
Publisher, DOI, ISBN, Tags, Status, and Rating are now live fields: click into one, edit it,
and it saves on Enter or when you click away. The "Edit citation info…" dialog is gone (its
job is done inline now); "Edit note…" remains for the fields that aren't inline yet —
reading progress, citation preferences, tasks, and the free-text note body.

## [0.4.0] "Quiet Margin" — 2026-08-14 — PDF reader usability pass

The Contents/table-of-contents sidebar is now user-resizable via its Paned handle instead of
being pinned to the width of the longest chapter title, and can be dragged down to a slim
strip. Continuous scrolling is now the reader's default mode (was single-page); switching
between continuous and single-page already preserved your position and still does.

The old per-page "This page" dropdown for editing/deleting annotations is gone — **right-click
a highlight, underline, strikeout, or note** to edit its note text or delete it inline, or
right-click blank page space to add a new note there. A new **Notes sidebar toggle** (next to
Contents) lists every note and highlight in the whole document, with its highlighted snippet
and note text readable at a glance rather than just an on-page icon — click an entry to jump
to its page, or delete it from there too. Highlight and search-match colours are also more
visible (raised from ~35%/50% to ~55%/65% opacity).

Page navigation and zoom controls moved from the headerbar down to a new bottom status bar,
freeing the headerbar's title slot to show the document's own name again.

The mode picker has a new **"Select text"** option (now the drag mode next to Highlight/
Underline/Strikeout) — drag over text to copy it to the clipboard instead of creating an
annotation.

**Fixed:** opening a PDF (or switching into continuous-scroll mode) could hang the whole
window for the document's full render time, sometimes appearing to freeze permanently —
continuous mode's page layout used to rasterize every page synchronously before showing
anything. Page sizing is now computed from cheap PDF metadata up front (instant), and each
page's actual image renders incrementally in idle time afterward, starting from whichever
page you opened on.

Dragging a PDF onto the window to add it now tells you when a drop couldn't be read (an
unrecognized drag source, or a remote file with no local path) instead of silently doing
nothing.

**Fixed:** launching Kartoteka while it was already running opened a second window instead
of raising the existing one — relevant now that other Fond-suite apps (starting with Zerkalo)
can launch Kartoteka via `flatpak run`, which activates the existing instance over D-Bus
rather than starting a new process.

## [0.3.0] "Loose Leaf" — 2026-08-13 — Markdown annotation export, multi-attachment reading

Annotations are now readable without opening Kartoteka at all, à la Zotero's "add note from
annotations": an **"Export…" button** in the "Annotations…" dialog renders an entry's whole
annotation sidecar as a portable Markdown file — one heading per PDF page or EPUB chapter,
the highlighted text quoted, then your note below it — and saves it wherever you choose.

An entry with **both a PDF and an EPUB attached** (the same work in two formats) now gets a
**"Read" chooser** letting you pick which to open, instead of silently opening whichever the
attachments list happened to list first. The "Annotations…" dialog's "Go to" buttons are also
now correctly per-annotation format-aware on such an entry — a PDF-anchored row opens the PDF
reader, an EPUB-anchored row opens the EPUB reader, instead of every row routing through
whichever format the dialog happened to open with.

## [0.2.0] "Marked Folio" — 2026-08-13 — Built-in EPUB reader and PDF reader polish

A built-in EPUB reader, alongside the existing PDF one: chapter navigation, a table-of-
contents jump list (from the EPUB3 nav document or the EPUB2 NCX), and proper rendering of
each chapter's text, images, and stylesheet via an embedded WebKitGTK view — not just the
metadata-only import EPUB had before.

EPUB pages can now be highlighted, same as PDF: select text and click "Highlight" to save it
to the entry's annotation sidecar (chapter + snippet, since an EPUB has no fixed page grid to
anchor a PDF-style quadpoint to), with saved highlights reapplied automatically on every
chapter load. The "Annotations…" list and "Go to" now work for both formats, jumping into
the right chapter and scrolling straight to the highlight for an EPUB entry.

EPUB chapter text is also now indexed for full-text search, alongside PDF text (previously
only an EPUB's bibliographic metadata was searchable, never its actual content).

Also fixed: an EPUB attachment no longer routes into the PDF reader and fails silently on
"Read" — attachments are now identified by type before deciding which reader to open.

The PDF reader itself also gained a round of polish:
- **Underline and strikeout**, alongside the existing highlight — a mode picker in the
  reader's header switches what a drag creates, drawn as a thin line rather than a filled
  block. A **"Note…" button** adds a freestanding marginal note not tied to any drawn region.
- **A colour picker** (five presets) for highlights/underlines/strikeouts — each annotation
  keeps its own colour, shown correctly on re-render, not just a single shared tint for every
  highlight on the page.
- **"Contents"**, an outline/bookmarks panel — jumps straight to a chapter or section, when
  the PDF has one.
- **A search bar** — find text across the whole document, jump between matches, with the
  current match highlighted in its own colour.
- **"This page"**, an inline list of the current page's annotations with one-click delete —
  no need to open the separate "Annotations…" dialog just to remove a stray highlight.
- **Reading position is remembered**: "Read" now resumes on the page you left off on, saved
  automatically when the reader closes.
- **Continuous scroll**: a "Continuous" toggle switches from page-by-page to scrolling
  smoothly through every page in one view — highlighting, search, and navigation all work
  the same way in either mode, and switching between them keeps your place.
- **Document page numbers, Zotero-style**: for a PDF that defines its own printed page
  numbering (roman-numeral front matter, an index restarting at 1, etc.), the reader now
  shows and lets you type that printed number instead of always the raw position in the
  file — type "iv" or "1" and it jumps to the actual page the document itself calls that.

A further round of PDF reader polish:
- **Contents is now a persistent sidebar**, not a popover — toggle it from the headerbar and
  it stays open while you navigate, instead of closing after every jump.
- **Live drag preview**: dragging to highlight/underline/strikeout now shows the region in
  your current colour *while* you're dragging, instead of only appearing once you let go.
- **Undo/redo** for every annotation change — a new highlight, a note, a deletion, or a note
  edit. Undo/Redo buttons in the header, or Ctrl+Z / Ctrl+Shift+Z.
- **"This page" annotations are now editable, not just deletable** — each row has an inline
  note field (save on Enter or on losing focus), matching the whole-document "Annotations…"
  dialog instead of requiring you to open that separate dialog just to edit a note.

## [0.1.1] "Tidy Shelf" — 2026-08-13 — Internal: CI format-check fix

No user-facing changes. The codebase had no `rustfmt.toml` and had never been kept `cargo
fmt`-clean, so CI's format check had been failing since the earliest run visible in history —
skipping Clippy and Test on every single push, silently. Reformatted the whole workspace with
`cargo fmt --all` (pure whitespace/line-wrapping; build, clippy, and both test invocations CI
runs were re-verified clean before and after) so CI can actually catch something again.

## [0.1.0] "Open Stacks" — 2026-08-13 — First release

Kartoteka's first stable release, after seventeen development builds covering the original
project brief (vault, Zotero migration, bibliography output, documents, acquisition,
cross-cutting search) and two extension tracks on top of it: typed relations, facets, an AI
sidecar, and projects/usage (extension-M2); and a knowledge-graph layer of person/concept/
school nodes with typed edges to entries (extension-M3). The name is a library-science term
for shelving patrons can browse directly rather than request from a closed stack — apt for a
plain-file library that stays readable and editable without Kartoteka at all.

### Highlights

- **A plain-file library.** Entries are Hayagriva YAML, notes are Markdown, everything lives
  in a git repository — nothing locked in an opaque database.
- **Getting references in.** Import from Zotero (BetterBibTeX or its SQLite store); acquire
  by DOI, arXiv, or ISBN (the "Acquire…" dialog, Zotero's "Add by identifier" equivalent); or
  drop a PDF or EPUB in and it identifies itself, enriching via DOI/ISBN lookups where it can.
- **Working with PDFs.** A built-in viewer with highlighting, annotation management, and
  live rectangle highlighting.
- **Getting references out.** Bibliography output in SBL and Chicago styles, and annotated
  Typst documents that pair each reference with its note.
- **Finding things again.** Full-text search over metadata, notes, annotations, and PDF text,
  with field scoping (`author:`, `title:`, `tag:`, `type:`, `year:`).
  Typed relations, facets, and free-text notes, plus a knowledge-graph layer — link an entry
  to a person, concept, or school of thought, not just to another entry.
- **Sync.** Git, GitHub (device-flow sign-in), or WebDAV.

Full development history, including everything above in its original increments, follows
below.

## [0.1.0-dev17] — 2026-08-13 — Fix: hamburger menu not opening

dev16's hand-built hamburger popover (~20 rows) had no height cap, unlike the `gio::Menu` it
replaced, which scrolls automatically once its content doesn't fit. Reproduced locally: on a
screen without enough room below the button for the popover's full natural height, it didn't
reposition or shrink — it failed to show at all, which is what "click it and nothing happens"
was.

### Fixed

- **The hand-built popover helper (`popover_menu`, shared by the hamburger and the detail
  panel's "Edit"/"More" popovers) now wraps its rows in a `ScrolledWindow` capped at 420px**,
  scrolling past that instead of growing unbounded. Short popovers (Edit, More) are
  unaffected — the cap only engages once content actually exceeds it.

## [0.1.0-dev16] — 2026-08-13 — Detail panel UX pass

The detail panel's action row had grown to as many as eleven buttons (Edit note, Edit
citation…, Cite, Read, Annotations…, Open externally, Collections…, Relations…, AI
keywords…, Link author…, Locate, Delete…) in a single non-wrapping row, which forced the
whole panel to scroll horizontally to reach the later ones at any normal window width. Fixing
that properly — rather than just letting the buttons wrap — was also a chance to address a
broader clarity gap: the panel dumped every field (including Typst-internal ones like the
citation key) at equal weight, and the hamburger menu's 20-odd actions were one flat
`gio::Menu` list.

### Changed — action row capped at four items, everything else in a "More" popover

- **The action row is now `[Read/Find PDF] [Edit ▾] [Cite] [More ▾]`**, never more, regardless
  of how many actions an entry has. "Edit" is a small popover offering both edit surfaces
  (citation fields vs. personal note); "More" holds Collections…, Relations…, Annotations…,
  Link author…, AI keywords…, Open externally, Open DOI, Google Scholar, and — set off by its
  own separator — Delete…, which no longer sits in the always-visible row where a stray click
  was one motion away.
- **The hamburger menu is now a hand-built grouped popover** instead of a flat `gio::Menu`
  model — the same house-style pattern (Zerkalo's hamburger) CLAUDE.md's UI standard calls for
  once a menu has "more than a handful" of actions. Theme (System/Light/Dark) is now three
  rows with the active one bold, replacing a nested submenu — the same "name-as-label" toggle
  idiom the status bar convention already uses elsewhere in the suite.
- **The detail panel's "Key" and "Used in" rows moved into a collapsed "Details" disclosure**,
  renamed "Citation key" with a tooltip explaining what it's for — both are Typst-internal
  concepts a reader of the entry wouldn't recognize, now one click away instead of dumped
  in the main field list. DOI/ISBN stay visible as-is; they're recognizable identifiers, not
  jargon.



Dropping a book PDF onto Kartoteka scraped noticeably less than Zotero — usually just a
title and author, missing date and publisher entirely — because the fallback path only ever
read the PDF's own embedded metadata (which rarely carries more than that), with no attempt
at the ISBN-based enrichment already used for EPUB. A Zotero-style "Add by identifier" search
already existed (the "Acquire…" dialog/`kartoteka acquire`, DOI/arXiv/ISBN), so this closes
the other half: better *automatic* enrichment for dropped PDFs.

### Added — ISBN sniffing for dropped PDFs

- **`fond_doc::find_isbn`** scans a PDF's text layer for a checksum-validated ISBN-10 or
  ISBN-13 — near an "ISBN" label first (the copyright-page case), falling back to any
  checksum-valid `978`/`979`-prefixed ISBN-13 found unlabeled. Mirrors `find_doi`'s existing
  scan-and-checksum approach.
- **PDF import now tries DOI, then ISBN, then embedded metadata, in order** (CLI `add-pdf`
  and the GUI's "Add PDF…"), each network step falling through to the next on failure instead
  of hard-erroring — so a DOI lookup that fails to resolve no longer kills an import that
  could still have succeeded via ISBN or embedded title/author. An ISBN hit is enriched via
  the same OpenLibrary lookup EPUB import already uses, pulling in date, publisher, location,
  and page count that embedded PDF metadata never carries. If the ISBN was found but the
  network lookup itself failed, it's still kept and written into the fallback entry's
  `serial-number` rather than silently dropped.



The last Tier 2 item from `docs/M4-SPEC.md`: the node-side relation editor. Tier 2 is now
fully built.

### Added — node-side relation editor

- **A node can now relate to another node, or to an entry, without leaving its own editor.**
  The node editor gained a "Relations…" button that opens the same dialog the entry detail
  panel already uses — it turned out the library layer (`set_relations`/
  `forward_relations`) was already host-agnostic since the M3 knowledge-graph work, so this
  was a missing entry point, not missing plumbing. Closes the one real gap left in the
  knowledge graph: a node-to-node edge (e.g. "this person influenced that person") had no
  path to creation other than hand-editing YAML. This was the last item on
  `docs/M4-SPEC.md` Tier 2 — Tier 2 is now fully built.

### Added — "Used in" panel and a global task view

- **The detail panel shows "Used in: Project (doc.typ)"** whenever a declared project's
  Typst documents cite the entry's key — the reverse map `scan_usage()` already computed,
  now actually surfaced.
- **A "Tasks…" menu item aggregates every note's tasks into one list** — undone first
  (nearest due date first), then done — with the owning entry, a due date if set, a
  checkbox that saves straight back to that task's note, and "Go to entry". See
  `docs/M4-SPEC.md` Tier 2, which is now down to one item (the node-side relation editor).

## [0.1.0-dev13] — 2026-08-11 — Development build

Two more Tier 2 items from `docs/M4-SPEC.md`: facet chip grouping and promote-AI-keyword-to-tag.

### Added — facet chip grouping and promote-AI-keyword-to-tag

- **The detail panel's Tags row now groups faceted tags** (`discipline:theology`) under a
  small caption per facet, rendered as pill chips, instead of one flat comma-joined string
  that stopped scanning as soon as facets and plain topical tags mixed together.
- **An "AI keywords…" button** (shown only when an entry has an `ai/<key>.yml` sidecar with
  keywords) offers them as tags to add — already-tagged keywords shown disabled, the rest
  pre-checked. One-directional and user-triggered only; nothing writes back into the AI
  sidecar. See `docs/M4-SPEC.md` Tier 2.

## [0.1.0-dev12] — 2026-08-11 — Development build

Two Tier 2 items from `docs/M4-SPEC.md`: progress/cite/task editing in the note editor, and
node deletion.

### Added — progress, cite, and task editing in the note editor

- **The note editor gained three sections that were previously disk-only round-trips:**
  reading progress (page X of Y), per-entry citation preferences (a short form and a
  preferred style), and a small editable task list — add a task, check it done, give it a
  due date, delete it. See `docs/M4-SPEC.md` Tier 2.

### Added — node deletion

- **The Nodes manager can delete a node.** A "Delete…" button in the node editor (only when
  editing an existing node, matching the entry detail panel's pattern) removes the node file
  and strips every relation edge naming it from every other entry or node, behind the same
  confirmation dialog the entry delete flow already uses. `Library::delete_node()` reuses
  `delete_entry`'s `strip_all_edges_to` cleanup, which already spans notes ∪ nodes.

## [0.1.0-dev11] — 2026-08-11 — Development build

Finishes live PDF annotation (real text-run selection and an annotation management UI, on
top of `dev10`'s rectangle highlighting) and adopts the Fond suite's shared theming
throughout the app.

### Added — real text-run selection when highlighting

- **Dragging over text now selects the actual text, not just a rectangle.** The highlight
  hugs each line's real glyph extent — one quad per line — instead of the drag's own
  bounding box, and the selected text is captured into the annotation (`Annotation.snippet`),
  which Phase 1's rectangle highlights couldn't do. Dragging over an area with no text (a
  figure, a blank margin) still falls back to a plain rectangle, so nothing regressed.
  `fond_doc::select_text_in_rect()` walks every character on the page and groups the ones
  under the drag into lines — deliberately not PDFium's `chars_inside_rect()`, which only
  resolves the two characters nearest the drag's left/right edges and is wrong the moment a
  selection spans more than one line. Three new `fond-doc` integration tests exercise this
  against a real two-line PDF (spanning both lines, one line only, and a blank-area miss).
  See `docs/M4-SPEC.md` §4A Phase 2.

### Added — annotation management

- **The detail panel gains an "Annotations…" button** (shown whenever an entry has any)
  listing every highlight: page and kind, a "Go to page" button that opens the built-in
  reader jumped straight to it, an editable note (saves on Enter or on losing focus), and a
  delete button. This closes the loop opened by `0.1.0-dev10`'s drag-to-highlight — until
  now there was no way to review, annotate, or remove a highlight once drawn, only a bare
  count on the detail panel. See `docs/M4-SPEC.md` §4A Phase 3.

### Added — adopted fond-style theming, throughout the app

- **The GTK app now loads the Fond suite's shared stylesheet** (`fond-style`, vendored at
  `kartoteka-ui-gtk/style/fond.css`) — until this, Kartoteka predated the suite-wide theming
  work entirely and every window used bare libadwaita defaults. Added
  `kartoteka/kartoteka-ui-gtk` to `fond-style`'s `sync.sh`/`check.sh` app list so future
  stylesheet changes reach it the same way they reach
  Rubric/Zerkalo/Skrizhal/Iskra/Gost/Kopilka/Retseptura/Chered.
- **Every header bar in the app** (24 of them, across the main window and every dialog) now
  carries the shared chrome tint instead of Adwaita's plain white.
- **The main window's three panes** use the suite's surface classes: `.fond-sidebar` on the
  collections pane, `.fond-ground` on the entries-list pane, `.fond-view` on the detail
  pane.
- **Every real row-list in the app** — the entries list, the collections list, the Cite
  picker, the Relations dialog, the Tags manager, the Nodes manager, and the Annotations
  dialog — now uses the shared `.fond-list`/`row.fond-row`/`.fond-row-title`/
  `.fond-row-meta` conventions in place of Adwaita's `navigation-sidebar` (an accent-colour
  fill) or plain unstyled labels, and the entries list, Tags manager, and Annotations
  dialog additionally group into `.fond-card` cards with rounded first/last corners.
  Checklist-style forms (collection membership, link-authors) were deliberately left as
  plain forms — they're short confirmation lists, not scannable content, so the row/card
  treatment doesn't fit them the way it fits an actual list.
- The bottom status bar now carries `.fond-chrome`/`.fond-statusbar` to match.
- Verified light and dark headless across the main window, the Tags manager, and the Nodes
  manager.

## [0.1.0-dev10] — 2026-08-11 — Development build

Live PDF highlighting in the built-in viewer, and richer metadata from the ISBN/URL/manual
lookups (fuller dates, plus fields that were being scraped but not captured).

### Added — live PDF highlighting

- **The built-in PDF viewer can now create highlights, not just display embedded ones.**
  Click-drag over a rendered page draws a highlight, saved immediately to the entry's
  `annots/<key>.json` sidecar and blended back into the page render so it's visible right
  away. This is the sidecar format's first *writer* — until now, annotations only entered it
  via importing highlights already embedded in a PDF by another reader.
  `fond-doc` gains `page_size()` and `blend_highlights()` (pure pixel math, unit-tested);
  `fond-bib::Annotation` gains a `drawn()` constructor alongside the existing `imported()`.
  See `docs/M4-SPEC.md` §4A for the phased plan (this is Phase 1 — rectangle highlights only;
  real text-run selection and an annotation list/edit/delete UI are the follow-ups).

### Added — richer metadata from lookups

- **The ISBN lookup (OpenLibrary) no longer truncates dates to a bare year.** `publish_date`
  values like "October 2007" or "Oct 01, 2007" now become `2007-10` / `2007-10-01` —
  whatever precision OpenLibrary actually gave — instead of always dropping to `2007`.
  It also now captures the place of publication (`location`), the edition statement (as
  `note`), and OCLC/LCCN identifiers alongside the ISBN, when OpenLibrary has them.
- **"Add from URL" and the manual "New item" form gain the same date fix**, plus capture
  volume, issue, page range, and language from Highwire/Dublin-Core meta tags
  (`citation_volume`, `citation_issue`, `citation_firstpage`/`citation_lastpage`,
  `citation_language`) — previously discarded entirely.
- Verified against the real parser, not just string checks: a new `fond-bib` integration
  test builds an entry from a full OpenLibrary-shaped JSON fixture through
  `Library::add_from_yaml` and confirms Hayagriva accepts every new field.

## [0.1.0-dev9] — 2026-07-27 — Development build

Three library-management features: deleting entries, editing citation fields, and importing
EPUBs — each available from both the CLI and the GTK app.

### Added — delete entries

- **Delete an entry and everything tied to it.** `Library::delete_entry` removes the entry
  file and its sidecars (note, annotations, AI), strips every relation edge naming the key
  from all other notes/nodes, drops the key from every collection, and garbage-collects
  attachment blobs no other entry still references (a shared blob is kept). Best-effort and
  idempotent.
- **CLI:** `kartoteka delete <key>` (confirmation prompt, `-y` to skip), then a best-effort
  reindex.
- **GUI:** a destructive "Delete…" button in the entry detail panel behind a confirmation
  dialog; the list and search index refresh afterward.

### Added — edit citation info

- **A structured citation editor** for the common bibliographic fields (type, title,
  author(s), year, publisher, DOI, ISBN), reached from an "Edit citation…" button in the
  detail panel. Only the edited fields are rewritten — every other field on the entry
  (edition, language, a publisher's location, a full ISO date, …) is preserved, and the
  citation key never changes. Edits are validated by a parse round-trip before they are saved.

### Added — EPUB import

- **Drop in an EPUB and get an entry.** `kartoteka add-epub <file>` and the GUI's "Add EPUB…"
  read the book's embedded (OPF) metadata — title, author, date, publisher, ISBN — and, when
  an ISBN is present, enrich the record via an OpenLibrary lookup (falling back to the EPUB's
  own metadata offline). The `.epub` is attached to the resulting entry.

## [0.1.0-dev8] — 2026-07-27 — Development build

Completes the M3 knowledge-graph track: `fsck` node checks and node search indexing at the
library layer, and the full node GUI — a Nodes manager (list + editor), nodes as relation
targets with kind-curated predicates, node neighbours views, and author→node linkage. Fixes a
launch crash on libraries carrying a search index from a pre-nodes build.

### Fixed — startup crash on an out-of-date search index

- **Opening a library whose `.kartoteka/index/` was built before the node work no longer
  aborts.** The node indexing added a `kind` field to the search schema; opening an older
  on-disk index panicked (`FieldNotFound("kind")`) at startup, taking the whole app down before
  the window appeared. `SearchIndex::open` now detects a schema built by an older version and
  reports it instead of crashing; the GUI rebuilds the index once from the authoritative files,
  and the CLI's `search` prints a clear "run `kartoteka reindex`" message. New regression tests
  in `fond-index` cover both the legacy-schema and current-schema open paths.

### Added — M3 node detail & author→node linkage (`kartoteka-ui-gtk`, PR 8 of the sequence)

- **Author → node linkage** — an entry's detail panel gains a **Link author…** action: it
  offers to create a person node for each author (or link an existing one whose family-name
  slug already exists) and relate it to the entry with `authored`. This is how §1 author
  identifiers (ORCID/VIAF/Wikidata) get captured — link the author, then add identifiers in
  the node editor. A new person node's slug is the author's family name.
- **Node neighbours view** — the node editor now shows a read-only **Relations** section: the
  node's edges grouped by predicate, targets resolved to display names (e.g. "Authored: Black
  Theology and Black Power").
- **Node labels in entry relations** — an entry's relation list now resolves a node target to
  its label instead of showing the raw slug (e.g. "Authored by: James H. Cone").

This completes the M3 knowledge-graph track. Verified end-to-end headless.

### Added — M3 nodes as relation targets (`kartoteka-ui-gtk`, PR 7 of the sequence)

- **Relate entries to nodes** — the entry Relations dialog now lists every knowledge-graph
  node (label + type · slug) alongside other entries as a checkable target. Saving writes the
  typed forward edge via `set_relations`, which maintains the inverse edge on the node file
  automatically (polymorphic targets, PR 3).
- **Node-appropriate predicates** — each target row's predicate dropdown is curated to the
  target's kind via `Predicate::forward_choices_for` (a person node offers Related/Influenced,
  a school adds Member of, a work keeps cites/critiques/…). Advisory only: a hand-authored
  edge whose predicate falls outside the curated set is appended so Save round-trips it. See
  `docs/M3-SPEC.md` §6. Verified end-to-end headless.

### Added — M3 node manager GUI (`kartoteka-ui-gtk`, PR 6 of the sequence)

- **Nodes manager** — a new "Nodes…" menu item opens a manager window listing the library's
  knowledge-graph nodes (label + type · slug), with a live filter and a **+** to create one.
  Activating a row opens a node editor for `node-type`, `label`, `aliases`, `identifiers`
  (one `scheme: value` per line), and prose. A new node gets a collision-free slug derived
  from its label; an existing node keeps its stable slug; relations are preserved untouched
  (they're edited elsewhere). Saving quietly rebuilds the search index so the node is findable.
  Deletion is intentionally left to vim/git for now (removing a node needs relation cleanup —
  a later PR). See `docs/M3-SPEC.md` §6. Verified end-to-end headless.

### Added — M3 node indexing (`fond-index`, PR 5 of the sequence)

- **Nodes are searchable** — `fond-index` now indexes `nodes/` alongside `entries/` in one
  schema, discriminated by a `kind` field (`entry` / `node`). A node reuses `title` for its
  `label`, `type` for its `node-type`, and `note` for its body, and adds searchable `alias`
  and `identifier` text (each identifier's scheme *and* value). So a bare query matches a node
  by label/alias/identifier/body, `kind:node augustine` scopes to nodes, and `type:person`
  finds person nodes. `SearchHit` gains a `kind` field; for a node hit `title` is the label
  and `author`/`year` are empty. `kartoteka search --json` now includes `kind`. See
  `docs/M3-SPEC.md` §5.

### Added — M3 fsck node checks (`fond-bib`, PR 4 of the sequence)

- **Node files are fsck-checked** — `fsck` now parses every `nodes/<slug>.md` and flags any
  that don't (`unparseable_nodes`), and flags filenames that aren't a well-formed slug —
  lowercase alphanumerics joined by single hyphens — so a hand-created node with spaces or
  uppercase, which couldn't serve as a reachable relation target, is caught
  (`malformed_node_slugs`). The inverse-edge reconciliation across notes ∪ nodes already
  arrived with PR 3. See `docs/M3-SPEC.md` §4.
- **Reconciliation is corruption-tolerant** — `reconcile_relations` (and thus `fsck`) now
  skips a relation host whose backing file doesn't parse instead of aborting the whole pass;
  the parse failure is reported by the dedicated fsck check rather than surfacing as an error.

## [0.1.0-dev6] — 2026-07-25 — Development build

The M2 GUI/index surfacing plus the first three M3 knowledge-graph slices at the `fond-bib`
library layer: node files (`nodes/<slug>.md`), the node-oriented predicate vocabulary, and
polymorphic relation targets that span notes ∪ nodes. No GUI for nodes yet (that's later in
the M3 sequence).

### Added — M3 polymorphic relation targets (`fond-bib`, PR 3 of the sequence)

- **`resolve_target`** — `Library::resolve_target(target)` classifies a relation target as an
  existing entry key (`Target::Entry`), an existing node slug (`Target::Node`), or neither
  (`Target::Dangling`); entries win if a slug ever collides with a key. This is the mechanism
  that makes a relation `target` polymorphic across the note and node file types.
- **Relations span notes ∪ nodes** — `set_relations`/`add_relation`/`remove_relation` and
  `reconcile_relations` now operate over a *relation host* (the note behind an entry key, or a
  node file behind a slug) instead of assuming target == entry key. A forward edge may live on
  a node and point at an entry (or vice-versa), and its maintained inverse lands on whichever
  file type the target resolves to. `reconcile_relations` gathers forward edges from every
  note **and** every node, validates targets against entry keys ∪ node slugs, and repairs
  inverse edges across both — so `fsck` (which calls it) now covers node relations too. See
  `docs/M3-SPEC.md` §3. Purely a widening: with no nodes present, behaviour is identical to M2.

### Added — M3 node-oriented predicates (`fond-bib`, PR 2 of the sequence)

- **Node-oriented relationship predicates** — the closed `Predicate` vocabulary gains five
  new pairs for graph edges among nodes and to works: `influenced`/`influenced-by`,
  `authored`/`authored-by`, `member-of`/`has-member`, `about`/`discussed-in`, and
  `part-of`/`has-part`. Each has its inverse, label, and stable sort key, so the existing
  inverse-maintenance and diff-stable ordering carry over unchanged. See `docs/M3-SPEC.md` §2.
- **Domain-appropriate predicate offering** — `Predicate::forward_choices_for(TargetKind)`
  curates which forward predicates the relations dialog should surface first for a given
  target kind (a work offers `cites`/`authored`/…; a school offers `member-of`; a concept
  offers `about`; an event/place offers `part-of`). Advisory only — the vocabulary stays
  fully open. `TargetKind` maps from `NodeType` (`From`), with an entry key counting as a
  work. `forward_choices()` now also includes the new authorable forwards.

### Added — M3 knowledge-graph nodes (`fond-bib`, PR 1 of the sequence)

- **Node files (`nodes/<slug>.md`)** — first-class non-work entities (person / concept /
  school / event / place / uncatalogued work) with a `label`, `aliases`, free-form external
  `identifiers` (wikidata/viaf/orcid/…), and typed `relations`. Structurally a note (YAML
  frontmatter + Markdown prose), so the graph is homogeneous: a relation target may be a
  citation key or a node slug. `fond_bib::Node` (`parse`/`to_text`) round-trips; an omitted
  `node-type` defaults to `concept`, an unknown one is a parse error, and a missing/blank
  `label` is rejected. See `docs/M3-SPEC.md` §1.
- **Node slugs** — `fond_bib::key::node_slug(label)` produces an ASCII-folded kebab-case base
  slug; collision suffixing reuses `assign_key` as citation keys do.
- **Library wiring** — `Library::init` now creates `nodes/` alongside the other dirs, plus
  `node_path` / `node_slugs` / `load_node` / `write_node`. Purely additive: an empty or
  absent `nodes/` is valid and existing vaults are untouched.
- Internal: `split_frontmatter` is now a shared helper (`util`) reused by both the note and
  node parsers rather than copied.

### Added — M2 search & GUI surfacing

- **Facet indexing** — `fond-index` now indexes faceted tags (`discipline:theology`) into a
  `facet` field, so `facet:discipline` scopes search to items carrying that facet.
  `fond_bib::split_facet` parses the `facet:value` convention.
- **AI text search** — AI-sidecar text (summary/keywords/concepts/claims) is indexed into a
  dedicated `ai` field: searchable in free text and scopable via `ai:` so it can be filtered
  apart from curated text.
- **Typed relations in the detail panel** — the GUI now displays an entry's relations
  grouped by predicate ("Cites", "Critiqued by", …) as navigable links, folding legacy
  untyped `related` into the "Related" group. `Predicate::label()` provides the display text.
- **Typed relations editing** — the entry's "Related…" action is now "Relations…": a
  searchable list where each checked target carries a predicate dropdown
  (`Predicate::forward_choices()`), writing typed forward edges via `set_relations` (which
  maintains each target's inverse edge automatically). One predicate per target; a predicate
  already on disk but outside the authorable set is preserved rather than dropped on save.

## [0.1.0-dev5] — 2026-07-25 — Development build

The first M2 knowledge-base slice, at the `fond-bib` library layer: typed relationships,
reading/workflow note fields, an AI-metadata sidecar, and project-based usage tracking.
GUI/index surfacing of these is deferred (see `docs/M2-SPEC.md`).

### Added — Typed relationships (M2, `fond-bib`)

The first slice of the M2 knowledge-base layer (`docs/M2-SPEC.md` §1). Item relationships
gain typed predicates, upgrading the previous untyped `related` links:

- **`relations:` note frontmatter** with a closed predicate vocabulary (`cites`/`cited-by`,
  `critiques`/`critiqued-by`, `reviews`/`reviewed-by`, `commentary-on`/`has-commentary`,
  `translation-of`/`has-translation`, `edition-of`/`has-edition`, `supersedes`/
  `superseded-by`, `replies-to`/`replied-to-by`, `expands`/`expanded-by`, and the symmetric
  `related`). An unknown predicate is a hard parse error, never a silent broken edge.
- **Automatic inverse maintenance** — asserting `a cites b` writes the forward edge on `a`
  and the `cited-by` inverse on `b`; the symmetric `related` is stored as a plain forward
  edge on both. `Library::{set_relations, add_relation, remove_relation}` keep both sides in
  sync, preserving each note's inbound inverse edges when its own forward edges are edited.
- **`fsck` reconciliation** — `reconcile_relations` (wired into `fsck` report-only; repair
  via `reconcile_relations(true)`) rebuilds derived inverse edges from the forward edges that
  are the source of truth: adds missing, removes orphaned, flags dangling targets. Idempotent.
- **`related` → `relations` migration** — `migrate_related_to_relations` lifts legacy
  untyped links into typed `related` edges and clears the old field; idempotent.

### Added — Reading/workflow fields & AI sidecar (M2, `fond-bib`)

- **Note frontmatter fields** — `progress` (page/of reading position), `cite` (per-entry
  short form + preferred style), and `tasks` (per-item to-dos). All optional and elided when
  empty, so existing notes round-trip byte-identically.
- **`ai/<key>.yml` sidecar** — AI-generated summary/keywords/concepts/claims/counterarguments
  with a provenance header (model id, timestamp, source hash). Committed but never
  authoritative: `write_ai` writes solely to `ai/`, structurally guaranteeing AI output can
  never overwrite curated note/entry fields. `AiMetadata`, `Library::{load_ai, write_ai}`.

### Added — Projects & usage tracking (M2, `fond-bib`)

- **`projects/<slug>.yml`** — a named project declaring the Typst documents it comprises.
  `Project`, `Library::{load_project, save_project, project_slugs}`.
- **Usage scan** — `scan_usage`/`write_usage` parse each project's Typst documents for
  `@key` citations and build the reverse "used in" map, persisted to `.kartoteka/usage.json`
  (derived, gitignored — never written into notes). `fsck` flags project documents that
  don't exist.

## [0.1.0-dev4] — 2026-07-24 — Development build

The full headless roadmap (Milestones 1–5 plus cross-cutting search) is implemented — the
plain-file vault, Zotero migration (BibTeX + SQLite), CSL bibliography output (SBL/Chicago)
and annotated Typst, tantivy search over metadata/notes/annotations/PDF text, PDF text
extraction and embedded annotation import/export via PDFium, and acquisition
(DOI/arXiv/ISBN + drop-a-PDF-in). A GTK4/libadwaita **GUI** (`kartoteka-gtk`) now sits on
top of it, with a flatpak packaging scaffold. Detailed per-milestone notes are below.

### Added — Zotero-parity pass (GUI)

A batch of features bringing the GUI toward Zotero's everyday workflow:

- **Collections sidebar** — a leftmost pane with "All entries" and one row per collection;
  filter the list by collection, create collections, and set an entry's membership.
- **In-app PDF reader** — a **Read** button opens a built-in reader that rasterizes pages
  with PDFium (`fond-doc::render_page` → `gdk::MemoryTexture`), with page navigation and
  zoom. No Poppler (GPL) — pure PDFium (BSD). The system viewer remains as *Open externally*.
- **Add from URL** — scrape a web page's citation `<meta>` tags (Highwire `citation_*`,
  Dublin Core, Open Graph) into an entry and attach a linked PDF when the page offers one.
- **Duplicate detection & merge** — *Find duplicates…* groups entries by DOI / ISBN /
  folded title+year and merges a group into one, folding tags, attachments, annotations,
  and note prose and rewriting collection membership.
- **Bulk PDF import** — *Add folder of PDFs…* recursively identifies and attaches every PDF
  under a folder, and **Find PDF** locates an open-access PDF for a DOI via Unpaywall.
- **Tag manager** — *Manage tags…* renames or deletes any tag library-wide.
- **Sortable list** — sort by Title / Author / Year with an ascending/descending toggle.
- **Manual New item** — a form covering 13 Hayagriva item types with the common fields.
- **Cite-while-you-write** — *Cite…* (Ctrl+K) searches the library and copies a Typst `@key`
  citation to the clipboard; the detail pane also has a **Cite** button.
- **Related items** — link entries to each other (symmetric links stored in note
  frontmatter), navigable from clickable links in the detail pane; plus a **Locate** menu
  (open DOI / Google Scholar).

### Added since dev1 — GTK GUI

- **`kartoteka-ui-gtk`** — the Linux GTK4/libadwaita frontend crate (binary `kartoteka-gtk`),
  a thin shell over `fond-bib`/`fond-index`. Open a library (remembered across launches),
  a sidebar list of entries with a live author/title/key filter, and a detail pane showing
  the selected entry's YAML and note. Follows the Fond house style (adw `ToolbarView`,
  `HeaderBar`, `ToastOverlay`, `navigation-sidebar`). App id
  `io.github.calstfrancis.Kartoteka`.
- **Hamburger menu** with the house-standard **System / Light / Dark** theme toggle
  (persisted), **Reindex search**, and **About**.
- **Acquire dialog** (headerbar `+`) — add a reference by **DOI / arXiv / ISBN**; the
  network lookup runs on a worker thread (UI stays responsive) and the entry is added and
  the list refreshed on completion.
- **Field-scoped search** — the sidebar search now queries the `fond-index` tantivy index
  (`author:`/`title:`/`tag:`/`type:`/`year:`, relevance-ranked), with a substring fallback.
- **Structured detail pane** — title, byline, Type/Key/DOI/ISBN/Tags/Status/Rating rows, PDF
  attachment status (present/missing + size/pages), annotation count, and note prose, with
  **Edit note** and **Open PDF** buttons.
- **Edit note dialog** — edit tags, read status, rating, and prose, written to
  `notes/<key>.md`.
- **Open PDF** — open an entry's attachment in the system viewer.
- **Export bibliography…** (menu) — pick a collection + CSL style + format (reference list
  or annotated `.typ`) and save to a file.
- The search index now opens an existing index on library open rather than rebuilding it
  every launch (rebuild on demand via **Reindex search**).
- **Add PDF…** (menu) — drop a PDF in: identify it (DOI-sniff or embedded metadata) on a
  worker thread, create the entry, and attach the PDF. Needs PDFium at runtime.
- **Drag-and-drop** a PDF onto the window to add it (same identify-and-attach flow).
- **Import…** (menu) — import a BetterBibTeX `.bib` and, optionally, a Zotero
  `zotero.sqlite` (collections + notes), with an overwrite toggle; runs on a worker thread.
- **Back up (git commit)…** (menu) — commit the library to git (local snapshot; init if
  needed). Attachments and `.kartoteka/` are gitignored, so only the plain records commit.
- **GitHub remote push** — **Sign in to GitHub…** via the OAuth device flow (token in the
  system keyring); the backup dialog can push to GitHub after commit, creating the repo and
  remote on first push. In-process via libgit2 with the token as HTTPS credentials (no
  shelling out to `git`). Requires a Kartoteka GitHub OAuth App client id (placeholder in
  `github.rs`).
- **Back up to WebDAV…** (menu) — one-way mirror of the whole library (records + attachment
  blobs, skipping `.kartoteka/`) to a WebDAV server (Nextcloud, pCloud, …). URL/username in
  config, password in the keyring; uploads on a worker thread.
- **Status bar** (house style) — the library path on the left and a `v{version}` button on
  the right that opens the embedded **changelog**.
- **Flatpak packaging** — manifest, desktop entry, AppStream metainfo, placeholder icon,
  and `dev-build.sh`/`publish-flatpak.sh` under `packaging/` (bundles PDFium; see
  `packaging/PACKAGING.md`). Not yet validated against a real flatpak-builder run.

## Milestone detail (headless core)

## [Unreleased] — Milestone 5 (acquisition) — complete

### Added

- **`kartoteka acquire`** — populate an entry from an identifier, generating a fresh key:
  - `--doi <doi>` — doi.org content negotiation (BibTeX).
  - `--arxiv <id>` — routed through the arXiv DataCite DOI (`10.48550/arXiv.<id>`).
  - `--isbn <isbn>` — OpenLibrary lookup, mapped to a Hayagriva entry.
  - `--bibtex-file <path>` — from a local BibTeX file (offline).
- **`kartoteka add-pdf <path>`** — the "drop a PDF in → populated entry" flow: identify the
  paper (`--doi`/`--arxiv`/`--isbn`, else **sniff a DOI from the PDF text**, else build a
  minimal entry from **embedded PDF metadata**), then hash + copy the PDF into
  `attachments/` and record it on the entry. `--key` attaches to an existing entry instead.
- **`fond-bib::acquire`** — blocking HTTP (no async runtime), **feature-gated** behind
  `acquire`, built with **rustls** (no OpenSSL). Includes a brace-aware BibTeX sanitizer
  that repairs the unquoted field values (`month=July`) doi.org sometimes returns.
- **`fond-doc`** — `extract_metadata` (embedded title/author + page count) and a
  dependency-free `find_doi` text scanner.
- `Library::add_bibtex` / `add_entries` (generated keys) and `store_attachment` (hash +
  copy a blob and record it on an entry's note).

## [Unreleased] — Search (cross-cutting) + Milestone 4.2

### Added

- **`fond-index`** — tantivy full-text search over the library: metadata (`author`,
  `title`, `year`, `type`), note prose, annotation snippets, and extracted PDF text, all in
  one index under `.kartoteka/index/` (derived, rebuildable from the files).
- **`kartoteka search <query>`** — free-text plus field scoping (`author:cone
  tag:christology type:book year:1970`), `--limit`, `--json`. Ranked by relevance.
- **`kartoteka reindex`** now also rebuilds the search index; when PDFium is available it
  indexes present PDF attachments' text too (so search reaches inside PDFs).
- Rebuild-from-scratch guarantee tested: deleting `.kartoteka/index/` and reindexing yields
  identical results.

## [Unreleased] — Milestone 4 (documents), slice B: PDF text extraction

### Added

- **`fond-doc`** — PDF text extraction via `pdfium-render`, binding to a native PDFium
  library at runtime (resolved from `PDFIUM_LIB_PATH`, else the system path). `extract_text`
  returns per-page text; `full_text()` is the form fed to search. Text-only build (no image
  feature). PDFium is BSD-3 and never vendored into the repo.
- **`kartoteka pdf-text <key>`** — extract and print the text layer of an entry's present
  PDF attachment (found via its blake3 blob).
- CI now downloads a PDFium prebuilt binary (Linux + Windows) so the extraction test runs
  in CI rather than skipping.

## [Unreleased] — Milestone 4.4: embedded PDF annotations

### Added

- **`kartoteka import-annots <key>`** — read highlights/underlines/strikeouts embedded in
  an entry's PDF attachment into its sidecar (`annots/<key>.json`), capturing the
  highlighted text as the re-anchoring snippet. Idempotent (stable content-derived ids).
- **`kartoteka export-annots <key> -o <pdf>`** — write the sidecar's highlights into a copy
  of the entry's PDF.
- **`fond-doc`** — `extract_annotations` (markup annotations + snippet via the text layer)
  and `embed_highlights`; `fond-bib::Annotation::imported` (stable id) + `AnnotationSidecar::upsert`.
  Round-trip tested (embed → save → extract). With this, **the roadmap is complete**.

## [Unreleased] — Milestone 4 (documents), slice A: annotation sidecar

### Added

- **Annotation sidecar** (`annots/<key>.json`) — the `fond-bib::annotation` model from
  `DATA-MODEL.md`: highlights/underlines/strikeouts/notes anchored on page + quadpoints +
  a text snippet (with surrounding context) for re-anchoring against a differently-produced
  copy of the same PDF. Pretty-printed JSON with stable field order, round-trip tested.
- `Library::load_annotations` / `write_annotations`, and **fsck** validation of sidecars:
  unparseable JSON, filename/inner-key mismatch, and a `pdf_hash` that matches no
  attachment recorded on the entry.
- **`kartoteka annots <key>`** — list an entry's annotations (`--json` for the raw sidecar).

The PDF-touching parts of Milestone 4 (text extraction into the search index, and
importing/exporting embedded PDF annotations) are the next slice; they need `pdfium-render`
and a PDFium native library at runtime.

## [Unreleased] — Milestone 3 (bibliography output)

### Added

- **`kartoteka bib <collection> --style <name>`** — render a collection as a formatted CSL
  reference list. **SBL** (`sbl`) and **Chicago notes** (`chicago-notes`) both work, plus
  `chicago-author-date`, any style in Hayagriva's archive by name or CSL id (e.g. `apa`,
  `ieee`), or an arbitrary `--style-file <path.csl>`. `--html` for HTML output.
- **`kartoteka annotated-bib <collection> --style <name>`** — emit a Typst document pairing
  each rendered reference with its note prose, in the collection's own order. `-o <file>`
  or stdout.
- New `fond-bib::render` module wrapping Hayagriva's CSL `BibliographyDriver`.
- **Bundled SBL style** (`assets/styles/sbl-fullnote-bibliography.csl`, CC BY-SA 3.0) —
  Hayagriva's archive does not carry it. Redistributed verbatim with attribution; see
  `assets/styles/LICENSE-STYLES.md` and `docs/LICENSES.md`.

## [Unreleased] — Milestone 2 (migration)

### Added — slice B: Zotero SQLite augmentation

- **`kartoteka import --from-bibtex <bib> --zotero-db <zotero.sqlite>`** — augment a
  `.bib` import with data only Zotero's store holds. Read-only; never writes to Zotero.
  - **Collections** → `collections/<slug>.yml`, with items linked to citation keys by
    **DOI, then title+year** (the citation key isn't in Zotero's core tables). Empty
    collections (no matched items) are skipped; subcollection parentage noted.
  - **Notes** — Zotero child notes are converted from HTML to Markdown and merged into
    the parent entry's note prose; standalone notes (no parent) are counted and reported.
  - **Migration report** extended: collections created, notes merged, standalone notes
    skipped, and Zotero items referenced by a collection/note that matched no entry.
- New `fond-bib::zotero` module (read-only Zotero reader) and a dependency-free
  HTML→Markdown converter for note bodies. Adds `rusqlite` (bundled SQLite).

### Added — slice A: BibTeX import

- **`kartoteka import --from-bibtex <file>`** — import a BetterBibTeX / BibLaTeX `.bib`
  library. **Citation keys are preserved** so existing `@key` references in Typst
  documents keep working (keys unsafe as a cross-platform filename are skipped and
  reported, never silently remapped).
  - Bibliographic data via Hayagriva's BibLaTeX converter; `keywords` → note `tags`;
    entries stay pure Hayagriva.
  - Attachment `file` references are resolved, hashed (blake3), and copied into
    `attachments/`, with a record written to the note. Handles Zotero's
    `title:path:mimetype` form and `;`-separated lists.
  - **Migration report** of everything that did not map cleanly: key collisions,
    unsafe keys, missing attachment files, and source fields Kartoteka does not track.
  - `--overwrite`, `--no-attachments`, `--attachment-base` flags.
- `today_iso()` date helper (dependency-free) stamps `date-added` on notes created by
  import.

Still to come in Milestone 2: the Zotero SQLite reader (collections, item relations,
proper attachment resolution) and PDF annotation extraction (partly Milestone 4).

## [0.1.0] — unreleased (Milestone 1: the vault)

The headless vault. No UI, no network, no PDFs yet (see `docs/ROADMAP.md`).

### Added

- **Cargo workspace** with the crate split from `docs/ARCHITECTURE.md`: `fond-bib`,
  `fond-vault`, `fond-doc` (stub), `fond-index` (stub), and `kartoteka-cli`. Shared
  `fond-*` crates are MIT; the app crate is proprietary.
- **`fond-bib`** — the on-disk library model:
  - One-key-per-file `entries/<key>.yml`, kept as pure Hayagriva.
  - `notes/<key>.md` with YAML frontmatter (tags, read-status, rating, dates,
    attachment records) and Markdown body; bare-body notes round-trip byte-identically.
  - `collections/<slug>.yml` ordered key lists.
  - Citation-key generation `<lastname><year><titleword>` with ASCII diacritic folding,
    leading-article stripping, and stable `b`/`c`/… collision suffixes.
  - Deterministic `library.yml` regeneration (ascending-key order), committed and always
    reproducible from `entries/`.
- **`fond-vault`** — in-process git via vendored libgit2 (never shells out): init,
  structured status, stage, commit (handles the first commit), a git-config identity
  helper, and a `notify`-based recursive watcher for the future Zerkalo live seam.
- **`kartoteka` CLI** — `init`, `add` (from file or stdin, auto-keys entries), `list`,
  `show`, `reindex`, `fsck`, `status`, `commit`; `--json` on the read commands.
- **`kartoteka fsck`** reports filename/key mismatches, unparseable entries, dangling
  collection references, and missing / orphaned / hash-mismatched attachment blobs
  (blake3), exiting non-zero when anything is found.
- **Tests** — round-trip focused: YAML in → model → YAML out stable; `library.yml`
  regeneration byte-stable and reproducible after deletion; git init → commit → local
  clone → read back; fsck detecting every seeded problem.
- **CI** on Linux and Windows (fmt, clippy `-D warnings`, tests).
- Planning docs under `docs/`: `ARCHITECTURE.md`, `DATA-MODEL.md`, `LICENSES.md`,
  `ROADMAP.md`.
