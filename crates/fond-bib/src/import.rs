//! Migration import from Zotero. Slice A: the BetterBibTeX `.bib` importer (roadmap 2.1,
//! 2.3, 2.4, 2.6). Slice B augments a `.bib` import from the Zotero SQLite store —
//! collections and standalone/child notes — linking Zotero items to citation keys by DOI
//! then title+year (roadmap 2.2, 2.3-collections).
//!
//! Imported entries **keep their original citation keys** — regenerating them would break
//! every `@key` reference in the user's existing Typst documents. Anything that does not
//! map cleanly is collected into [`ImportReport`] rather than dropped silently.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use biblatex::{Bibliography, ChunksExt};

use crate::collection::Collection;
use crate::error::{BibError, Result};
use crate::key::ascii_fold;
use crate::library::Library;
use crate::note::Attachment;
use crate::{entry, util, zotero};

/// Options controlling an import run.
#[derive(Debug, Clone)]
pub struct ImportOptions {
    /// Overwrite an entry whose key already exists. Default: false (skip + report).
    pub overwrite: bool,
    /// Hash and copy referenced attachment files into `attachments/`. Default: true.
    pub copy_attachments: bool,
    /// Directory that relative attachment paths are resolved against (e.g. the folder the
    /// `.bib` was exported to). Absolute paths ignore this.
    pub attachment_base: Option<PathBuf>,
    /// Optional Zotero `zotero.sqlite` to augment the import with collections and notes.
    /// Items are matched to the imported entries by DOI, then title+year.
    pub zotero_db: Option<PathBuf>,
}

impl Default for ImportOptions {
    fn default() -> Self {
        ImportOptions {
            overwrite: false,
            copy_attachments: true,
            attachment_base: None,
            zotero_db: None,
        }
    }
}

/// The outcome of an import: what came in cleanly, and everything that did not.
#[derive(Debug, Default)]
pub struct ImportReport {
    /// Keys written.
    pub imported: Vec<String>,
    /// Keys already present and left untouched (no `--overwrite`).
    pub skipped_key_collisions: Vec<String>,
    /// Source keys unsafe as a cross-platform filename; skipped rather than remapped
    /// (remapping would silently break citations). `(key, reason)`.
    pub skipped_unsafe_keys: Vec<(String, String)>,
    /// Non-fatal parse diagnostics from the biblatex extras pass.
    pub parse_warnings: Vec<String>,
    /// Fields present in the source that Kartoteka did not explicitly map, so they may not
    /// have survived into the entry. `(key, field names)`.
    pub unmapped_fields: Vec<(String, Vec<String>)>,
    /// `(key, tag count written to the note)`.
    pub tags_written: Vec<(String, usize)>,
    /// `(key, blake3 hex)` for attachment files found, hashed, and copied.
    pub attachments_copied: Vec<(String, String)>,
    /// `(key, referenced path)` for attachment files that could not be found.
    pub attachments_missing: Vec<(String, String)>,

    // --- Zotero SQLite augmentation (slice B) ---
    /// Collection slugs written to `collections/`.
    pub collections_created: Vec<String>,
    /// Number of Zotero child notes merged into entry notes.
    pub notes_imported: usize,
    /// Zotero standalone notes (no parent item) that could not be attached to a key.
    pub standalone_notes_skipped: usize,
    /// Zotero items referenced by a collection or note that did not match any imported
    /// entry (by DOI or title+year). A human-readable label per item.
    pub zotero_unmatched: Vec<String>,
}

impl ImportReport {
    pub fn is_clean(&self) -> bool {
        self.skipped_key_collisions.is_empty()
            && self.skipped_unsafe_keys.is_empty()
            && self.parse_warnings.is_empty()
            && self.unmapped_fields.is_empty()
            && self.attachments_missing.is_empty()
            && self.zotero_unmatched.is_empty()
            && self.standalone_notes_skipped == 0
    }
}

