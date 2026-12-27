//! Thin wrapper over Hayagriva's `Entry`/`Library` for the one-key-per-file layout.
//! `entries/<key>.yml` files are pure Hayagriva; this module parses, validates the
//! single-key invariant, and re-serializes them canonically.

use std::path::Path;

use hayagriva::Entry as HEntry;
use hayagriva::Library as HLibrary;

use crate::creator::{self, Creator, CreatorRole};
use crate::error::{BibError, Result};

/// One entry parsed from an `entries/<key>.yml` file.
pub struct ParsedEntry {
    /// The top-level mapping key (the citation key) as found in the file.
    pub key: String,
    pub entry: HEntry,
}

/// Parse a file that must contain exactly one Hayagriva entry.
pub fn parse_single(text: &str, path: &Path) -> Result<ParsedEntry> {
    let lib = parse_library(text, path)?;
    match lib.len() {
        1 => {
            let entry = lib.nth(0).expect("len == 1").clone();
            Ok(ParsedEntry {
                key: entry.key().to_string(),
                entry,
            })
        }
        found => Err(BibError::NotSingleEntry {
            path: path.to_path_buf(),
            found,
        }),
    }
}

/// Parse a Hayagriva YAML document that may contain one or more entries (used by `add`,
/// where the incoming snippet's keys are placeholders to be regenerated).
pub fn parse_all(text: &str, path: &Path) -> Result<Vec<HEntry>> {
    let lib = parse_library(text, path)?;
    Ok(lib.iter().cloned().collect())
}

/// Parse a BibLaTeX/BibTeX snippet into entries (keys as written), without adding them.
/// Hayagriva's conversion is corrected along the way — see
/// [`crate::import::normalize_bibtex_entry`].
pub fn parse_bibtex(source: &str) -> Result<Vec<HEntry>> {
    Ok(crate::import::parse_bibtex_normalized(source)?
        .into_iter()
        .map(|(entry, _)| entry)
        .collect())
}

fn parse_library(text: &str, path: &Path) -> Result<HLibrary> {
    hayagriva::io::from_yaml_str(text).map_err(|e| BibError::Yaml {
        path: path.to_path_buf(),
        message: e.to_string(),
    })
}

/// The sort/citation-key family name: the first author, falling back to the first editor
/// and then the first other creator when the entry has no plain author — see
/// [`creator::sort_family_name`].
pub fn family_name(entry: &HEntry) -> Option<String> {
    creator::sort_family_name(entry)
}

/// Publication year, if dated.
///
/// Falls back to a parent's date (`date_any`, the same lookup CSL's `issued` uses): a book
/// part keeps its book's date only inside `parent:`, and reading just the entry's own date
/// made every chapter's generated key contain `nodate` and its duplicate-detection year empty
/// even though citations rendered the parent's year fine. (The editable Year *field* still
/// reads the entry's own date — see [`read_fields`] — so editing never copies a parent's year
/// onto the child.)
pub fn year(entry: &HEntry) -> Option<i32> {
    entry.date_any().map(|d| d.year)
}

/// Whether an entry of this (lowercased) type carries its top-level `location:` as a place of
/// *publication* that the editor should treat as the publisher location. A conference,
/// exhibition or misc entry uses that field for the event's place (CSL `event-place`) — real
/// data that must not be read into, or removed by, the publisher-location editor.
fn top_level_location_is_publication_place(entry_type: &str) -> bool {
    !matches!(entry_type, "conference" | "exhibition" | "misc")
}

/// The container type that is an event (a meeting, or a course for slides): its own
/// `location` is the event's place (CSL `event-place`), which is what the editor's Location
/// means for a presentation or slides — see [`EntryFields::location`].
pub const EVENT_TYPE: &str = "conference";

/// True when the entry's place of publication is only a top-level `location:` (the shape older
/// versions wrote), so no citation style can see it. Never true for a conference/exhibition/
/// misc entry, whose top-level `location:` is legitimately the event place.
pub fn has_legacy_location(entry: &HEntry) -> bool {
    entry.location().is_some()
        && entry.publisher().and_then(|p| p.location()).is_none()
        && top_level_location_is_publication_place(
            &format!("{:?}", entry.entry_type()).to_lowercase(),
        )
}

/// All of the entry's "primary" creators (see [`creator::sort_family_name`]) as a single
/// display string (`"Cone, James H., Doe, Jane"`), for indexing and search. Empty if the
/// entry has no creators at all.
pub fn author_names(entry: &HEntry) -> String {
    creator::display_names(entry)
}

/// Primary creators in short list form ("Rivera and Okafor", "Petrov et al.").
pub fn author_short(entry: &HEntry) -> String {
    creator::short_names(entry)
}

/// Title as a plain string, if present.
pub fn title_string(entry: &HEntry) -> Option<String> {
    entry.title().map(|t| t.value.to_string())
}

/// Serialize a single entry to canonical Hayagriva YAML (`<key>:` + indented fields),
/// keeping the entry's own key.
pub fn serialize_entry(entry: &HEntry) -> Result<String> {
    let mut lib = HLibrary::new();
    lib.push(entry);
    hayagriva::io::to_yaml_str(&lib).map_err(|e| BibError::Yaml {
        path: Path::new("<entry>").to_path_buf(),
        message: e.to_string(),
    })
}

/// Serialize a single entry but under a different top-level key. Used when `add` assigns a
/// freshly generated key: the serialized form's first line is `<oldkey>:`, which is the
/// only place the key appears at column 0, so swapping that line re-keys the file safely.
pub fn serialize_entry_as(entry: &HEntry, new_key: &str) -> Result<String> {
    let yaml = serialize_entry(entry)?;
    Ok(match yaml.split_once('\n') {
        Some((_first_line, rest)) => format!("{new_key}:\n{rest}"),
        None => format!("{new_key}:\n"),
    })
}

/// `source`'s own fields as a YAML mapping suitable for embedding as another entry's
/// `parent:` block, with `author` renamed to `editor` when `role` is `CreatorRole::Editor` —
/// the common case for a multi-contributor anthology, where whoever the book is catalogued
/// under functions as the volume's editor once individual chapters get their own entries.
/// Any other role leaves the source's fields untouched (the "keep as author" case, for a
/// single- or co-authored book being split into named chapters/sections).
fn parent_block(source: &HEntry, role: CreatorRole) -> Result<serde_yaml_ng::Value> {
    use serde_yaml_ng::Value;

    let text = serialize_entry(source)?;
    let doc: Value = serde_yaml_ng::from_str(&text).map_err(|e| BibError::Yaml {
        path: Path::new("<entry>").to_path_buf(),
        message: e.to_string(),
    })?;
    let mut inner = doc
        .as_mapping()
        .and_then(|m| m.values().next())
        .cloned()
        .unwrap_or_else(|| Value::Mapping(Default::default()));
    if role == CreatorRole::Editor {
        if let Some(map) = inner.as_mapping_mut() {
            // Not when the source already has real editors: renaming would overwrite them
            // (`insert` replaces), silently losing the volume's actual editors.
            let has_editor = map.contains_key(Value::String("editor".to_string()));
            if !has_editor {
                if let Some(author) = map.remove(Value::String("author".to_string())) {
                    map.insert(Value::String("editor".to_string()), author);
                }
            }
        }
    }
    Ok(inner)
}

/// Build a new "book part" (chapter/section) entry's YAML from an existing book/anthology
/// `source`: `source`'s own fields become the new entry's `parent:` block (see
/// `parent_block`), so the part cites correctly ("In: Editor (Ed.), Book Title…") without
/// duplicating data the source entry already owns — unlike a plain copy-and-edit workflow,
/// where the two entries start drifting apart the moment either is edited afterward; see `refresh_book_part_parent` for pulling the source's
/// latest fields back in later. `part_type` is normally `"chapter"`. Returns YAML under a
/// placeholder key; the caller re-keys it (`Library::add_from_yaml` already generates a
/// fresh key from title/author when it sees one).
pub fn book_part_yaml(
    source: &HEntry,
    role: CreatorRole,
    part_type: &str,
    title: &str,
    creators: &[Creator],
    pages: &str,
) -> Result<String> {
    use serde_yaml_ng::Value;

    let mut fields = serde_yaml_ng::Mapping::new();
    fields.insert(
        Value::String("type".to_string()),
        Value::String(part_type.to_string()),
    );
    if !title.trim().is_empty() {
        fields.insert(
            Value::String("title".to_string()),
            Value::String(title.trim().to_string()),
        );
    }
    write_creators_into(&mut fields, creators)?;
    if !pages.trim().is_empty() {
        fields.insert(
            Value::String("page-range".to_string()),
            Value::String(pages.trim().to_string()),
        );
    }
    fields.insert(
        Value::String("parent".to_string()),
        parent_block(source, role)?,
    );

    let mut outer = serde_yaml_ng::Mapping::new();
    outer.insert(
        Value::String("new-item".to_string()),
        Value::Mapping(fields),
    );
    serde_yaml_ng::to_string(&Value::Mapping(outer)).map_err(|e| BibError::Yaml {
        path: Path::new("<book-part>").to_path_buf(),
        message: e.to_string(),
    })
}

