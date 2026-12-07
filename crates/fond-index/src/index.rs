//! The tantivy full-text search index over a library. Derived, disposable state: it lives
//! under `.kartoteka/index/` and is fully rebuildable from the authoritative files
//! (`docs/ARCHITECTURE.md` §1). It only ever *caches* what the files already say.
//!
//! Indexed fields: `kind`, `key`, `type`, `author`, `title`, `year`, `tag`, `facet`,
//! `container` (the journal, book or show — a course for slides) and `genre` ("Lecture slides,
//! week 8"), plus the
//! un-stored bulk text (`alias`, `identifier`, `note`, `annotation`, `pdftext`, `epubtext`,
//! `ai`). A bare query searches the text fields; field scoping works via the field names,
//! e.g. `author:cone tag:christology facet:discipline year:1970`. AI-generated text is a
//! separate `ai:` field so results from it can be filtered/scoped apart from curated text.
//!
//! `entries/`, `nodes/`, and child/standalone notes (`docs/NOTES-SPEC.md` Tier 1) are all
//! indexed into one schema, discriminated by `kind` (`entry`, `node`, or `note`), so a query
//! can scope to/from either (`kind:node augustine`, `kind:note idea`). A node reuses `title`
//! for its `label`, `type` for its `node-type`, and `note` for its body, and adds
//! `alias`/`identifier` text; nodes have no author/year (`docs/M3-SPEC.md` §5). A `kind:note`
//! document reuses `title` for the note's derived first-line title and `note` for its body,
//! with `key` shaped `<parent key>/<note id>` for a child note or `standalone/<note id>` for
//! one with no parent — split on the first `/` to tell the two apart.

use std::path::Path;

use fond_bib::{entry, Library, NodeType};
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::{Field, Schema, Value, STORED, STRING, TEXT};
use tantivy::{doc, Index, IndexWriter, TantivyDocument};

use crate::error::{IndexError, Result};

/// A plain, UI-agnostic search result. `kind` is `"entry"` or `"node"`; for a node hit
/// `title` carries the node label and `author`/`year` are empty.
#[derive(Debug, Clone)]
pub struct SearchHit {
    pub kind: String,
    pub key: String,
    pub score: f32,
    pub title: String,
    pub author: String,
    pub year: String,
}

#[derive(Clone, Copy)]
struct Fields {
    kind: Field,
    key: Field,
    type_: Field,
    author: Field,
    title: Field,
    year: Field,
    tag: Field,
    facet: Field,
    container: Field,
    genre: Field,
    alias: Field,
    identifier: Field,
    note: Field,
    annotation: Field,
    pdftext: Field,
    epubtext: Field,
    ai: Field,
}

fn build_schema() -> Schema {
    let mut b = Schema::builder();
    b.add_text_field("kind", STRING | STORED);
    b.add_text_field("key", STRING | STORED);
    b.add_text_field("type", STRING | STORED);
    b.add_text_field("author", TEXT | STORED);
    b.add_text_field("title", TEXT | STORED);
    b.add_text_field("year", STRING | STORED);
    b.add_text_field("tag", TEXT | STORED);
    b.add_text_field("facet", TEXT | STORED);
    b.add_text_field("container", TEXT);
    b.add_text_field("genre", TEXT);
    b.add_text_field("alias", TEXT);
    b.add_text_field("identifier", TEXT);
    b.add_text_field("note", TEXT);
    b.add_text_field("annotation", TEXT);
    b.add_text_field("pdftext", TEXT);
    b.add_text_field("epubtext", TEXT);
    b.add_text_field("ai", TEXT);
    b.build()
}

impl Fields {
    /// Resolve every schema field by name. Returns `SchemaMismatch` if the on-disk index was
    /// built by an older version whose schema lacks a field this build expects (e.g. `kind`,
    /// added for nodes) — the caller rebuilds rather than crashing. The index is disposable
    /// derived state, so a schema change just means "rebuild from the authoritative files."
    fn of(schema: &Schema) -> Result<Fields> {
        let f = |name: &str| {
            schema
                .get_field(name)
                .map_err(|_| IndexError::SchemaMismatch(name.to_string()))
        };
        Ok(Fields {
            kind: f("kind")?,
            key: f("key")?,
            type_: f("type")?,
            author: f("author")?,
            title: f("title")?,
            year: f("year")?,
            tag: f("tag")?,
            facet: f("facet")?,
            container: f("container")?,
            genre: f("genre")?,
            alias: f("alias")?,
            identifier: f("identifier")?,
            note: f("note")?,
            annotation: f("annotation")?,
            pdftext: f("pdftext")?,
            epubtext: f("epubtext")?,
            ai: f("ai")?,
        })
    }
}