/// biblatex field names that Hayagriva's converter maps, or that we handle ourselves
/// (`keywords` → tags, `file` → attachment). Anything outside this set is flagged as
/// possibly-unmapped in the report.
const KNOWN_FIELDS: &[&str] = &[
    "title",
    "shorttitle",
    "author",
    "editor",
    "translator",
    "date",
    "year",
    "month",
    "day",
    "publisher",
    "location",
    "address",
    "journal",
    "journaltitle",
    "booktitle",
    "series",
    "volume",
    "number",
    "issue",
    "pages",
    "pagetotal",
    "edition",
    "chapter",
    "doi",
    "isbn",
    "issn",
    "url",
    "urldate",
    "note",
    "abstract",
    "language",
    "keywords",
    "file",
    "organization",
    "institution",
    "school",
    "howpublished",
    "type",
    "eprint",
    "eprinttype",
    "archiveprefix",
    "primaryclass",
    "annotation",
    "annote",
    "subtitle",
    "titleaddon",
    "shortjournal",
    "langid",
    "pmid",
    "eid",
    "crossref",
    "origdate",
    "origtitle",
    "origpublisher",
    "origlocation",
    "pmcid",
    "entrysubtype",
    "eventdate",
    "venue",
];

/// The BibLaTeX type of `extra`, lowercased (`jurisdiction`, `software`, …).
fn bib_type(extra: &biblatex::Entry) -> String {
    match &extra.entry_type {
        biblatex::EntryType::Unknown(name) => name.to_lowercase(),
        known => known.to_string(),
    }
}

/// Put right what Hayagriva's BibTeX conversion leaves out or files where citation styles
/// don't look (`docs/FIELDS-PLAN.md` phase 5), returning the corrected entry and, for a kind
/// written like another, the `item-type` its note should record. `extra` is the same record
/// read by `biblatex` directly, when that parse succeeded.
///
/// - A series' number: Hayagriva files it as the book's own `issue` and types the series
///   parent `book`. It becomes the series' `volume` (CSL `collection-number`), in an
///   `anthology`-typed series.
/// - Fields Hayagriva drops: `shortjournal`, `pagetotal`, `pmid`, `pmcid`, `origdate`,
///   `origtitle`, `origpublisher`, `origlocation`.
/// - Better BibTeX's types for Zotero items Hayagriva reads as `misc` (`@jurisdiction`,
///   `@legislation`, `@letter`, `@artwork`, `@movie`, `@audio`, …), `@software`, and an
///   `@article`'s `entrysubtype` (magazine, newspaper), into Kartoteka's shapes for them.
///
/// Never fails: anything that can't be applied leaves the entry as Hayagriva made it.
pub fn normalize_bibtex_entry(
    entry: &hayagriva::Entry,
    extra: Option<&biblatex::Entry>,
) -> (hayagriva::Entry, Option<&'static str>) {
    match try_normalize_bibtex(entry, extra) {
        Ok(Some((fixed, hint))) => (fixed, hint),
        _ => (entry.clone(), None),
    }
}

fn try_normalize_bibtex(
    entry: &hayagriva::Entry,
    extra: Option<&biblatex::Entry>,
) -> Result<Option<(hayagriva::Entry, Option<&'static str>)>> {
    let yaml = entry::serialize_entry(entry)?;
    let current = entry::read_fields(entry);
    let mut edited = current.clone();
    let mut hint = None;
    let field = |name: &str| -> String {
        extra
            .and_then(|e| e.get(name))
            .map(|chunks| chunks.format_verbatim().trim().to_string())
            .unwrap_or_default()
    };
    let fill = |slot: &mut String, value: String| {
        if slot.trim().is_empty() && !value.is_empty() {
            *slot = value;
        }
    };

    if let Some(extra) = extra {
        let set_genre = |f: &mut entry::EntryFields, genre: &str| {
            if f.genre.trim().is_empty() {
                f.genre = genre.to_string();
            }
        };
        match bib_type(extra).as_str() {
            "software" => edited.entry_type = "repository".into(),
            "dataset" => set_genre(&mut edited, "Data set"),
            "jurisdiction" => {
                edited.entry_type = "case".into();
                if !edited.container.is_empty() {
                    edited.parent_type = "book".into();
                }
            }
            "legislation" | "legal" => edited.entry_type = "legislation".into(),
            "letter" => {
                edited.entry_type = "manuscript".into();
                set_genre(&mut edited, "Letter");
            }
            "artwork" | "image" => edited.entry_type = "artwork".into(),
            "movie" => {
                edited.entry_type = "video".into();
                set_genre(&mut edited, "Film");
            }
            "video" => edited.entry_type = "video".into(),
            "audio" | "music" => edited.entry_type = "audio".into(),
            "article" => match field("entrysubtype").to_lowercase().as_str() {
                "magazine" => {
                    edited.parent_type = "newspaper".into();
                    hint = Some("magazine-article");
                }
                "newspaper" => edited.parent_type = "newspaper".into(),
                _ => {}
            },
            _ => {}
        }
        if !edited.container.is_empty() {
            fill(&mut edited.container_short, field("shortjournal"));
        }
        fill(&mut edited.page_total, field("pagetotal"));
        fill(&mut edited.pmid, field("pmid"));
        fill(&mut edited.pmcid, field("pmcid"));
        fill(&mut edited.original_date, field("origdate"));
        fill(&mut edited.original_title, field("origtitle"));
        fill(&mut edited.original_publisher, field("origpublisher"));
        fill(&mut edited.original_location, field("origlocation"));
    }

    // A book's (or a chapter's book's) series number, filed as the book's own issue.
    let host_is_book = if entry::series_host_is_entry(&current.entry_type) {
        matches!(
            current.entry_type.as_str(),
            "book" | "anthology" | "proceedings" | "reference"
        )
    } else {
        matches!(
            current.parent_type.as_str(),
            "book" | "anthology" | "proceedings" | "reference"
        )
    };
    let mut series_fixed = false;
    if host_is_book
        && !edited.series.is_empty()
        && edited.series_number.is_empty()
        && !edited.issue.is_empty()
    {
        edited.series_number = std::mem::take(&mut edited.issue);
        series_fixed = true;
    }

    if edited == current {
        return Ok(None);
    }
    // (Writing the series number also re-types a `book` series as an `anthology`.)
    let fixed_yaml = entry::apply_fields_to_yaml(&yaml, &current, &edited)?;
    let fixed = entry::parse_single(&fixed_yaml, Path::new("<bibtex import>"))?.entry;
    if series_fixed && entry::read_fields(&fixed).series_number.is_empty() {
        return Ok(None);
    }
    Ok(Some((fixed, hint)))
}