/// Re-derive `existing_yaml`'s `parent:` block from `source`'s *current* fields, leaving
/// every other field (the part's own title/author/pages/…) untouched — "Refresh from source
/// book", for when the source book's own metadata changes after a part was created from it.
/// Returns YAML still keyed to the entry's own key; the caller validates it with a parse
/// round-trip before writing (same as `apply_fields_to_yaml`).
pub fn refresh_book_part_parent(
    existing_yaml: &str,
    source: &HEntry,
    role: CreatorRole,
) -> Result<String> {
    use serde_yaml_ng::Value;

    let mut doc: Value = serde_yaml_ng::from_str(existing_yaml).map_err(|e| BibError::Yaml {
        path: Path::new("<entry>").to_path_buf(),
        message: e.to_string(),
    })?;
    let inner = doc
        .as_mapping_mut()
        .and_then(|m| m.values_mut().next())
        .and_then(|v| v.as_mapping_mut())
        .ok_or_else(|| BibError::Yaml {
            path: Path::new("<entry>").to_path_buf(),
            message: "entry YAML is not a single keyed mapping".to_string(),
        })?;
    inner.insert(
        Value::String("parent".to_string()),
        parent_block(source, role)?,
    );
    serde_yaml_ng::to_string(&doc).map_err(|e| BibError::Yaml {
        path: Path::new("<entry>").to_path_buf(),
        message: e.to_string(),
    })
}

/// The subset of bibliographic fields the GUI's structured citation editor exposes. Values
/// are the human-facing strings shown in the form, except `creators`, which is the full
/// structured author/editor/translator/… list (see [`crate::creator`]). Everything else on
/// the entry is left untouched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryFields {
    /// Hayagriva entry type, lowercased (e.g. `book`, `article`).
    pub entry_type: String,
    pub title: String,
    /// The entry's full creator list (authors, editors, translators, …), in display order.
    pub creators: Vec<Creator>,
    /// Publication date as free text: a bare year (`1999`) or the full `YYYY-MM-DD` /
    /// `YYYY-MM` the entry holds (empty = no date). Named `year` for history — it was year-only
    /// until the fuller field set (`docs/FIELDS-PLAN.md`).
    pub year: String,
    pub publisher: String,
    /// Publication location (e.g. the city of publication, "London") — nested under
    /// `publisher:` as `{name, location}` in the YAML (Hayagriva's `Publisher::location`),
    /// **not** the entry's own top-level `location:` field. That top-level field feeds a
    /// different CSL variable (`event-place`, for a conference/exhibition an entry happened
    /// at) — most citation styles' "place of publication" element (CSL `publisher-place`,
    /// Zotero's "Place") reads the nested one instead. Confirmed against
    /// `hayagriva::csl::taxonomy`'s `StandardVariable::PublisherPlace` resolution.
    ///
    /// For an entry inside an event (a presentation's meeting, slides' course — a container
    /// typed [`EVENT_TYPE`]) it is instead the event's place, the event's own `location:`.
    /// Chicago prints that after the event ("HIST 210, Example University, Toronto"); a
    /// publisher there, given a URL too, makes Chicago drop the event's name altogether.
    pub location: String,
    pub doi: String,
    pub isbn: String,
    /// Title of the work this one appears in — the journal for an article, the book for a
    /// chapter, the proceedings for a conference paper. Lives on the entry's first `parent:`.
    pub container: String,
    /// Volume and issue are read from the entry itself, else its first parent that has one
    /// (Hayagriva files them on either; an article's usually sit on its periodical parent).
    /// A save writes back to wherever the value already lives, so nothing moves.
    pub volume: String,
    pub issue: String,
    /// Page range as free text (`6-13`, `xiv-xx`).
    pub pages: String,
    pub url: String,
    /// Hayagriva type of the entry's first `parent:` (lowercased; empty when it has none).
    /// Recorded media need a particular one to cite their show — see [`crate::item_kind`].
    pub parent_type: String,
    /// Hayagriva `genre`: the medium label styles print after the title ("Podcast episode",
    /// "Video"), or for an interview "Interview by NAME" (see [`crate::item_kind`]).
    pub genre: String,
    /// Running time (`runtime`, CSL `dimensions`), as Hayagriva writes it (`54:00`, `01:02:03`).
    pub runtime: String,

    // ---- The fuller Zotero/Mendeley field set (`docs/FIELDS-PLAN.md`). Every one is plain
    // Hayagriva, so all of it reaches citations and Typst. ----
    /// Short title (`title.short`, CSL `title-short`).
    pub short_title: String,
    /// Abbreviated container title — a journal abbreviation (`parent.title.short`, CSL
    /// `container-title-short`).
    pub container_short: String,
    /// Series title: the series parent's `title` (CSL `collection-title`). Where that parent
    /// sits depends on the type — see [`series_host_is_entry`].
    pub series: String,
    /// Number within the series: the series parent's `volume` (CSL `collection-number`).
    pub series_number: String,
    pub edition: String,
    /// Number of volumes (`volume-total`).
    pub volume_total: String,
    /// Number of pages (`page-total`).
    pub page_total: String,
    /// Chapter number (`chapter`).
    pub chapter: String,
    /// Language as a BCP 47 tag (`en`, `de`, `grc`).
    pub language: String,
    pub abstract_text: String,
    /// Zotero's "Extra" — Hayagriva `note` (CSL `note`), which some styles print.
    pub extra: String,
    pub archive: String,
    pub archive_location: String,
    pub call_number: String,
    /// Date the URL was accessed (`url.date`), `YYYY-MM-DD`.
    pub accessed: String,
    pub issn: String,
    pub pmid: String,
    pub pmcid: String,
    pub arxiv: String,
    /// Software or dataset version (`serial-number.version`, CSL `version`).
    pub version: String,
    /// Report, patent or docket number (`serial-number.serial`, CSL `number`).
    pub number: String,
    /// Issuing body / authority / court (`organization`, CSL `authority`).
    pub organization: String,
    /// Original publication (Mendeley's "Original publication", Zotero's "Original Date"):
    /// the entry's `type: original` parent (CSL `original-*`).
    pub original_date: String,
    pub original_title: String,
    pub original_publisher: String,
    pub original_location: String,
}

/// Entry types whose series is a parent of **the entry itself** (Hayagriva's
/// `Entry::get_collection`: a parent of the same type, or an `anthology`). For every other type
/// the series belongs to the container ("In *Big Anthology*. Studies in Things 7.").
const SELF_SERIES_TYPES: &[&str] = &[
    "anthology",
    "newspaper",
    "performance",
    "periodical",
    "proceedings",
    "book",
    "reference",
    "exhibition",
];

/// Whether an entry of this (lowercased) type carries its series directly, rather than on its
/// container. See [`SELF_SERIES_TYPES`].
pub fn series_host_is_entry(entry_type: &str) -> bool {
    SELF_SERIES_TYPES.contains(&entry_type)
}

/// Whether an entry of this type can have a series that citation styles will actually find:
/// either it carries one itself, or its container (typed `container_type`) does.
pub fn supports_series(entry_type: &str, container_type: &str) -> bool {
    series_host_is_entry(entry_type) || series_host_is_entry(container_type)
}

/// Which of an entry's parents plays which part, by index into its parent list.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ParentSlots {
    /// The work this one is published in (journal, book, show).
    container: Option<usize>,
    /// The series, when the entry carries it directly (see [`SELF_SERIES_TYPES`]).
    series: Option<usize>,
    /// The `type: original` parent — the original publication.
    original: Option<usize>,
}

/// Assign roles to an entry's parents from their (lowercased) types. Shared by the read side
/// (over Hayagriva entries) and the write side (over raw YAML) so the two never disagree.
fn parent_slots(entry_type: &str, parent_types: &[String]) -> ParentSlots {
    let original = parent_types.iter().position(|t| t == "original");
    let series = series_host_is_entry(entry_type)
        .then(|| {
            parent_types
                .iter()
                .enumerate()
                .position(|(i, t)| Some(i) != original && (t == entry_type || t == "anthology"))
        })
        .flatten();
    let container = (0..parent_types.len()).find(|i| Some(*i) != original && Some(*i) != series);
    ParentSlots {
        container,
        series,
        original,
    }
}

fn type_name(entry: &HEntry) -> String {
    format!("{:?}", entry.entry_type()).to_lowercase()
}

fn slots_of(entry: &HEntry) -> ParentSlots {
    let types: Vec<String> = entry.parents().iter().map(type_name).collect();
    parent_slots(&type_name(entry), &types)
}

/// The title of the work the entry sits in — its journal, book, show, or a course for
/// slides — or empty. For the library list and search.
pub fn container_title(entry: &HEntry) -> String {
    container_of(entry)
        .and_then(|c| c.title())
        .map(|t| t.value.to_string())
        .unwrap_or_default()
}

