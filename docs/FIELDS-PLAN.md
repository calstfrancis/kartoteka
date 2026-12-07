# Kartoteka — Full field set & multi-role creators

Status: **all six phases done 2026-12-01 (uncommitted, unreleased; CHANGELOG "Unreleased").**
Cal approved 4–6 the same day, and also asked for editable citation keys (done: `Library::rename_key`,
the pencil next to the key, `kartoteka rename-key`).

Cal's ask (2026-12-01): "fields for books being parts of series, etc… basically all the
fields Zotero and Mendeley offer for entries. Also, it should be easy to assign multiple
roles to creators (editor and commentator, e.g.)."

The governing constraint is `DATA-MODEL.md`'s: **`entries/<key>.yml` stays pure
Hayagriva.** Almost every Zotero/Mendeley field turns out to have a Hayagriva home, so
nearly everything lands in the entry and reaches citations (and Typst). The handful that
don't fit go in the note frontmatter, the same place custom-field values already live.

---

## Field map

Shapes were chosen by rendering candidates through Chicago (notes + author-date), APA, MLA
and SBL, the same way `item_kind.rs`'s shapes were.

| Zotero / Mendeley field | Hayagriva home | Renders? |
|---|---|---|
| Series / Series Title | series parent's `title` (see **Series** below) | ✅ Chicago, MLA, SBL (APA omits series by design) |
| Series Number | series parent's `volume` (CSL `collection-number`) | ✅ |
| Series Editor (creator) | series parent's `editor` (CSL `collection-editor`) | ✅ |
| Short Title | `title: {value, short}` | ✅ (styles that use short titles) |
| Journal Abbr | container `title.short` | ✅ |
| Date (full) | `date` (`YYYY`, `YYYY-MM`, `YYYY-MM-DD`) | ✅ |
| Edition | `edition` | ✅ |
| # of Volumes | `volume-total` | ✅ |
| # of Pages | `page-total` | ✅ where the style prints it |
| Chapter (number) | `chapter` | ✅ |
| Language | `language` | ✅ |
| Abstract | `abstract` | — (not printed, indexed/searchable) |
| Extra | `note` | ✅ some styles print it |
| Archive / Loc. in Archive | `archive` / `archive-location` | ✅ |
| Call Number | `call-number` | ✅ |
| Accessed | `url: {value, date}` | ✅ |
| ISSN, PMID, PMCID, arXiv | `serial-number.{issn,pmid,pmcid,arxiv}` | ✅ |
| Report / Patent / Docket number | `serial-number.serial` (CSL `number`) | ✅ |
| Version | `serial-number.version` | ✅ (software, datasets) |
| Original date / publisher / place / title (Mendeley "Original publication") | `parent: {type: original, …}` | ✅ "(1937) 1999", "Originally published as…" |
| Institution / University | `publisher` (thesis, report) | ✅ |
| Authority / Court / Organization | `organization` (CSL `authority`) | ✅ legal styles |
| Thesis type, Report type, Medium/Format | `genre` | ✅ |
| Place (conference/event) | top-level `location` | ✅ |

**Not representable in Hayagriva → note frontmatter `record:` map** (phase 4, `fond_bib::record`):
Rights, Library Catalog, Medium/format, Scale, System, Programming language, Country, Legal
status, Code, Section, Session, Legislative body, Department, Reprint edition. Same storage idea as
custom fields, but a fixed, built-in set, each shown for the kinds it applies to.

Already covered elsewhere: Tags/Keywords (note `tags:`), Date Added (note `date-added`),
Citation key (the filename), Notes (note body).

### Series

Hayagriva resolves CSL's `collection-*` variables from a specific parent
(`Entry::get_collection`): for a book/anthology/periodical/proceedings/reference it's a
direct parent of **the same type or `anthology`**; for a part (chapter, article, paper) it's
the *container's* such parent. So:

- **Book, Anthology, Proceedings, Reference, Periodical** → series is the entry's own parent
  of the same type or `anthology`. New series parents are written as **`anthology`**: a
  `book`-typed one is also what Hayagriva calls a multi-volume set, and a book with its own
  `volume:` then renders "Vol. 3, pt. 3" in Chicago. Read accepts `book` too, since that's
  what BibTeX import produces.
- **Chapter, anthology piece, article, conference paper** → series lives on the container
  ("In *Big Anthology*. Studies in Things 7.", "*JTS*, New Series").
- "Published in" (container) is now the **Hayagriva container** (excluding the series and
  `original` parents), not blindly the first parent, so a book's series no longer shows up
  as "Published in".

### Known rendering limitation

The same person as editor **and** translator renders as "Ed. & Trans." in APA and SBL, but
Chicago and MLA print "Edited and translated by X" **twice**. Hayagriva merges the two lists
correctly inside one `<names>` element; those styles name the variables in two places.
That's upstream (Hayagriva/style), not Kartoteka data. Worth reporting to Hayagriva. Commentator
(and annotator, foreword, …) is stored and shown but printed by no CSL style, because CSL
has no variable for it.

---

## Multi-role creators

On disk this is native Hayagriva: the same person is listed under each role
(`editor: [Roe, Rick]` + `affiliated: [{role: commentator, names: [Roe, Rick]}]`).