/// Parse BibTeX/BibLaTeX into entries with [`normalize_bibtex_entry`] applied, each with the
/// `item-type` its note should record, if any.
pub fn parse_bibtex_normalized(
    source: &str,
) -> Result<Vec<(hayagriva::Entry, Option<&'static str>)>> {
    let library = hayagriva::io::from_biblatex_str(source).map_err(|errors| {
        let joined = errors
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("; ");
        BibError::Import {
            message: format!("could not parse BibLaTeX: {joined}"),
        }
    })?;
    let extras = Bibliography::parse(source).ok();
    Ok(library
        .iter()
        .map(|e| normalize_bibtex_entry(e, extras.as_ref().and_then(|b| b.get(e.key()))))
        .collect())
}

impl Library {
    /// Import a BetterBibTeX / BibLaTeX `.bib` source string. Writes entries (keys
    /// preserved), tags into notes, and attachment records; regenerates `library.yml`.
    pub fn import_bibtex(&self, source: &str, opts: &ImportOptions) -> Result<ImportReport> {
        let mut report = ImportReport::default();

        // Bibliographic data via Hayagriva (clean Entry objects, keys preserved).
        let library = hayagriva::io::from_biblatex_str(source).map_err(|errors| {
            let joined = errors
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            BibError::Yaml {
                path: Path::new("<bibtex import>").to_path_buf(),
                message: format!("could not parse BibLaTeX source: {joined}"),
            }
        })?;

        // Extras (keywords, file) via biblatex directly — Hayagriva drops these. A parse
        // failure here is non-fatal: we still import the bibliographic data.
        let extras = match Bibliography::parse(source) {
            Ok(bib) => Some(bib),
            Err(e) => {
                report
                    .parse_warnings
                    .push(format!("keyword/file extraction skipped: {e}"));
                None
            }
        };

        let today = util::today_iso();

        for raw in library.iter() {
            let key = raw.key().to_string();
            let extra = extras.as_ref().and_then(|b| b.get(&key));
            let (normalized, hint) = normalize_bibtex_entry(raw, extra);
            let entry = &normalized;

            if let Some(reason) = unsafe_key_reason(&key) {
                report.skipped_unsafe_keys.push((key, reason));
                continue;
            }
            if self.entry_path(&key).exists() && !opts.overwrite {
                report.skipped_key_collisions.push(key);
                continue;
            }

            self.write_entry(entry)?;
            report.imported.push(key.clone());

            // Extras: tags → note frontmatter, file → attachment records.
            if let Some(extra) = extra {
                self.apply_extras(&key, extra, opts, &today, &mut report)?;
            }
            if let Some(hint) = hint {
                self.set_record_value(&key, crate::record::ITEM_TYPE, hint)?;
            }
        }

        self.regenerate_library_yml()?;

        if let Some(db) = &opts.zotero_db {
            self.augment_from_zotero(db, &mut report)?;
        }

        Ok(report)
    }