/// The entry's genre ("Lecture slides, week 8", "PhD diss."), or empty.
pub fn genre_text(entry: &HEntry) -> String {
    entry
        .genre()
        .map(|g| g.value.to_string())
        .unwrap_or_default()
}

/// The entry's container parent (journal, book, show), if any.
fn container_of(entry: &HEntry) -> Option<&HEntry> {
    slots_of(entry).container.map(|i| &entry.parents()[i])
}

/// The entry's series parent, wherever it lives: on the entry for a book/anthology/…, else on
/// its container.
fn series_of(entry: &HEntry) -> Option<&HEntry> {
    if series_host_is_entry(&type_name(entry)) {
        return slots_of(entry).series.map(|i| &entry.parents()[i]);
    }
    let container = container_of(entry)?;
    if !series_host_is_entry(&type_name(container)) {
        return None;
    }
    slots_of(container).series.map(|i| &container.parents()[i])
}

fn original_of(entry: &HEntry) -> Option<&HEntry> {
    slots_of(entry).original.map(|i| &entry.parents()[i])
}

fn short_of(f: Option<&hayagriva::types::FormatString>) -> String {
    f.and_then(|f| f.short.as_ref())
        .map(|s| s.to_string())
        .unwrap_or_default()
}

/// A date as typed in the editor: a bare year (`1937`, no zero-padding) when that's all there
/// is, else Hayagriva's own `YYYY-MM[-DD]`.
fn date_text(d: &hayagriva::types::Date) -> String {
    if d.month.is_none() && !d.approximate {
        d.year.to_string()
    } else {
        d.to_string()
    }
}

/// Read the editable fields out of an entry, for populating the structured editor.
pub fn read_fields(entry: &HEntry) -> EntryFields {
    let mut fields = EntryFields {
        entry_type: format!("{:?}", entry.entry_type()).to_lowercase(),
        title: title_string(entry).unwrap_or_default(),
        creators: creator::parse_creators(entry),
        year: entry.date().map(date_text).unwrap_or_default(),
        publisher: entry
            .publisher()
            .and_then(|p| p.name())
            .map(|name| name.value.to_string())
            .unwrap_or_default(),
        // Falls back to the entry's own top-level `location:` if `publisher.location` is
        // unset — entries created before 2026-09-19 (via ISBN lookup or the manual "New
        // item" form) wrote it there by mistake, and this keeps that data visible/editable
        // instead of it silently reading as blank. `apply_fields_to_yaml` cleans up the
        // stray top-level key the next time this entry's publisher/location is saved.
        location: container_of(entry)
            .filter(|c| type_name(c) == EVENT_TYPE)
            .and_then(|c| c.location())
            .or_else(|| entry.publisher().and_then(|p| p.location()))
            .or_else(|| {
                top_level_location_is_publication_place(
                    &format!("{:?}", entry.entry_type()).to_lowercase(),
                )
                .then(|| entry.location())
                .flatten()
            })
            .map(|l| l.value.to_string())
            .unwrap_or_default(),
        doi: entry.doi().unwrap_or_default().to_string(),
        isbn: entry.isbn().unwrap_or_default().to_string(),
        container: container_of(entry)
            .and_then(title_string)
            .unwrap_or_default(),
        // Entry, else its container — never the series parent, whose `volume` is the
        // series number.
        volume: entry
            .volume()
            .or_else(|| container_of(entry).and_then(|p| p.volume()))
            .map(|v| v.to_string())
            .unwrap_or_default(),
        issue: entry
            .issue()
            .or_else(|| container_of(entry).and_then(|p| p.issue()))
            .map(|v| v.to_string())
            .unwrap_or_default(),
        pages: entry
            .page_range()
            .map(|r| r.to_string())
            .unwrap_or_default(),
        url: entry.url().map(|u| u.to_string()).unwrap_or_default(),
        parent_type: container_of(entry).map(type_name).unwrap_or_default(),
        genre: entry
            .genre()
            .map(|g| g.value.to_string())
            .unwrap_or_default(),
        runtime: entry.runtime().map(|r| r.to_string()).unwrap_or_default(),
        short_title: short_of(entry.title()),
        container_short: short_of(container_of(entry).and_then(|c| c.title())),
        series: series_of(entry).and_then(title_string).unwrap_or_default(),
        series_number: series_of(entry)
            .and_then(|s| s.volume())
            .map(|v| v.to_string())
            .unwrap_or_default(),
        edition: entry
            .edition()
            .or_else(|| container_of(entry).and_then(|c| c.edition()))
            .map(|v| v.to_string())
            .unwrap_or_default(),
        volume_total: entry
            .volume_total()
            .or_else(|| container_of(entry).and_then(|c| c.volume_total()))
            .map(|v| v.to_string())
            .unwrap_or_default(),
        page_total: entry
            .page_total()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        chapter: entry.chapter().map(|v| v.to_string()).unwrap_or_default(),
        language: entry
            .language()
            .or_else(|| container_of(entry).and_then(|c| c.language()))
            .map(|l| l.to_string())
            .unwrap_or_default(),
        abstract_text: entry
            .abstract_()
            .map(|f| f.value.to_string())
            .unwrap_or_default(),
        extra: entry
            .note()
            .map(|f| f.value.to_string())
            .unwrap_or_default(),
        archive: entry
            .archive()
            .map(|f| f.value.to_string())
            .unwrap_or_default(),
        archive_location: entry
            .archive_location()
            .map(|f| f.value.to_string())
            .unwrap_or_default(),
        call_number: entry
            .call_number()
            .map(|f| f.value.to_string())
            .unwrap_or_default(),
        accessed: entry
            .url()
            .and_then(|u| u.visit_date.as_ref())
            .map(|d| d.to_string())
            .unwrap_or_default(),
        issn: serial(entry, "issn"),
        pmid: serial(entry, "pmid"),
        pmcid: serial(entry, "pmcid"),
        arxiv: serial(entry, "arxiv"),
        version: serial(entry, "version"),
        number: serial(entry, "serial"),
        organization: entry
            .organization()
            .map(|f| f.value.to_string())
            .unwrap_or_default(),
        original_date: original_of(entry)
            .and_then(|o| o.date())
            .map(date_text)
            .unwrap_or_default(),
        original_title: original_of(entry)
            .and_then(title_string)
            .unwrap_or_default(),
        original_publisher: original_of(entry)
            .and_then(|o| o.publisher())
            .and_then(|p| p.name())
            .map(|n| n.value.to_string())
            .unwrap_or_default(),
        original_location: original_of(entry)
            .and_then(|o| o.publisher())
            .and_then(|p| p.location())
            .map(|l| l.value.to_string())
            .unwrap_or_default(),
    };
    // Series editors live on the series parent, not the entry (`CreatorRole::SeriesEditor`).
    if let Some(series) = series_of(entry) {
        fields.creators.extend(
            series
                .editors()
                .unwrap_or_default()
                .iter()
                .map(|p| Creator::from_person(CreatorRole::SeriesEditor, p)),
        );
    }
    fields
}

/// One `serial-number` key's value, or empty. Hayagriva keeps every identifier there (DOI,
/// ISBN, ISSN, PMID, …), under any key.
fn serial(entry: &HEntry, key: &str) -> String {
    entry
        .serial_number()
        .and_then(|s| s.0.get(key))
        .cloned()
        .unwrap_or_default()
}