/// The kebab-case string for a node type, matching the on-disk `node-type:` value.
fn node_type_str(t: NodeType) -> &'static str {
    match t {
        NodeType::Person => "person",
        NodeType::Concept => "concept",
        NodeType::School => "school",
        NodeType::Event => "event",
        NodeType::Place => "place",
        NodeType::WorkUncataloged => "work-uncataloged",
    }
}

/// `fs::remove_dir_all`, tolerant of a background filesystem-watcher thread (tantivy's
/// `MmapDirectory` sets one up for any reader built with the default reload policy) still
/// touching a file inside `dir` from a not-yet-dropped previous `Index`/`SearchIndex` — that
/// race surfaces as a transient `ENOTEMPTY` on the final `rmdir`, not on any specific file, so
/// there's nothing narrower to synchronize on here than a short retry. Callers should still
/// prefer dropping any live `SearchIndex` over the same `dir` first; this is a safety net for
/// when that isn't possible (e.g. a caller elsewhere in the app that outlives this call).
fn remove_dir_all_retrying(dir: &Path) -> std::io::Result<()> {
    const ATTEMPTS: u32 = 20;
    const DELAY: std::time::Duration = std::time::Duration::from_millis(25);
    for attempt in 0..ATTEMPTS {
        match std::fs::remove_dir_all(dir) {
            Ok(()) => return Ok(()),
            // raw_os_error, not ErrorKind::DirectoryNotEmpty — that variant only stabilized in
            // Rust 1.83, above this workspace's 1.80 MSRV. 39 is ENOTEMPTY on Linux, the only
            // platform this app targets.
            Err(e) if e.raw_os_error() == Some(39) && attempt + 1 < ATTEMPTS => {
                std::thread::sleep(DELAY);
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!("loop always returns before exhausting ATTEMPTS")
}

/// The sibling directory a rebuild is staged in before being swapped into place.
fn staging_dir(dir: &Path) -> std::path::PathBuf {
    let mut name = dir
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| "index".into());
    name.push(".building");
    dir.with_file_name(name)
}

/// An opened search index, ready to query.
pub struct SearchIndex {
    index: Index,
    fields: Fields,
}

impl SearchIndex {
    fn from_index(index: Index) -> Result<SearchIndex> {
        let fields = Fields::of(&index.schema())?;
        Ok(SearchIndex { index, fields })
    }

    /// Open an existing index directory. Returns `SchemaMismatch` if the on-disk index predates
    /// a schema change in this build — callers should rebuild in that case.
    pub fn open(dir: &Path) -> Result<SearchIndex> {
        let index = Index::open_in_dir(dir)?;
        Self::from_index(index)
    }

    /// Rebuild the index from scratch out of the library's authoritative files. `pdf_text`
    /// supplies extracted PDF text per key (so PDFium stays out of this crate) and
    /// `epub_text` supplies extracted EPUB chapter text per key (so `zip`/`quick-xml`
    /// parsing stays out of this crate too); return `None` from either to index no such text
    /// for a key — an entry with neither attachment (or an unavailable extractor) just gets
    /// an empty field, same as always.
    ///
    /// The new index is built in a sibling directory and only swapped in once it is complete,
    /// so a failure part-way through leaves the previous (working) index exactly as it was —
    /// this used to delete the old index first, so any error left search with no index at all.
    /// A single unparseable entry, note, sidecar or AI file no longer aborts the build either;
    /// that record is indexed with what could be read (`fsck` reports the corrupt file).
    pub fn rebuild<F, G>(
        library: &Library,
        dir: &Path,
        pdf_text: F,
        epub_text: G,
    ) -> Result<SearchIndex>
    where
        F: FnMut(&str) -> Option<String>,
        G: FnMut(&str) -> Option<String>,
    {
        let staging = staging_dir(dir);
        if staging.exists() {
            remove_dir_all_retrying(&staging).map_err(|e| IndexError::Io {
                path: staging.clone(),
                source: e,
            })?;
        }
        if let Err(e) = Self::build_into(library, &staging, pdf_text, epub_text) {
            let _ = remove_dir_all_retrying(&staging);
            return Err(e);
        }
        if dir.exists() {
            remove_dir_all_retrying(dir).map_err(|e| IndexError::Io {
                path: dir.to_path_buf(),
                source: e,
            })?;
        }
        std::fs::rename(&staging, dir).map_err(|e| IndexError::Io {
            path: dir.to_path_buf(),
            source: e,
        })?;
        Self::open(dir)
    }

    fn build_into<F, G>(
        library: &Library,
        dir: &Path,
        mut pdf_text: F,
        mut epub_text: G,
    ) -> Result<()>
    where
        F: FnMut(&str) -> Option<String>,
        G: FnMut(&str) -> Option<String>,
    {
        std::fs::create_dir_all(dir).map_err(|e| IndexError::Io {
            path: dir.to_path_buf(),
            source: e,
        })?;

        let schema = build_schema();
        // Infallible here: `build_schema` is this build's own schema, so every field resolves.
        let fields = Fields::of(&schema).expect("freshly built schema has all fields");
        let index = Index::create_in_dir(dir, schema)?;
        let mut writer: IndexWriter = index.writer(50_000_000)?;

        for key in library.keys_sorted()? {
            let Ok(parsed) = library.load_entry(&key) else {
                continue;
            };
            let e = &parsed.entry;

            let title = entry::title_string(e).unwrap_or_default();
            let author = entry::author_names(e);
            let year = entry::year(e).map(|y| y.to_string()).unwrap_or_default();
            let type_ = format!("{:?}", e.entry_type()).to_lowercase();

            let (tags, facets, note_body) = match library.load_note(&key).ok().flatten() {
                Some(note) => {
                    // Facets: index each faceted tag's name plus its full `name:value` so
                    // `facet:discipline` scoping finds items that carry that facet.
                    let facets = note
                        .frontmatter
                        .tags
                        .iter()
                        .filter_map(|t| {
                            fond_bib::split_facet(t)
                                .0
                                .map(|facet| format!("{facet} {t}"))
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    (note.frontmatter.tags.join(" "), facets, note.body)
                }
                None => (String::new(), String::new(), String::new()),
            };

            // AI-generated text, indexed into its own field so it can be scoped/filtered
            // apart from curated text (`ai:` in a query).
            let ai_text = library
                .load_ai(&key)
                .ok()
                .flatten()
                .map(|ai| {
                    let mut parts: Vec<String> = Vec::new();
                    parts.extend(ai.summary);
                    parts.extend(ai.keywords);
                    parts.extend(ai.concepts);
                    parts.extend(ai.claims);
                    parts.extend(ai.counterarguments);
                    parts.join(" ")
                })
                .unwrap_or_default();

            let annotation = library
                .load_annotations(&key)
                .ok()
                .flatten()
                .map(|s| {
                    s.annotations
                        .iter()
                        .flat_map(|a| a.snippet.iter().chain(a.note.iter()))
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();

            let pdf = pdf_text(&key).unwrap_or_default();
            let epub = epub_text(&key).unwrap_or_default();

            writer.add_document(doc!(
                fields.kind => "entry",
                fields.key => key.clone(),
                fields.type_ => type_,
                fields.author => author,
                fields.title => title,
                fields.year => year,
                fields.tag => tags,
                fields.facet => facets,
                fields.container => entry::container_title(e),
                fields.genre => entry::genre_text(e),
                fields.note => note_body,
                fields.annotation => annotation,
                fields.pdftext => pdf,
                fields.epubtext => epub,
                fields.ai => ai_text,
            ))?;
        }

        // Nodes: indexed into the same schema, discriminated by `kind:node`. A node reuses
        // `title` (label), `type` (node-type), and `note` (body), plus `alias`/`identifier`.
        for slug in library.node_slugs()? {
            // An unparseable node is skipped (fsck reports it) rather than failing the build.
            let Ok(node) = library.load_node(&slug) else {
                continue;
            };
            let fm = &node.frontmatter;
            let aliases = fm.aliases.join(" ");
            // Index both each identifier's scheme and value ("wikidata Q8018"), so a query
            // can find a node by either.
            let identifiers = fm
                .identifiers
                .iter()
                .map(|(scheme, value)| format!("{scheme} {value}"))
                .collect::<Vec<_>>()
                .join(" ");

            writer.add_document(doc!(
                fields.kind => "node",
                fields.key => slug.clone(),
                fields.type_ => node_type_str(fm.node_type),
                fields.title => fm.label.clone(),
                fields.alias => aliases,
                fields.identifier => identifiers,
                fields.note => node.body.clone(),
            ))?;
        }

        // Child and standalone notes (`docs/NOTES-SPEC.md` Tier 1): indexed as their own
        // `kind:note` documents rather than concatenated into the parent entry's `note` field,
        // so a search result can point at *which* note matched. `key` is `<parent
        // key>/<note id>` for a child note, or `standalone/<note id>` for one with no parent —
        // a caller splits on the first `/` to tell the two apart and navigate to either.
        for key in library.keys_sorted()? {
            for id in library.child_note_ids(&key)? {
                let Ok(note) = library.load_child_note(&key, &id) else {
                    continue;
                };
                writer.add_document(doc!(
                    fields.kind => "note",
                    fields.key => format!("{key}/{id}"),
                    fields.title => note.title(),
                    fields.tag => note.frontmatter.tags.join(" "),
                    fields.note => note.body.clone(),
                ))?;
            }
        }
        for id in library.standalone_note_ids()? {
            let Ok(note) = library.load_standalone_note(&id) else {
                continue;
            };
            writer.add_document(doc!(
                fields.kind => "note",
                fields.key => format!("standalone/{id}"),
                fields.title => note.title(),
                fields.tag => note.frontmatter.tags.join(" "),
                fields.note => note.body.clone(),
            ))?;
        }

        writer.commit()?;
        Ok(())
    }

    /// Run a query. Bare terms search the text fields; field scoping (`author:`, `tag:`,
    /// `type:`, `year:`, `title:`, `kind:`, `container:`, `genre:`) works via field names — e.g. `kind:node augustine`
    /// to restrict to nodes, or `type:person` for person nodes.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>> {
        let reader = self.index.reader()?;
        let searcher = reader.searcher();

        let default_fields = vec![
            self.fields.title,
            self.fields.author,
            self.fields.tag,
            self.fields.facet,
            self.fields.container,
            self.fields.genre,
            self.fields.alias,
            self.fields.identifier,
            self.fields.note,
            self.fields.annotation,
            self.fields.pdftext,
            self.fields.epubtext,
            self.fields.ai,
        ];
        let parser = QueryParser::for_index(&self.index, default_fields);
        let query = parser
            .parse_query(query)
            .map_err(|e| IndexError::Query(e.to_string()))?;

        let top = searcher.search(&query, &TopDocs::with_limit(limit))?;
        let mut hits = Vec::with_capacity(top.len());
        for (score, address) in top {
            let doc: TantivyDocument = searcher.doc(address)?;
            let get = |field: Field| {
                doc.get_first(field)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            hits.push(SearchHit {
                kind: get(self.fields.kind),
                key: get(self.fields.key),
                score,
                title: get(self.fields.title),
                author: get(self.fields.author),
                year: get(self.fields.year),
            });
        }
        Ok(hits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An index left on disk by a build predating the `kind` field (added for nodes) must not
    /// crash `open` — it should report `SchemaMismatch` so callers rebuild. This reproduces the
    /// dev7 launch abort (`FieldNotFound("kind")`) against a real user's older index.
    #[test]
    fn open_reports_schema_mismatch_for_legacy_index() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();

        // A legacy schema: like today's minus the fields added later (`kind`, `alias`,
        // `identifier`). Writing an index with it mimics a pre-nodes on-disk index.
        let mut b = Schema::builder();
        b.add_text_field("key", STRING | STORED);
        b.add_text_field("type", STRING | STORED);
        b.add_text_field("author", TEXT | STORED);
        b.add_text_field("title", TEXT | STORED);
        b.add_text_field("year", STRING | STORED);
        b.add_text_field("tag", TEXT | STORED);
        b.add_text_field("facet", TEXT | STORED);
        b.add_text_field("note", TEXT);
        b.add_text_field("annotation", TEXT);
        b.add_text_field("pdftext", TEXT);
        b.add_text_field("ai", TEXT);
        Index::create_in_dir(path, b.build()).unwrap();

        match SearchIndex::open(path) {
            Err(IndexError::SchemaMismatch(field)) => assert_eq!(field, "kind"),
            Err(e) => panic!("expected SchemaMismatch, got a different error: {e}"),
            Ok(_) => panic!("expected SchemaMismatch, but open succeeded"),
        }
    }

    /// A current-schema index opens cleanly.
    #[test]
    fn open_succeeds_for_current_schema() {
        let dir = tempfile::tempdir().unwrap();
        Index::create_in_dir(dir.path(), build_schema()).unwrap();
        assert!(SearchIndex::open(dir.path()).is_ok());
    }
}