    /// Augment an import with data only the Zotero SQLite store holds: collections and
    /// notes. Zotero items are linked to citation keys by matching DOI, then title+year,
    /// against every entry currently in the library.
    fn augment_from_zotero(&self, db: &Path, report: &mut ImportReport) -> Result<()> {
        let data = zotero::read(db)?;

        // Build the match index from all entries on disk (imported + pre-existing).
        let mut doi_map: HashMap<String, String> = HashMap::new();
        let mut title_year_map: HashMap<(String, Option<i32>), String> = HashMap::new();
        for key in self.keys_sorted()? {
            let parsed = self.load_entry(&key)?;
            if let Some(doi) = parsed.entry.doi() {
                doi_map
                    .entry(zotero::normalize_doi(doi))
                    .or_insert_with(|| key.clone());
            }
            if let Some(title) = entry::title_string(&parsed.entry) {
                let folded = ascii_fold(&title);
                if !folded.is_empty() {
                    title_year_map
                        .entry((folded, entry::year(&parsed.entry)))
                        .or_insert_with(|| key.clone());
                }
            }
        }

        // Resolve each Zotero item id → citation key.
        let mut item_key: HashMap<i64, String> = HashMap::new();
        let mut item_by_id: HashMap<i64, &zotero::ZoteroItem> = HashMap::new();
        for item in &data.items {
            item_by_id.insert(item.item_id, item);
            if let Some(key) = resolve_item(item, &doi_map, &title_year_map) {
                item_key.insert(item.item_id, key);
            }
        }

        // Track which item ids we actually needed, to report only relevant misses.
        let mut needed: HashSet<i64> = HashSet::new();

        // Collections → collections/<slug>.yml. Slugs are pre-assigned for every Zotero
        // collection up front (not lazily inside the loop below) so a child can resolve its
        // parent's slug regardless of processing order, and even if the parent itself ends
        // up empty of matched items and so gets no file written — same tolerance `fsck`
        // already has for a collection key with no matching entry.
        //
        // Keyed by Zotero's collection *id*, not name: two subcollections with the same name
        // under different parents used to share one map slot, so both wrote the same file and
        // the first one's items were lost, and a child could resolve to the wrong parent.
        // Slugs also avoid any collection file already on disk, so re-importing (or importing
        // into a library that has its own "to-read") never overwrites an existing collection.
        let mut used_slugs: HashSet<String> = self.collection_slugs()?.into_iter().collect();
        let mut id_to_slug: HashMap<i64, String> = HashMap::new();
        for coll in &data.collections {
            let slug = unique_slug(&zotero::slugify(&coll.name), &mut used_slugs);
            id_to_slug.insert(coll.id, slug);
        }
        for coll in &data.collections {
            let mut keys = Vec::new();
            for id in &coll.item_ids {
                needed.insert(*id);
                if let Some(key) = item_key.get(id) {
                    if !keys.contains(key) {
                        keys.push(key.clone());
                    }
                }
            }
            if keys.is_empty() {
                continue; // nothing of this collection matched; skip the empty file
            }
            let slug = id_to_slug
                .get(&coll.id)
                .cloned()
                .unwrap_or_else(|| unique_slug(&zotero::slugify(&coll.name), &mut used_slugs));
            let parent = coll.parent_id.and_then(|p| id_to_slug.get(&p).cloned());
            let description = coll
                .parent_name
                .as_ref()
                .map(|p| format!("Imported from Zotero. Subcollection of “{p}”."))
                .or_else(|| Some("Imported from Zotero.".to_string()));
            let collection = Collection {
                name: coll.name.clone(),
                description,
                parent,
                keys,
            };
            let path = self.collection_path(&slug);
            if let Some(parent_dir) = path.parent() {
                std::fs::create_dir_all(parent_dir).map_err(|e| BibError::io(parent_dir, e))?;
            }
            crate::util::write_atomic(&path, collection.to_text()?)
                .map_err(|e| BibError::io(&path, e))?;
            report.collections_created.push(slug);
        }

        // Notes → appended to the parent entry's note prose.
        let mut per_key_notes: HashMap<String, Vec<String>> = HashMap::new();
        for note in &data.notes {
            match note.parent_item_id {
                None => report.standalone_notes_skipped += 1,
                Some(pid) => {
                    needed.insert(pid);
                    if let Some(key) = item_key.get(&pid) {
                        let md = zotero::html_to_markdown(&note.html);
                        if !md.is_empty() {
                            per_key_notes.entry(key.clone()).or_default().push(md);
                        }
                    }
                }
            }
        }
        for (key, chunks) in per_key_notes {
            let mut note = self.load_note(&key)?.unwrap_or_default();
            for chunk in chunks {
                // Already there from an earlier import of the same store — re-running used to
                // append every child note again.
                if note.body.contains(chunk.trim()) {
                    continue;
                }
                if !note.body.trim().is_empty() {
                    note.body.push_str("\n\n");
                }
                note.body.push_str(&chunk);
                note.body.push('\n');
                report.notes_imported += 1;
            }
            self.write_note(&key, &note)?;
        }

        // Report items we needed but could not match.
        for id in needed {
            if !item_key.contains_key(&id) {
                let label = item_by_id
                    .get(&id)
                    .map(|it| {
                        it.title
                            .clone()
                            .unwrap_or_else(|| format!("Zotero item {}", it.zotero_key))
                    })
                    .unwrap_or_else(|| format!("Zotero item id {id}"));
                report.zotero_unmatched.push(label);
            }
        }
        report.zotero_unmatched.sort();
        report.zotero_unmatched.dedup();

        Ok(())
    }