/// Apply the structured editor's `edited` fields onto an entry's canonical `original_yaml`,
/// preserving every field the form doesn't manage. Only keys whose value actually changed
/// (vs. `current`, the fields as they were read from the same entry) are rewritten — so a
/// publisher carrying a location, or a full ISO date, survives an edit that didn't touch it.
/// Returns YAML text still keyed to the entry's own key; the caller validates it with a parse
/// round-trip before writing.
pub fn apply_fields_to_yaml(
    original_yaml: &str,
    current: &EntryFields,
    edited: &EntryFields,
) -> Result<String> {
    use serde_yaml_ng::Value;

    let mut doc: Value = serde_yaml_ng::from_str(original_yaml).map_err(|e| BibError::Yaml {
        path: Path::new("<entry>").to_path_buf(),
        message: e.to_string(),
    })?;

    // The document is a one-key mapping (`<key>: { fields }`). Grab that inner mapping.
    let inner = doc
        .as_mapping_mut()
        .and_then(|m| m.values_mut().next())
        .and_then(|v| v.as_mapping_mut())
        .ok_or_else(|| BibError::Yaml {
            path: Path::new("<entry>").to_path_buf(),
            message: "entry YAML is not a single keyed mapping".to_string(),
        })?;

    let key_of = |s: &str| Value::String(s.to_string());

    // type — always present; write the (non-empty) edited type when it changed.
    if edited.entry_type != current.entry_type && !edited.entry_type.trim().is_empty() {
        inner.insert(key_of("type"), key_of(edited.entry_type.trim()));
    }

    // title, with its short form (`{value, short}` when there is one). A legal case's
    // " v. " is written `{v.}` so title-casing styles don't print "Doe V. Roe".
    let becomes_case = edited.entry_type == "case" && current.entry_type != "case";
    if edited.title != current.title || edited.short_title != current.short_title || becomes_case {
        let title = if edited.entry_type == "case" {
            protect_case_title(edited.title.trim())
        } else {
            edited.title.trim().to_string()
        };
        set_format_string(inner, "title", &title, edited.short_title.trim());
    }
    // publisher/location share one YAML key: a plain string when there's no location (just
    // `publisher: Name`), or a `{name, location}` mapping when there is — matching
    // Hayagriva's own `Publisher` serialization (see `EntryFields::location`'s doc comment
    // for why location can't live at the entry's own top level instead).
    //
    // An event's place is written on the event instead, once the container exists (below).
    let is_event = edited.parent_type.trim() == EVENT_TYPE;
    let was_event = current.parent_type.trim() == EVENT_TYPE;
    let place_changed = edited.publisher != current.publisher
        || edited.location != current.location
        || is_event != was_event;
    if place_changed && !is_event {
        if was_event {
            if let Some(parent) = container_mut(inner) {
                parent.remove(key_of("location"));
            }
        }
        write_publisher(inner, edited.publisher.trim(), edited.location.trim());
        // Remove a stray top-level `location:` left by an entry created before this was
        // fixed (see `EntryFields::location`'s doc comment) — otherwise it sits as inert,
        // confusing leftover data now that the field it's actually read from is the nested
        // one above.
        //
        // Only when it's the legacy stray this editor was showing (same type rule as
        // `read_fields`, and not a value the editor never displayed): a conference's own event
        // place is real data and stays.
        let type_lower = inner
            .get(key_of("type"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();
        if top_level_location_is_publication_place(&type_lower) {
            inner.remove(key_of("location"));
        }
    }

    // creators — author / editor / affiliated YAML fields, each removed if it ends up empty.
    // Series editors are written with the series below, not here.
    if !creator::same_creators(&edited.creators, &current.creators) {
        write_creators_into(inner, &edited.creators)?;
    }

    // date — an integer year when it parses as one, else the raw string, else removed.
    if edited.year != current.year {
        let y = edited.year.trim();
        if y.is_empty() {
            inner.remove(key_of("date"));
        } else if let Ok(n) = y.parse::<i64>() {
            inner.insert(key_of("date"), Value::Number(n.into()));
        } else {
            inner.insert(key_of("date"), key_of(y));
        }
    }

    // doi / isbn live under `serial-number`. Mutate that sub-map in place, preserving any
    // other serial numbers, and drop it entirely if it ends up empty.
    let serials = [
        ("doi", &current.doi, &edited.doi),
        ("isbn", &current.isbn, &edited.isbn),
        ("issn", &current.issn, &edited.issn),
        ("pmid", &current.pmid, &edited.pmid),
        ("pmcid", &current.pmcid, &edited.pmcid),
        ("arxiv", &current.arxiv, &edited.arxiv),
        ("version", &current.version, &edited.version),
        ("serial", &current.number, &edited.number),
    ];
    if serials.iter().any(|(_, was, now)| was != now) {
        let sn_key = key_of("serial-number");
        let mut sn = match inner.remove(&sn_key) {
            Some(Value::Mapping(m)) => m,
            _ => serde_yaml_ng::Mapping::new(),
        };
        for (field, was, now) in serials {
            if was != now {
                set_or_remove(&mut sn, field, now.trim());
            }
        }
        if !sn.is_empty() {
            inner.insert(sn_key, Value::Mapping(sn));
        }
    }

    // pages / url — plain scalars on the entry itself. A url that carries an access date
    // (`{value, date}`) keeps the date; only its `value` changes.
    if edited.pages != current.pages {
        set_or_remove(inner, "page-range", edited.pages.trim());
    }
    // url + its access date: a bare string, or `{value, date}` when accessed is set. The
    // editor reads the existing date into `accessed`, so an unchanged date is rewritten as is.
    if edited.url != current.url || edited.accessed != current.accessed {
        let url = edited.url.trim();
        let accessed = edited.accessed.trim();
        if url.is_empty() {
            if !accessed.is_empty() {
                return Err(BibError::Yaml {
                    path: Path::new("<entry>").to_path_buf(),
                    message: "an access date needs a URL to go with it".to_string(),
                });
            }
            inner.remove(key_of("url"));
        } else if accessed.is_empty() {
            inner.insert(key_of("url"), key_of(url));
        } else {
            let mut m = serde_yaml_ng::Mapping::new();
            m.insert(key_of("value"), key_of(url));
            m.insert(key_of("date"), key_of(accessed));
            inner.insert(key_of("url"), Value::Mapping(m));
        }
    }

    // volume / issue — written to wherever the value already lives (the entry, else the first
    // parent that has one); a brand-new value goes on the entry itself, as the New-item form
    // does. Hayagriva resolves either placement when rendering a citation.
    for (field, was, now) in [
        ("volume", &current.volume, &edited.volume),
        ("issue", &current.issue, &edited.issue),
        ("edition", &current.edition, &edited.edition),
        ("volume-total", &current.volume_total, &edited.volume_total),
        ("language", &current.language, &edited.language),
    ] {
        if was != now {
            set_scalar_where_it_lives(inner, field, now.trim());
        }
    }

    // genre / runtime — plain scalars on the entry. A runtime is normalized to the form
    // Hayagriva parses (`54 min` → `54:00`); one that can't be read is an error rather than a
    // silently dropped value.
    if edited.genre != current.genre {
        set_or_remove(inner, "genre", edited.genre.trim());
    }
    if edited.runtime != current.runtime {
        let typed = edited.runtime.trim();
        let runtime = if typed.is_empty() {
            String::new()
        } else {
            crate::item_kind::normalize_runtime(typed).ok_or_else(|| BibError::Yaml {
                path: Path::new("<entry>").to_path_buf(),
                message: format!(
                    "running time \"{typed}\" isn't one Kartoteka can read — try 54:00 or 1:02:03"
                ),
            })?
        };
        set_or_remove(inner, "runtime", &runtime);
    }

    // parent type — re-typing an existing parent (a podcast episode's show must be `audio`
    // for its name to appear in citations; see `crate::item_kind`).
    if edited.parent_type != current.parent_type && !edited.parent_type.trim().is_empty() {
        if let Some(parent) = container_mut(inner) {
            parent.insert(key_of("type"), key_of(edited.parent_type.trim()));
        }
    }

    // container — the first parent's title. A parent is created when there is none, typed by
    // what the entry is (a journal for an article, a book for a chapter, a show for an
    // episode, …).
    if edited.container != current.container || edited.container_short != current.container_short {
        let container = edited.container.trim();
        let parent_type = if edited.parent_type.trim().is_empty() {
            default_parent_type(
                inner
                    .get(key_of("type"))
                    .and_then(|v| v.as_str())
                    .unwrap_or(""),
            )
            .to_string()
        } else {
            edited.parent_type.trim().to_string()
        };
        set_container_title(
            inner,
            container,
            edited.container_short.trim(),
            &parent_type,
        );
    }

    // An event's place, on the event (creating it when the entry has none yet); any publisher
    // keeps only its name.
    if is_event && (place_changed || edited.container != current.container) {
        let place = edited.location.trim();
        write_publisher(inner, edited.publisher.trim(), "");
        if let Some(parent) = container_mut(inner) {
            set_or_remove(parent, "location", place);
            if is_bare(parent) {
                let i = yaml_slots(inner).container.expect("container exists");
                remove_parent(inner, i);
            }
        } else if !place.is_empty() {
            let mut parent = serde_yaml_ng::Mapping::new();
            parent.insert(key_of("type"), key_of(EVENT_TYPE));
            parent.insert(key_of("location"), key_of(place));
            push_parent(inner, parent);
        }
    }

    // Plain entry-level fields: numbers stay YAML numbers, the rest are strings.
    for (field, was, now) in [
        ("page-total", &current.page_total, &edited.page_total),
        ("chapter", &current.chapter, &edited.chapter),
    ] {
        if was != now {
            set_number_or_string(inner, field, now.trim());
        }
    }
    for (field, was, now) in [
        ("abstract", &current.abstract_text, &edited.abstract_text),
        ("note", &current.extra, &edited.extra),
        ("archive", &current.archive, &edited.archive),
        (
            "archive-location",
            &current.archive_location,
            &edited.archive_location,
        ),
        ("call-number", &current.call_number, &edited.call_number),
        ("organization", &current.organization, &edited.organization),
    ] {
        if was != now {
            set_or_remove(inner, field, now.trim());
        }
    }

    // Series (title, number, editors) — on the entry's own series parent, or its container's.
    let series_editors = |cs: &[Creator]| -> Vec<hayagriva::types::Person> {
        cs.iter()
            .filter(|c| c.role == CreatorRole::SeriesEditor)
            .map(Creator::to_person)
            .collect()
    };
    let editors_now = series_editors(&edited.creators);
    if edited.series != current.series
        || edited.series_number != current.series_number
        || editors_now != series_editors(&current.creators)
    {
        write_series(
            inner,
            edited.series.trim(),
            edited.series_number.trim(),
            &editors_now,
        )?;
    }

    // Original publication — the `type: original` parent.
    if edited.original_date != current.original_date
        || edited.original_title != current.original_title
        || edited.original_publisher != current.original_publisher
        || edited.original_location != current.original_location
    {
        write_original(inner, edited);
    }

    serde_yaml_ng::to_string(&doc).map_err(|e| BibError::Yaml {
        path: Path::new("<entry>").to_path_buf(),
        message: e.to_string(),
    })
}

/// The Hayagriva type a freshly created `parent:` gets for an entry of `entry_type`.
fn default_parent_type(entry_type: &str) -> &'static str {
    let entry_type = entry_type.to_lowercase();
    crate::item_kind::ITEM_KINDS
        .iter()
        .find(|k| k.entry_type == entry_type)
        .map(|k| k.parent_type)
        .unwrap_or("periodical")
}

fn yaml_type(m: &serde_yaml_ng::Mapping) -> String {
    m.get(serde_yaml_ng::Value::String("type".to_string()))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_lowercase()
}

/// The (lowercased) types of an entry mapping's parents, whether `parent:` is one mapping or a
/// list of them.
fn yaml_parent_types(entry: &serde_yaml_ng::Mapping) -> Vec<String> {
    use serde_yaml_ng::Value;
    match entry.get(Value::String("parent".to_string())) {
        Some(Value::Mapping(m)) => vec![yaml_type(m)],
        Some(Value::Sequence(seq)) => seq
            .iter()
            .map(|v| v.as_mapping().map(yaml_type).unwrap_or_default())
            .collect(),
        _ => Vec::new(),
    }
}

fn yaml_slots(entry: &serde_yaml_ng::Mapping) -> ParentSlots {
    parent_slots(&yaml_type(entry), &yaml_parent_types(entry))
}

fn parent_at_mut(
    entry: &mut serde_yaml_ng::Mapping,
    i: usize,
) -> Option<&mut serde_yaml_ng::Mapping> {
    match entry.get_mut(serde_yaml_ng::Value::String("parent".to_string()))? {
        serde_yaml_ng::Value::Mapping(m) if i == 0 => Some(m),
        serde_yaml_ng::Value::Sequence(seq) => seq.get_mut(i)?.as_mapping_mut(),
        _ => None,
    }
}

/// Add a parent, keeping any existing ones (a single `parent:` mapping becomes a list).
/// Returns its index.
fn push_parent(entry: &mut serde_yaml_ng::Mapping, parent: serde_yaml_ng::Mapping) -> usize {
    use serde_yaml_ng::Value;
    let key = Value::String("parent".to_string());
    let mut list = match entry.remove(&key) {
        Some(Value::Mapping(m)) => vec![Value::Mapping(m)],
        Some(Value::Sequence(seq)) => seq,
        _ => Vec::new(),
    };
    list.push(Value::Mapping(parent));
    let index = list.len() - 1;
    entry.insert(
        key,
        if list.len() == 1 {
            list.pop().expect("one item")
        } else {
            Value::Sequence(list)
        },
    );
    index
}

fn remove_parent(entry: &mut serde_yaml_ng::Mapping, i: usize) {
    use serde_yaml_ng::Value;
    let key = Value::String("parent".to_string());
    match entry.remove(&key) {
        Some(Value::Sequence(mut seq)) => {
            if i < seq.len() {
                seq.remove(i);
            }
            match seq.len() {
                0 => {}
                1 => {
                    entry.insert(key, seq.pop().expect("one item"));
                }
                _ => {
                    entry.insert(key, Value::Sequence(seq));
                }
            }
        }
        Some(Value::Mapping(m)) if i != 0 => {
            entry.insert(key, Value::Mapping(m));
        }
        _ => {}
    }
}

/// Write `publisher:` — a plain name, a `{name, location}` mapping, or nothing when both are
/// empty (Hayagriva's own `Publisher` serialization).
fn write_publisher(entry: &mut serde_yaml_ng::Mapping, name: &str, location: &str) {
    use serde_yaml_ng::Value;
    let key_of = |s: &str| Value::String(s.to_string());
    if name.is_empty() && location.is_empty() {
        entry.remove(key_of("publisher"));
    } else if location.is_empty() {
        entry.insert(key_of("publisher"), key_of(name));
    } else {
        let mut publisher = serde_yaml_ng::Mapping::new();
        if !name.is_empty() {
            publisher.insert(key_of("name"), key_of(name));
        }
        publisher.insert(key_of("location"), key_of(location));
        entry.insert(key_of("publisher"), Value::Mapping(publisher));
    }
}

/// A parent with nothing left in it but its `type` carries no information.
fn is_bare(parent: &serde_yaml_ng::Mapping) -> bool {
    parent.keys().all(|k| k.as_str() == Some("type"))
}

/// The mapping of the entry's container parent (journal, book, show), if it has one.
fn container_mut(entry: &mut serde_yaml_ng::Mapping) -> Option<&mut serde_yaml_ng::Mapping> {
    let i = yaml_slots(entry).container?;
    parent_at_mut(entry, i)
}

/// Set a scalar field where it already lives: on the entry if it has the key, else on its
/// container if that has it, else (new value) on the entry. An empty `value` removes it from
/// both places, so a cleared field really is cleared.
fn set_scalar_where_it_lives(entry: &mut serde_yaml_ng::Mapping, field: &str, value: &str) {
    use serde_yaml_ng::Value;
    let key = Value::String(field.to_string());
    if value.is_empty() {
        entry.remove(&key);
        if let Some(parent) = container_mut(entry) {
            parent.remove(&key);
        }
    } else if entry.contains_key(&key) {
        set_number_or_string(entry, field, value);
    } else if let Some(parent) = container_mut(entry).filter(|p| p.contains_key(&key)) {
        set_number_or_string(parent, field, value);
    } else {
        set_number_or_string(entry, field, value);
    }
}

/// Set the container's `title` (and its short form), creating the container when the entry
/// has none. An empty `title` removes it (and the container too, when that leaves it with
/// nothing but its type).
fn set_container_title(
    entry: &mut serde_yaml_ng::Mapping,
    title: &str,
    short: &str,
    parent_type: &str,
) {
    use serde_yaml_ng::Value;
    if let Some(i) = yaml_slots(entry).container {
        if let Some(parent) = parent_at_mut(entry, i) {
            set_format_string(parent, "title", title, short);
            if is_bare(parent) {
                remove_parent(entry, i);
            }
        }
        return;
    }
    if title.is_empty() {
        return;
    }
    let mut parent = serde_yaml_ng::Mapping::new();
    parent.insert(
        Value::String("type".to_string()),
        Value::String(parent_type.to_string()),
    );
    set_format_string(&mut parent, "title", title, short);
    push_parent(entry, parent);
}

/// Write the series title/number/editors. A book (and the other [`SELF_SERIES_TYPES`]) holds
/// its series as a parent of its own; a chapter, article or paper holds it on its container,
/// which is created (untitled) if need be. New series parents are typed `anthology` — a
/// `book`-typed one is also how Hayagriva spells a multi-volume set, and a book with its own
/// `volume:` under one renders "Vol. 3, pt. 3" in Chicago (see `docs/FIELDS-PLAN.md`).
fn write_series(
    entry: &mut serde_yaml_ng::Mapping,
    title: &str,
    number: &str,
    editors: &[hayagriva::types::Person],
) -> Result<()> {
    use serde_yaml_ng::Value;
    let key = |s: &str| Value::String(s.to_string());
    let empty = title.is_empty() && number.is_empty() && editors.is_empty();
    let entry_type = yaml_type(entry);

    let host: &mut serde_yaml_ng::Mapping = if series_host_is_entry(&entry_type) {
        entry
    } else {
        let index = match yaml_slots(entry).container {
            Some(i) => i,
            None if empty => return Ok(()),
            None => {
                let mut parent = serde_yaml_ng::Mapping::new();
                parent.insert(key("type"), key(default_parent_type(&entry_type)));
                push_parent(entry, parent)
            }
        };
        let container = parent_at_mut(entry, index).expect("container index is valid");
        if !series_host_is_entry(&yaml_type(container)) {
            if empty {
                return Ok(());
            }
            return Err(BibError::Yaml {
                path: Path::new("<entry>").to_path_buf(),
                message: "this kind of item can't carry a series that citation styles will \
                          find"
                    .to_string(),
            });
        }
        container
    };

    let index = match yaml_slots(host).series {
        Some(i) => i,
        None if empty => return Ok(()),
        None => {
            let mut parent = serde_yaml_ng::Mapping::new();
            parent.insert(key("type"), key("anthology"));
            push_parent(host, parent)
        }
    };
    let series = parent_at_mut(host, index).expect("series index is valid");
    // A `book`-typed series (BibTeX's) is also what Hayagriva calls a multi-volume set; as an
    // `anthology` it can't be misread as one (see `docs/FIELDS-PLAN.md`, D2).
    if yaml_type(series) == "book" {
        series.insert(key("type"), key("anthology"));
    }
    // The series' own short title can't be edited here, so keep it if the title is unchanged
    // apart from that.
    let existing_short = match series.get(key("title")) {
        Some(Value::Mapping(m)) => m
            .get(key("short"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    };
    set_format_string(series, "title", title, &existing_short);
    set_number_or_string(series, "volume", number);
    if editors.is_empty() {
        series.remove(key("editor"));
    } else {
        let values = editors
            .iter()
            .map(person_value)
            .collect::<Result<Vec<_>>>()?;
        series.insert(key("editor"), Value::Sequence(values));
    }
    if is_bare(series) {
        remove_parent(host, index);
    }
    Ok(())
}

/// Write the original-publication fields into the entry's `type: original` parent, creating
/// it when needed and removing it once it's empty.
fn write_original(entry: &mut serde_yaml_ng::Mapping, edited: &EntryFields) {
    use serde_yaml_ng::Value;
    let key = |s: &str| Value::String(s.to_string());
    let date = edited.original_date.trim();
    let title = edited.original_title.trim();
    let publisher = edited.original_publisher.trim();
    let location = edited.original_location.trim();
    let empty = [date, title, publisher, location]
        .iter()
        .all(|s| s.is_empty());
    let index = match yaml_slots(entry).original {
        Some(i) => i,
        None if empty => return,
        None => {
            let mut parent = serde_yaml_ng::Mapping::new();
            parent.insert(key("type"), key("original"));
            push_parent(entry, parent)
        }
    };
    let original = parent_at_mut(entry, index).expect("original index is valid");
    set_number_or_string(original, "date", date);
    set_or_remove(original, "title", title);
    if publisher.is_empty() && location.is_empty() {
        original.remove(key("publisher"));
    } else {
        let mut p = serde_yaml_ng::Mapping::new();
        if !publisher.is_empty() {
            p.insert(key("name"), key(publisher));
        }
        if !location.is_empty() {
            p.insert(key("location"), key(location));
        }
        original.insert(key("publisher"), Value::Mapping(p));
    }
    if is_bare(original) {
        remove_parent(entry, index);
    }
}

/// A Hayagriva formattable string: a bare scalar, or `{value, short}` when there's a short
/// form. An empty `value` removes the key (a short form alone means nothing).
fn set_format_string(map: &mut serde_yaml_ng::Mapping, key: &str, value: &str, short: &str) {
    use serde_yaml_ng::Value;
    let k = Value::String(key.to_string());
    if value.is_empty() {
        map.remove(&k);
    } else if short.is_empty() {
        map.insert(k, Value::String(value.to_string()));
    } else {
        let mut m = serde_yaml_ng::Mapping::new();
        m.insert(
            Value::String("value".to_string()),
            Value::String(value.to_string()),
        );
        m.insert(
            Value::String("short".to_string()),
            Value::String(short.to_string()),
        );
        map.insert(k, Value::Mapping(m));
    }
}

/// A case name with its " v. " kept lowercase through title-casing (Hayagriva's `{…}`).
pub fn protect_case_title(title: &str) -> String {
    title
        .replace(" v. ", " {v.} ")
        .replace(" {{v.}} ", " {v.} ")
}

/// Set `map[key]` to an integer when `value` is one (`volume: 7`, matching hand-written
/// Hayagriva), else the string; remove it when empty.
fn set_number_or_string(map: &mut serde_yaml_ng::Mapping, key: &str, value: &str) {
    use serde_yaml_ng::Value;
    let k = Value::String(key.to_string());
    if value.is_empty() {
        map.remove(&k);
    } else if let Ok(n) = value.parse::<i64>() {
        map.insert(k, Value::Number(n.into()));
    } else {
        map.insert(k, Value::String(value.to_string()));
    }
}

/// Set `map[key] = value` (as a string) when non-empty, else remove the key.
fn set_or_remove(map: &mut serde_yaml_ng::Mapping, key: &str, value: &str) {
    let k = serde_yaml_ng::Value::String(key.to_string());
    if value.is_empty() {
        map.remove(&k);
    } else {
        map.insert(k, serde_yaml_ng::Value::String(value.to_string()));
    }
}

fn to_value<T: serde::Serialize>(v: &T) -> Result<serde_yaml_ng::Value> {
    serde_yaml_ng::to_value(v).map_err(|e| BibError::Yaml {
        path: Path::new("<entry>").to_path_buf(),
        message: e.to_string(),
    })
}

// A family-only name with a space or comma in it ("Symeon the New Theologian", an
// organization) must be written in Hayagriva's `{name: …}` map form: as a bare scalar it
// is re-split into given + family on the next read ("Symeon the" / "New Theologian"), and
// citations then print only "New Theologian".
pub(crate) fn person_value(p: &hayagriva::types::Person) -> Result<serde_yaml_ng::Value> {
    let whole_name = p.given_name.is_none()
        && p.alias.is_none()
        && p.prefix.is_none()
        && p.name.contains(|c: char| c.is_whitespace() || c == ',');
    if !whole_name {
        return to_value(p);
    }
    let mut m = serde_yaml_ng::Mapping::new();
    m.insert(
        serde_yaml_ng::Value::String("name".into()),
        serde_yaml_ng::Value::String(p.name.clone()),
    );
    if let Some(suffix) = &p.suffix {
        m.insert(
            serde_yaml_ng::Value::String("suffix".into()),
            serde_yaml_ng::Value::String(suffix.clone()),
        );
    }
    Ok(serde_yaml_ng::Value::Mapping(m))
}

/// Write `creators` into `map`'s `author`/`editor`/`affiliated` keys (via
/// [`creator::write_creators`]), removing any of the three that end up empty. Each
/// `Person`/`PersonsWithRoles` serializes through Hayagriva's own `Serialize` impl (a bare
/// scalar `"Family, Given"` string, or its `{name, given-name, …}` map form), matching exactly
/// how these fields already look on disk.
pub(crate) fn write_creators_into(
    map: &mut serde_yaml_ng::Mapping,
    creators: &[Creator],
) -> Result<()> {
    use serde_yaml_ng::Value;

    fn set_seq(map: &mut serde_yaml_ng::Mapping, key: &str, items: Vec<Value>) {
        let k = Value::String(key.to_string());
        if items.is_empty() {
            map.remove(&k);
        } else {
            map.insert(k, Value::Sequence(items));
        }
    }

    let (authors, editors, affiliated) = creator::write_creators(creators);
    let author_vals: Vec<Value> = authors.iter().map(person_value).collect::<Result<_>>()?;
    let editor_vals: Vec<Value> = editors.iter().map(person_value).collect::<Result<_>>()?;
    let affiliated_vals: Vec<Value> = affiliated
        .iter()
        .map(|g| {
            let mut v = to_value(g)?;
            if let Value::Mapping(m) = &mut v {
                let names = g
                    .names
                    .iter()
                    .map(person_value)
                    .collect::<Result<Vec<_>>>()?;
                m.insert(Value::String("names".into()), Value::Sequence(names));
            }
            Ok(v)
        })
        .collect::<Result<_>>()?;

    set_seq(map, "author", author_vals);
    set_seq(map, "editor", editor_vals);
    set_seq(map, "affiliated", affiliated_vals);

    Ok(())
}

#[cfg(test)]
mod book_part_tests {
    use super::*;

    fn anthology() -> HEntry {
        let yaml = "the-book:\n  type: book\n  title: Essays on Being\n  author:\n    - Doe, Jane\n  date: 1985\n  publisher: Big Press\n";
        parse_single(yaml, Path::new("the-book.yml")).unwrap().entry
    }

    #[test]
    fn book_part_yaml_embeds_source_as_editor_parent() {
        let book = anthology();
        let yaml = book_part_yaml(
            &book,
            CreatorRole::Editor,
            "chapter",
            "On Personhood",
            &[Creator::new(CreatorRole::Author, "Smith", "John")],
            "45-67",
        )
        .unwrap();
        let parsed = parse_single(&yaml, Path::new("new-item.yml")).unwrap();
        assert_eq!(
            title_string(&parsed.entry).as_deref(),
            Some("On Personhood")
        );
        assert_eq!(
            parsed.entry.page_range().map(|r| r.to_string()),
            Some("45-67".to_string())
        );
        let parent = parsed.entry.parents().first().expect("has a parent");
        assert_eq!(title_string(parent).as_deref(), Some("Essays on Being"));
        assert!(
            parent.editors().is_some(),
            "source author should become parent editor"
        );
        assert!(
            parent.authors().is_none(),
            "author should be moved, not duplicated"
        );
    }

    #[test]
    fn refresh_pulls_in_a_retitled_source() {
        let mut book = anthology();
        let original = book_part_yaml(
            &book,
            CreatorRole::Editor,
            "chapter",
            "On Personhood",
            &[Creator::new(CreatorRole::Author, "Smith", "John")],
            "",
        )
        .unwrap();
        let added = parse_single(&original, Path::new("new-item.yml")).unwrap();

        book.set_title("Essays on Being, Revised".to_string().into());
        let refreshed = refresh_book_part_parent(
            &serialize_entry_as(&added.entry, &added.key).unwrap(),
            &book,
            CreatorRole::Editor,
        )
        .unwrap();
        let reparsed = parse_single(&refreshed, Path::new("new-item.yml")).unwrap();
        assert_eq!(
            title_string(&reparsed.entry).as_deref(),
            Some("On Personhood")
        );
        let parent = reparsed.entry.parents().first().expect("has a parent");
        assert_eq!(
            title_string(parent).as_deref(),
            Some("Essays on Being, Revised")
        );
    }
}

#[cfg(test)]
mod field_tests {
    use super::*;

    const ARTICLE: &str = "doe2001top:\n  type: article\n  title: On Things\n  author: Doe, Jane\n  date: 2001\n  page-range: 5-9\n  parent:\n    type: periodical\n    title: Journal of Things\n    volume: 7\n    issue: 2\n";

    fn parse(yaml: &str) -> HEntry {
        parse_single(yaml, Path::new("x.yml")).unwrap().entry
    }

    fn edit(yaml: &str, f: impl FnOnce(&mut EntryFields)) -> (String, EntryFields) {
        let current = read_fields(&parse(yaml));
        let mut edited = current.clone();
        f(&mut edited);
        let out = apply_fields_to_yaml(yaml, &current, &edited).unwrap();
        let after = read_fields(&parse(&out));
        (out, after)
    }

    #[test]
    fn an_events_place_is_written_on_the_event() {
        // New slides: the course and the place both land on the `conference` parent.
        let blank = "s:\n  type: misc\n  title: Week 8\n";
        let (out, after) = edit(blank, |f| {
            f.parent_type = EVENT_TYPE.into();
            f.container = "HIST 210".into();
            f.location = "Example University, Toronto".into();
        });
        assert_eq!(after.container, "HIST 210");
        assert_eq!(after.location, "Example University, Toronto");
        assert!(!out.contains("publisher"), "{out}");
        let parent = parse(&out).parents()[0].clone();
        assert_eq!(
            parent.location().map(|l| l.value.to_string()).as_deref(),
            Some("Example University, Toronto")
        );

        // A place with no course yet still has somewhere to go.
        let (out, after) = edit(blank, |f| {
            f.parent_type = EVENT_TYPE.into();
            f.location = "Toronto".into();
        });
        assert_eq!(after.location, "Toronto");
        assert!(out.contains("type: conference"), "{out}");

        // An older presentation with its place under `publisher:` moves it on the next edit
        // of the place, keeping the publisher's name.
        let old = "p:\n  type: misc\n  title: Talk\n  publisher:\n    name: Example Society\n    location: Toronto\n  parent:\n    type: conference\n    title: Annual Meeting\n";
        assert_eq!(read_fields(&parse(old)).location, "Toronto");
        let (out, after) = edit(old, |f| f.location = "Montreal".into());
        assert_eq!(after.location, "Montreal");
        assert_eq!(after.publisher, "Example Society");
        assert!(!out.contains("name: Example Society"), "{out}");

        // Made into a book, the place becomes the publisher's again.
        let (slides_yaml, _) = edit(blank, |f| {
            f.parent_type = EVENT_TYPE.into();
            f.container = "HIST 210".into();
            f.location = "Toronto".into();
        });
        let (out, after) = edit(&slides_yaml, |f| {
            f.entry_type = "book".into();
            f.parent_type = "periodical".into();
        });
        assert_eq!(after.location, "Toronto");
        assert!(out.contains("publisher:"), "{out}");
    }

    #[test]
    fn reads_container_volume_issue_pages() {
        let f = read_fields(&parse(ARTICLE));
        assert_eq!(f.container, "Journal of Things");
        assert_eq!(f.volume, "7");
        assert_eq!(f.issue, "2");
        assert_eq!(f.pages, "5-9");
    }

    #[test]
    fn volume_edit_stays_on_the_parent_where_it_lives() {
        let (out, after) = edit(ARTICLE, |f| f.volume = "8".into());
        assert_eq!(after.volume, "8");
        assert!(!out.contains("\n  volume:"), "moved to the entry: {out}");
        assert!(out.contains("    volume: 8"), "{out}");
    }

    #[test]
    fn untouched_fields_are_left_exactly_alone() {
        let (_, after) = edit(ARTICLE, |f| f.pages = "5-10".into());
        assert_eq!(after.pages, "5-10");
        assert_eq!((after.volume.as_str(), after.issue.as_str()), ("7", "2"));
        assert_eq!(after.container, "Journal of Things");
    }

    #[test]
    fn clearing_a_field_removes_it() {
        let (out, after) = edit(ARTICLE, |f| {
            f.issue = String::new();
            f.pages = String::new();
        });
        assert_eq!(after.issue, "");
        assert_eq!(after.pages, "");
        assert!(
            !out.contains("issue:") && !out.contains("page-range"),
            "{out}"
        );
    }

    #[test]
    fn a_new_container_creates_a_typed_parent() {
        let bare =
            "doe2001on:\n  type: article\n  title: On Things\n  author: Doe, Jane\n  date: 2001\n";
        let (out, after) = edit(bare, |f| {
            f.container = "Journal of Things".into();
            f.volume = "3".into();
            f.url = "https://example.org/x".into();
        });
        assert_eq!(after.container, "Journal of Things");
        assert_eq!(after.volume, "3");
        assert_eq!(after.url, "https://example.org/x");
        assert!(out.contains("type: periodical"), "{out}");
        let chapter = "c:\n  type: chapter\n  title: A Chapter\n  author: Doe, Jane\n";
        let (out, _) = edit(chapter, |f| f.container = "The Book".into());
        assert!(out.contains("type: anthology"), "{out}");
    }

    #[test]
    fn a_url_with_an_access_date_keeps_its_date() {
        let yaml = "w:\n  type: web\n  title: A Page\n  url:\n    value: https://old.example/\n    date: 2024-05-01\n";
        let (out, after) = edit(yaml, |f| f.url = "https://new.example/".into());
        assert_eq!(after.url, "https://new.example/");
        assert!(out.contains("2024-05-01"), "access date lost: {out}");
    }

    fn chicago(yaml: &str) -> String {
        let entry = parse(yaml);
        let style = crate::render::resolve_style("chicago-author-date").unwrap();
        crate::render::render_bibliography(&[&entry], &style, hayagriva::BufWriteFormat::Plain)
            .unwrap()
            .remove(0)
            .text
    }

    const BOOK: &str = "b:\n  type: book\n  title: The Book\n  author: Doe, Jane\n  date: 1999\n  publisher: Fortress\n";

    #[test]
    fn a_book_series_is_its_own_anthology_parent_and_renders() {
        let (out, after) = edit(BOOK, |f| {
            f.series = "Library of Theology".into();
            f.series_number = "12".into();
            f.volume = "3".into();
        });
        assert_eq!(after.series, "Library of Theology");
        assert_eq!(after.series_number, "12");
        assert_eq!(after.volume, "3", "series number leaked into volume");
        assert_eq!(after.container, "", "series shown as Published in");
        assert!(out.contains("type: anthology"), "{out}");
        let text = chicago(&out);
        assert!(text.contains("Library of Theology 12"), "{text}");
        assert!(!text.contains("pt."), "read as a multi-volume set: {text}");
    }

    #[test]
    fn a_series_editor_is_stored_on_the_series() {
        let (out, after) = edit(BOOK, |f| {
            f.series = "Library of Theology".into();
            f.creators
                .push(Creator::new(CreatorRole::SeriesEditor, "Smith", "Sam"));
        });
        let series_editors: Vec<_> = after
            .creators
            .iter()
            .filter(|c| c.role == CreatorRole::SeriesEditor)
            .collect();
        assert_eq!(series_editors.len(), 1);
        let entry = parse(&out);
        assert!(
            entry.editors().is_none(),
            "written as the book's editor: {out}"
        );
        // Clearing the series and its editor removes the parent altogether.
        let (out, after) = edit(&out, |f| {
            f.series.clear();
            f.creators.retain(|c| c.role != CreatorRole::SeriesEditor);
        });
        assert_eq!(after.series, "");
        assert!(!out.contains("parent"), "{out}");
    }

    #[test]
    fn a_bibtex_style_book_series_reads_as_series() {
        // Hayagriva's BibTeX import writes a book's series as a `book`-typed parent.
        let yaml = "b:\n  type: book\n  title: The Book\n  parent:\n    type: book\n    title: Old Series\n    volume: 4\n";
        let f = read_fields(&parse(yaml));
        assert_eq!(
            (f.series.as_str(), f.series_number.as_str()),
            ("Old Series", "4")
        );
        assert_eq!((f.container.as_str(), f.volume.as_str()), ("", ""));
    }

    #[test]
    fn a_chapter_series_goes_on_its_book() {
        let chapter = "c:\n  type: chapter\n  title: A Chapter\n  author: Zed, Zoe\n  parent:\n    type: anthology\n    title: Big Anthology\n    date: 2001\n";
        let (out, after) = edit(chapter, |f| {
            f.series = "Studies in Things".into();
            f.series_number = "7".into();
        });
        assert_eq!(after.container, "Big Anthology");
        assert_eq!(after.series, "Studies in Things");
        let entry = parse(&out);
        let book = &entry.parents()[0];
        assert_eq!(
            title_string(&book.parents()[0]).as_deref(),
            Some("Studies in Things")
        );
        assert!(chicago(&out).contains("Studies in Things 7"), "{out}");
    }

    #[test]
    fn adding_a_container_keeps_an_existing_series() {
        let (out, _) = edit(BOOK, |f| f.series = "A Series".into());
        let (_, after) = edit(&out, |f| f.container = "Somewhere".into());
        assert_eq!(after.series, "A Series");
        assert_eq!(after.container, "Somewhere");
    }

    #[test]
    fn short_titles_round_trip_and_survive_a_title_edit() {
        let (out, after) = edit(ARTICLE, |f| {
            f.short_title = "Things".into();
            f.container_short = "JoT".into();
        });
        assert_eq!(after.short_title, "Things");
        assert_eq!(after.container_short, "JoT");
        let (_, after) = edit(&out, |f| f.title = "On More Things".into());
        assert_eq!(after.title, "On More Things");
        assert_eq!(after.short_title, "Things");
        assert_eq!(after.container_short, "JoT");
    }

    #[test]
    fn original_publication_is_an_original_parent() {
        let (out, after) = edit(BOOK, |f| {
            f.original_date = "1937".into();
            f.original_title = "Orig Titel".into();
            f.original_publisher = "Verlag".into();
            f.original_location = "Berlin".into();
        });
        assert_eq!(after.original_date, "1937");
        assert_eq!(after.original_publisher, "Verlag");
        assert_eq!(after.original_location, "Berlin");
        assert!(chicago(&out).contains("(1937) 1999"), "{}", chicago(&out));
        let (out, after) = edit(&out, |f| {
            f.original_date.clear();
            f.original_title.clear();
            f.original_publisher.clear();
            f.original_location.clear();
        });
        assert_eq!(after.original_date, "");
        assert!(!out.contains("original"), "{out}");
    }

    #[test]
    fn scalars_identifiers_and_access_date_round_trip() {
        let (out, after) = edit(ARTICLE, |f| {
            f.edition = "2".into();
            f.volume_total = "5".into();
            f.page_total = "412".into();
            f.chapter = "3".into();
            f.language = "de".into();
            f.abstract_text = "About things.".into();
            f.extra = "Reprinted 2004.".into();
            f.archive = "Some Archive".into();
            f.archive_location = "Box 4".into();
            f.call_number = "BT 75".into();
            f.issn = "1234-5678".into();
            f.pmid = "123".into();
            f.arxiv = "2101.00001".into();
            f.number = "TR-9".into();
            f.version = "2.1".into();
            f.organization = "Some Court".into();
            f.url = "https://example.org/".into();
            f.accessed = "2026-11-30".into();
        });
        assert_eq!(after.edition, "2");
        assert_eq!(after.volume_total, "5");
        assert_eq!(after.page_total, "412");
        assert_eq!(after.chapter, "3");
        assert_eq!(after.language, "de");
        assert_eq!(after.abstract_text, "About things.");
        assert_eq!(after.extra, "Reprinted 2004.");
        assert_eq!(after.archive_location, "Box 4");
        assert_eq!(after.call_number, "BT 75");
        assert_eq!(
            (after.issn.as_str(), after.pmid.as_str()),
            ("1234-5678", "123")
        );
        assert_eq!(
            (after.arxiv.as_str(), after.number.as_str()),
            ("2101.00001", "TR-9")
        );
        assert_eq!(after.organization, "Some Court");
        assert_eq!(after.version, "2.1");
        assert_eq!(after.accessed, "2026-11-30");
        assert!(out.contains("note: Reprinted 2004."), "{out}");
        // Clearing the access date keeps the URL.
        let (_, after) = edit(&out, |f| f.accessed.clear());
        assert_eq!(
            (after.url.as_str(), after.accessed.as_str()),
            ("https://example.org/", "")
        );
    }

    #[test]
    fn an_access_date_without_a_url_is_refused() {
        let current = read_fields(&parse(BOOK));
        let mut edited = current.clone();
        edited.accessed = "2026-11-30".into();
        assert!(apply_fields_to_yaml(BOOK, &current, &edited).is_err());
    }

    #[test]
    fn a_full_date_reads_whole() {
        let yaml = "b:\n  type: book\n  title: T\n  date: 1999-05-03\n";
        assert_eq!(read_fields(&parse(yaml)).year, "1999-05-03");
        assert_eq!(read_fields(&parse(BOOK)).year, "1999");
    }

    #[test]
    fn one_person_in_two_roles_is_written_under_both() {
        let (out, after) = edit(BOOK, |f| {
            f.creators
                .push(Creator::new(CreatorRole::Editor, "Roe", "Rick"));
            f.creators
                .push(Creator::new(CreatorRole::Commentator, "Roe", "Rick"));
        });
        let entry = parse(&out);
        assert_eq!(entry.editors().map(|e| e.len()), Some(1));
        assert!(out.contains("role: commentator"), "{out}");
        assert_eq!(after.creators.len(), 3);
    }

    #[test]
    fn a_parent_written_as_a_list_is_handled() {
        let yaml = "a:\n  type: article\n  title: T\n  parent:\n  - type: periodical\n    title: Old Journal\n";
        let (_, after) = edit(yaml, |f| f.container = "New Journal".into());
        assert_eq!(after.container, "New Journal");
    }

    #[test]
    fn a_case_name_keeps_its_lowercase_v() {
        let yaml = "c:\n  type: misc\n  title: Doe v. Roe\n  date: 1973\n";
        let (out, after) = edit(yaml, |f| {
            f.entry_type = "case".into();
            f.parent_type = "book".into();
            f.container = "U.S.".into();
            f.volume = "410".into();
            f.pages = "113".into();
            f.organization = "Supreme Court".into();
        });
        assert_eq!(after.title, "Doe v. Roe", "{out}");
        assert_eq!(
            chicago(&out),
            "Doe v. Roe, 410 U.S. 113 (Supreme Court 1973)."
        );
        // Editing it again doesn't double the braces.
        let (out2, after2) = edit(&out, |f| f.title = "Doe v. Roe II".into());
        assert_eq!(after2.title, "Doe v. Roe II", "{out2}");
        assert!(out2.contains("{v.}") && !out2.contains("{{"), "{out2}");
    }

    #[test]
    fn older_shapes_are_rewritten_into_ones_that_cite_their_container() {
        use crate::item_kind::{kind_of, retype, ITEM_KINDS};
        for (yaml, container) in [
            ("n:\n  type: newspaper\n  title: Storm Hits\n  author: Doe, Jane\n  date: 2020-03-04\n  parent:\n    type: periodical\n    title: The Daily Example\n", "The Daily Example"),
            ("w:\n  type: web\n  title: About\n  author: Doe, Jane\n  date: 2021\n  parent:\n    type: periodical\n    title: Example Site\n", "Example Site"),
            ("b:\n  type: blog\n  title: Why\n  author: Doe, Jane\n  date: 2021\n  parent:\n    type: periodical\n    title: Example Blog\n", "Example Blog"),
            ("c:\n  type: conference\n  title: On Examples\n  author: Doe, Jane\n  date: 2019\n  parent:\n    type: proceedings\n    title: Proceedings of the Example Society\n", "Proceedings of the Example Society"),
            ("e:\n  type: entry\n  title: Hope\n  author: Doe, Jane\n  date: 2005\n  parent:\n    type: reference\n    title: Encyclopedia of Example\n", "Encyclopedia of Example"),
        ] {
            // (The encyclopedia's title does print before, but as a book's title, after the
            // entry's own.)
            if !yaml.starts_with("e:") {
                assert!(!chicago(yaml).contains(container), "already fine? {yaml}");
            }
            let current = read_fields(&parse(yaml));
            let kind = &ITEM_KINDS[kind_of(&current).unwrap()];
            assert!(kind.should_reshape(&current), "{}", kind.label);
            let (out, after) = edit(yaml, |f| retype(f, kind));
            assert_eq!(after.container, container, "{out}");
            assert!(chicago(&out).contains(container), "{}: {}", kind.label, chicago(&out));
            assert!(!kind.should_reshape(&after), "{out}");
        }
    }
}