In the editor: **one row per person**, with the role dropdown replaced by a role button
("Editor, Commentator") that opens a popover of checkboxes. Rows with identical names are
grouped when loaded; saving expands each row into one creator per role. Order still matters
per role (first author = sort author). The `fond_bib::Creator` model stays one-role-per-value,
so nothing else that reads creators changes.

**Series editor** joins the role list; it's stored on the series parent, not the entry.

---

### Shapes of the new kinds

| Kind | Shape | Why |
|---|---|---|
| Newspaper / Magazine article | `article` > `newspaper` | `article` > `periodical` drops the full date (APA, SBL) |
| Encyclopedia entry, Conference paper | `chapter` > `book`/`anthology` | `entry` > `reference` and `article` > `proceedings` misplace or repeat the work's title |
| Report section | `chapter` > `report` | |
| Preprint | `article`, genre "Preprint" | |
| Letter / Email / Sermon | `manuscript`, genre "Letter" / "Email" / "Sermon" | |
| Presentation | `misc` > `conference`, genre "Paper presentation" | the conference is CSL's event |
| Slides (added after 0.27.0) | `misc` > `conference`, genre "Lecture slides"; the course is the event, "Institution, City" the event's `location` | a `publisher` plus a `url` makes Chicago drop the event; told apart from Presentation by genre, which `kind_of` tries before the parent |
| Slides' week or class (after 0.28.0) | in the genre: "Lecture slides, week 8" (`item_kind::slides_week`/`genre_with_week`) | the only place every style prints it, SBL included; `serial-number` prints "Lecture Slides No. Week 8", `volume`/`issue` "Vol."/"no." |
| Web page | `web` > `web` | |
| Blog post | `article` > `blog` | `post` > `blog` is left out of Chicago's bibliography |
| Forum post | `post` > `thread` | |
| Film | `video`, genre "Film" | |
| Artwork / Map | `artwork` / genre "Map" | |
| Software / Dataset | `repository` / genre "Data set" | APA adds [Computer software] itself |
| Patent | `patent` | |
| Legal case | `case` > `book` (the reporter), title `Doe {v.} Roe` | Hayagriva title-cases "v." |
| Statute / Bill | `legislation` | Hayagriva makes it a bill when there is no publisher |

## Phases

1. **Core fields** (`fond-bib`): extend `EntryFields` with the Hayagriva-backed fields above;
   type-aware container/series/original resolution; read + diff-apply; round-trip and
   rendering tests.
2. **Multi-role creators**: grouped rows + role popover in `creator_editor.rs`; series-editor
   role; equivalence check so re-ordered expansion doesn't trigger a write.
3. **Editor UI**: per-kind field sets, the rest under an "All fields" expander (remembered);
   any field that already holds a value is always visible, so nothing is ever hidden.
4. **Record-only fields** ✅: note frontmatter `record:` for the non-Hayagriva fields above,
   saved on their own (`Library::set_record`), merged on duplicate merge.
5. **Import/lookup** ✅:
   - `import::normalize_bibtex_entry`, used by pasted/DOI/arXiv BibTeX and `.bib` import:
     - series number from the host's `issue` to the series' `volume`, with the series
       parent typed `anthology`;
     - `shortjournal`, `pagetotal`, `pmid`, `pmcid`, `orig*`;
     - Better BibTeX's `@jurisdiction`, `@legislation`, `@letter`, `@artwork`, `@movie`,
       `@audio`, `@software`, `@dataset` and `entrysubtype`.
   - RIS/CSL-JSON `Work`s are written through `apply_fields_to_yaml` (the editor's own
     writer), with every field and type mapped. Record fields and `item-type` go to the note.
   - OpenLibrary adds series and language. A page added from a link gets today as its
     access date.
6. **Item types** ✅: 15 new kinds (Magazine article, Encyclopedia or dictionary entry, Report
   section, Preprint, Letter, Email, Presentation, Forum post, Film, Artwork, Map, Software,
   Dataset, Patent, Legal case, Statute, Bill), each shape chosen by rendering it through the
   four styles. Not done: Hearing, Standard, Instant message (no shape that cites well; RIS
   `STAND` reads as Report).

## Decisions

- **D1** Non-Hayagriva fields → note frontmatter, never the entry (invariant).
- **D2** New series parents are `anthology`-typed; `book`-typed ones are read too.
- **D3** Kind-relevant fields shown, the rest behind "All fields"; a field with a value is
  always shown.
- **D4** Multi-role = one row per person, roles via checkbox popover; on disk the person is
  repeated per role (Hayagriva-native).
- **D5** Series editor is a creator role stored on the series parent.
- **D6** When two kinds cite identically, they share one Hayagriva shape: magazine and
  newspaper articles; encyclopedia entries, conference papers and book chapters; bills and
  statutes. The kind the user picked is `record: {item-type}` in the note (`Match::Hint`),
  and the hint is ignored if the entry's shape no longer fits it. Printing a discriminating
  genre was rejected because genre always prints.
- **D7** Old shapes that cite badly are rewritten into the kind's shape (`ItemKind::reads`,
  `reshape: true`) only alongside a real edit, never on open or tab:
  - `newspaper` > `periodical`;
  - `conference` > `proceedings`;
  - `blog` > `periodical`;
  - `web` > `periodical`;
  - `entry` > `reference`.

  BibTeX's `article` > `proceedings` is read as a conference paper but left alone.
- **D8** Renaming a citation key never edits Typst documents; it lists the project documents
  that still cite the old key.