    fn apply_extras(
        &self,
        key: &str,
        extra: &biblatex::Entry,
        opts: &ImportOptions,
        today: &str,
        report: &mut ImportReport,
    ) -> Result<()> {
        let mut note = self.load_note(key)?.unwrap_or_default();
        let mut touched = false;

        // Report fields we did not explicitly map.
        let unmapped: Vec<String> = extra
            .fields
            .keys()
            .filter(|f| !KNOWN_FIELDS.contains(&f.as_str()))
            .cloned()
            .collect();
        if !unmapped.is_empty() {
            report.unmapped_fields.push((key.to_string(), unmapped));
        }

        // Tags from `keywords`.
        if let Some(chunks) = extra.get("keywords") {
            let tags = split_keywords(&chunks.format_verbatim());
            if !tags.is_empty() {
                report.tags_written.push((key.to_string(), tags.len()));
                note.frontmatter.tags = merge_tags(&note.frontmatter.tags, &tags);
                touched = true;
            }
        }

        // Attachments from `file`.
        if opts.copy_attachments {
            if let Some(chunks) = extra.get("file") {
                for path in extract_attachment_paths(&chunks.format_verbatim()) {
                    match self.ingest_attachment(&path, opts.attachment_base.as_deref())? {
                        Some(att) => {
                            let hex = att.hash.trim_start_matches("blake3:").to_string();
                            report.attachments_copied.push((key.to_string(), hex));
                            if !note
                                .frontmatter
                                .attachments
                                .iter()
                                .any(|a| a.hash == att.hash)
                            {
                                note.frontmatter.attachments.push(att);
                            }
                            touched = true;
                        }
                        None => {
                            report
                                .attachments_missing
                                .push((key.to_string(), path.clone()));
                        }
                    }
                }
            }
        }

        if touched {
            if note.frontmatter.date_added.is_none() {
                note.frontmatter.date_added = Some(today.to_string());
            }
            self.write_note(key, &note)?;
        }
        Ok(())
    }

    /// Resolve, hash, and copy an attachment file into `attachments/`. Returns the record
    /// on success, or `None` if the file could not be found.
    fn ingest_attachment(&self, raw_path: &str, base: Option<&Path>) -> Result<Option<Attachment>> {
        let candidate = resolve_path(raw_path, base);
        if !candidate.is_file() {
            return Ok(None);
        }
        let bytes = std::fs::read(&candidate).map_err(|e| BibError::io(&candidate, e))?;
        let hex = blake3::hash(&bytes).to_hex().to_string();

        std::fs::create_dir_all(self.attachments_dir())
            .map_err(|e| BibError::io(self.attachments_dir(), e))?;
        let dest = self.attachment_blob_path(&hex);
        if !dest.exists() {
            crate::util::write_atomic(&dest, &bytes).map_err(|e| BibError::io(&dest, e))?;
        }

        let filename = candidate
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("attachment")
            .to_string();

        Ok(Some(Attachment {
            hash: format!("blake3:{hex}"),
            filename,
            bytes: bytes.len() as u64,
            pages: None, // page count needs PDF parsing — Milestone 4.
        }))
    }
}

/// Resolve a Zotero item to a citation key: DOI first (most reliable), then title+year.
fn resolve_item(
    item: &zotero::ZoteroItem,
    doi_map: &HashMap<String, String>,
    title_year_map: &HashMap<(String, Option<i32>), String>,
) -> Option<String> {
    if let Some(doi) = &item.doi {
        if let Some(key) = doi_map.get(&zotero::normalize_doi(doi)) {
            return Some(key.clone());
        }
    }
    if let Some(title) = &item.title {
        let folded = ascii_fold(title);
        if !folded.is_empty() {
            if let Some(key) = title_year_map.get(&(folded, item.year)) {
                return Some(key.clone());
            }
        }
    }
    None
}

/// Ensure a collection slug is unique, appending `-2`, `-3`, … on collision.
fn unique_slug(base: &str, used: &mut HashSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base}-{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

fn resolve_path(raw: &str, base: Option<&Path>) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    match base {
        Some(base) => base.join(p),
        None => p.to_path_buf(),
    }
}

/// A key that is not safe as a cross-platform filename is skipped (never silently
/// remapped, which would break citations). Returns the reason if unsafe.
fn unsafe_key_reason(key: &str) -> Option<String> {
    if key.is_empty() {
        return Some("empty key".to_string());
    }
    const ILLEGAL: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    if let Some(c) = key.chars().find(|c| ILLEGAL.contains(c) || c.is_control()) {
        return Some(format!("contains character '{c}' illegal in a filename"));
    }
    None
}

/// Split a `keywords` field into individual tags. Zotero separates on comma; some exports
/// use semicolons. Trims whitespace and drops empties.
fn split_keywords(value: &str) -> Vec<String> {
    value
        .split([',', ';'])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn merge_tags(existing: &[String], incoming: &[String]) -> Vec<String> {
    let mut out = existing.to_vec();
    for tag in incoming {
        if !out.iter().any(|t| t == tag) {
            out.push(tag.clone());
        }
    }
    out
}

/// Parse a BetterBibTeX/Zotero `file` field into candidate filesystem paths. Handles the
/// `;`-separated list and Zotero's `title:path:mimetype` triple form (the mimetype segment
/// contains a `/`). Heuristic, since the field format is not rigorously specified.
fn extract_attachment_paths(field: &str) -> Vec<String> {
    field
        .split(';')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|part| {
            let segs: Vec<&str> = part.split(':').collect();
            if segs.len() >= 3 && segs.last().is_some_and(|m| m.contains('/')) {
                // title : path : mimetype  (path may itself contain colons)
                segs[1..segs.len() - 1].join(":")
            } else {
                part.to_string()
            }
        })
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_keywords() {
        assert_eq!(
            split_keywords("christology, liberation theology ; 20th-century"),
            vec!["christology", "liberation theology", "20th-century"]
        );
        assert!(split_keywords("  ,  ; ").is_empty());
    }

    #[test]
    fn extracts_plain_and_triple_file_paths() {
        assert_eq!(
            extract_attachment_paths("/home/cal/Zotero/storage/AB/Doc.pdf"),
            vec!["/home/cal/Zotero/storage/AB/Doc.pdf"]
        );
        assert_eq!(
            extract_attachment_paths("Cone 1970:/home/cal/store/Cone.pdf:application/pdf"),
            vec!["/home/cal/store/Cone.pdf"]
        );
        assert_eq!(
            extract_attachment_paths("a.pdf;b.pdf"),
            vec!["a.pdf", "b.pdf"]
        );
    }

    #[test]
    fn flags_unsafe_keys() {
        assert!(unsafe_key_reason("berdyaev1937destiny").is_none());
        assert!(unsafe_key_reason("bad/key").is_some());
        assert!(unsafe_key_reason("bad:key").is_some());
        assert!(unsafe_key_reason("").is_some());
    }
}

#[cfg(test)]
mod normalize_tests {
    use super::*;
    use crate::item_kind::{kind_of_hinted, ITEM_KINDS};

    fn one(src: &str) -> (entry::EntryFields, Option<&'static str>, hayagriva::Entry) {
        let mut all = parse_bibtex_normalized(src).unwrap();
        let (e, hint) = all.remove(0);
        (entry::read_fields(&e), hint, e)
    }

    fn label(f: &entry::EntryFields, hint: Option<&str>) -> &'static str {
        ITEM_KINDS[kind_of_hinted(f, hint).unwrap()].label
    }

    fn chicago(e: &hayagriva::Entry) -> String {
        let style = crate::render::resolve_style("chicago-author-date").unwrap();
        crate::render::render_bibliography(&[e], &style, hayagriva::BufWriteFormat::Plain)
            .unwrap()
            .remove(0)
            .text
    }

    #[test]
    fn a_books_series_number_becomes_the_series_number() {
        let (f, _, e) = one(
            "@book{doe1999, title={The Book}, author={Doe, Jane}, year={1999}, \
             publisher={Fortress}, series={Library of Theology}, number={12}}",
        );
        assert_eq!(f.series, "Library of Theology");
        assert_eq!(f.series_number, "12");
        assert_eq!(f.issue, "");
        let text = entry::serialize_entry(&e).unwrap();
        assert!(text.contains("type: anthology"), "{text}");
        assert!(
            chicago(&e).contains("Library of Theology 12"),
            "{}",
            chicago(&e)
        );
    }

    #[test]
    fn a_chapters_series_number_goes_to_its_books_series() {
        let (f, _, e) = one(
            "@incollection{doe2001, title={A Chapter}, author={Doe, Jane}, year={2001}, \
             booktitle={The Big Book}, publisher={Fortress}, series={Studies in Things}, \
             number={7}, pages={1--10}}",
        );
        assert_eq!(f.container, "The Big Book");
        assert_eq!(f.series, "Studies in Things");
        assert_eq!(f.series_number, "7");
        assert!(
            chicago(&e).contains("Studies in Things 7"),
            "{}",
            chicago(&e)
        );
    }

    #[test]
    fn a_journal_issue_is_left_alone() {
        let (f, _, _) = one(
            "@article{doe2002, title={An Article}, author={Doe, Jane}, year={2002}, \
             journal={Journal of Things}, volume={3}, number={2}, series={New Series}}",
        );
        assert_eq!(f.issue, "2");
    }

    #[test]
    fn fields_hayagriva_drops_are_kept() {
        let (f, _, _) = one(
            "@article{doe2003, title={An Article}, author={Doe, Jane}, year={2003}, \
             journal={Journal of Theological Studies}, shortjournal={JTS}, pmid={123}, \
             pagetotal={20}, origdate={1937}}",
        );
        assert_eq!(f.container_short, "JTS");
        assert_eq!(f.pmid, "123");
        assert_eq!(f.page_total, "20");
        assert_eq!(f.original_date, "1937");
    }

    #[test]
    fn better_bibtex_types_become_kartotekas_kinds() {
        let (f, h, _) = one(
            "@article{m, title={The Age of Example}, author={Doe, Jane}, date={2020-03-04}, \
             journaltitle={Example Weekly}, entrysubtype={magazine}}",
        );
        assert_eq!(label(&f, h), "Magazine article");
        let (f, h, _) = one(
            "@article{n, title={Storm Hits}, author={Doe, Jane}, date={2020-03-04}, \
             journaltitle={The Daily Example}, entrysubtype={newspaper}}",
        );
        assert_eq!(label(&f, h), "Newspaper article");
        let (f, h, _) =
            one("@software{s, title={Exampler}, author={Doe, Jane}, year={2023}, version={2.1}}");
        assert_eq!((label(&f, h), f.version.as_str()), ("Software", "2.1"));
        let (f, h, _) = one("@dataset{d, title={Survey}, author={Doe, Jane}, year={2023}}");
        assert_eq!(label(&f, h), "Dataset");
        let (f, h, _) = one("@letter{l, title={To Rick}, author={Doe, Jane}, year={1950}}");
        assert_eq!(label(&f, h), "Letter");
        let (f, h, _) = one("@movie{f, title={Example Story}, year={1999}}");
        assert_eq!(label(&f, h), "Film");
        let (f, h, _) = one("@jurisdiction{c, title={Doe v. Roe}, year={1973}}");
        assert_eq!(label(&f, h), "Legal case");
        let (f, h, _) =
            one("@patent{p, title={Widget}, author={Doe, Jane}, year={2010}, number={US 1}}");
        assert_eq!((label(&f, h), f.number.as_str()), ("Patent", "US 1"));
    }
}
