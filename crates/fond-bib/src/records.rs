//! Import from reference-manager exports other than BibTeX: **RIS** (what Zotero, Mendeley,
//! EndNote, and every publisher's "Export citation" button produce) and **CSL-JSON** (Zotero's
//! and Better BibTeX's JSON export).
//!
//! Both readers turn each source record into a format-neutral [`Work`], and one writer
//! ([`Library::import_records`]) puts works into the library — so keys, tags, duplicate
//! handling and the report behave the same whichever format came in.
//!
//! **Citation keys.** Better BibTeX keys are what a Zotero user's Typst documents already
//! cite, so a CSL-JSON record's `citation-key` (or a plain-looking `id`) is kept as the key.
//! RIS carries no usable key, so those entries get fresh keys.

use std::path::Path;

use serde_json::Value as Json;

use crate::creator::{Creator, CreatorRole};
use crate::error::{BibError, Result};
use crate::import::{ImportOptions, ImportReport};
use crate::library::Library;
use crate::{entry, util};

/// What kind of work a record describes — the common ground between RIS and CSL types,
/// each one of Kartoteka's kinds (`crate::item_kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Article,
    Magazine,
    Newspaper,
    Book,
    Anthology,
    Chapter,
    Encyclopedia,
    Conference,
    Thesis,
    Report,
    Web,
    Blog,
    Forum,
    Manuscript,
    Letter,
    Preprint,
    Patent,
    Case,
    Statute,
    Bill,
    Artwork,
    Map,
    Software,
    Dataset,
    Presentation,
    Slides,
    Film,
    Video,
    Audio,
    Podcast,
    Interview,
    Broadcast,
    Misc,
}

impl Kind {
    /// The kind of work it is in the editor, which says how it's written.
    pub fn item_kind(self) -> &'static crate::item_kind::ItemKind {
        let id = match self {
            Kind::Article => "journal-article",
            Kind::Magazine => "magazine-article",
            Kind::Newspaper => "newspaper-article",
            Kind::Book => "book",
            Kind::Anthology => "anthology",
            Kind::Chapter => "book-chapter",
            Kind::Encyclopedia => "encyclopedia-entry",
            Kind::Conference => "conference-paper",
            Kind::Thesis => "thesis",
            Kind::Report => "report",
            Kind::Web => "web-page",
            Kind::Blog => "blog-post",
            Kind::Forum => "forum-post",
            Kind::Manuscript => "manuscript",
            Kind::Letter => "letter",
            Kind::Preprint => "preprint",
            Kind::Patent => "patent",
            Kind::Case => "case",
            Kind::Statute => "statute",
            Kind::Bill => "bill",
            Kind::Artwork => "artwork",
            Kind::Map => "map",
            Kind::Software => "software",
            Kind::Dataset => "dataset",
            Kind::Presentation => "presentation",
            Kind::Slides => "slides",
            Kind::Film => "film",
            Kind::Video => "video",
            Kind::Audio => "audio",
            Kind::Podcast => "podcast-episode",
            Kind::Interview => "interview",
            Kind::Broadcast => "tv-episode",
            Kind::Misc => "misc",
        };
        crate::item_kind::by_id(id).expect("every Kind names an item kind")
    }
}

/// One imported reference, independent of the format it came from. Every field but the
/// kind, key, tags and record is an [`entry::EntryFields`] field of the same name.
#[derive(Debug, Clone, Default)]
pub struct Work {
    pub kind: Option<Kind>,
    /// A citation key to keep, if the source supplied a usable one.
    pub key: Option<String>,
    pub title: String,
    pub short_title: String,
    pub creators: Vec<Creator>,
    /// `YYYY`, `YYYY-MM` or `YYYY-MM-DD`.
    pub date: String,
    /// Journal, book or proceedings title.
    pub container: String,
    /// Journal abbreviation.
    pub container_short: String,
    pub series: String,
    pub series_number: String,
    pub volume: String,
    pub issue: String,
    pub pages: String,
    pub publisher: String,
    pub place: String,
    pub doi: String,
    pub isbn: String,
    pub issn: String,
    pub pmid: String,
    pub pmcid: String,
    pub url: String,
    /// `YYYY-MM-DD`.
    pub accessed: String,
    pub language: String,
    pub edition: String,
    pub volume_total: String,
    pub page_total: String,
    pub chapter: String,
    pub genre: String,
    pub abstract_text: String,
    /// Zotero's Extra (Hayagriva `note`).
    pub extra: String,
    pub archive: String,
    pub archive_location: String,
    pub call_number: String,
    pub number: String,
    pub version: String,
    pub organization: String,
    pub runtime: String,
    pub original_date: String,
    pub original_title: String,
    pub original_publisher: String,
    pub original_location: String,
    /// Note `record:` values (`crate::record`): Rights, Library Catalog, Scale, …
    pub record: std::collections::BTreeMap<String, String>,
    pub tags: Vec<String>,
    /// Source fields that had no home in the entry, for the report.
    pub unmapped: Vec<String>,
}

impl Work {
    /// The entry as one-key Hayagriva YAML under `key`, written by the editor's own field
    /// writer ([`entry::apply_fields_to_yaml`]) so imported series, short titles, original
    /// publication and the rest land exactly where an edit would put them.
    pub(crate) fn to_yaml(&self, key: &str) -> Result<String> {
        let kind = self.kind.unwrap_or(Kind::Misc).item_kind();
        let base = format!("_:\n  type: {}\n", kind.entry_type);
        let current = entry::read_fields(&entry::parse_single(&base, Path::new("<import>"))?.entry);
        let t = |s: &str| s.trim().to_string();
        let title = if kind.entry_type == "case" {
            entry::protect_case_title(self.title.trim())
        } else {
            t(&self.title)
        };
        let mut edited = entry::EntryFields {
            entry_type: kind.entry_type.to_string(),
            parent_type: kind.parent_type.to_string(),
            genre: if self.genre.trim().is_empty() {
                kind.genre.unwrap_or_default().to_string()
            } else {
                t(&self.genre)
            },
            title,
            short_title: t(&self.short_title),
            creators: self.creators.clone(),
            year: t(&self.date),
            container: t(&self.container),
            container_short: if self.container.trim().is_empty() {
                String::new()
            } else {
                t(&self.container_short)
            },
            series: t(&self.series),
            series_number: if self.series.trim().is_empty() {
                String::new()
            } else {
                t(&self.series_number)
            },
            volume: t(&self.volume),
            issue: t(&self.issue),
            pages: t(&self.pages),
            publisher: t(&self.publisher),
            location: t(&self.place),
            doi: t(&self.doi),
            isbn: t(&self.isbn),
            issn: t(&self.issn),
            pmid: t(&self.pmid),
            pmcid: t(&self.pmcid),
            url: t(&self.url),
            accessed: if self.url.trim().is_empty() {
                String::new()
            } else {
                t(&self.accessed)
            },
            language: t(&self.language),
            edition: t(&self.edition),
            volume_total: t(&self.volume_total),
            page_total: t(&self.page_total),
            chapter: t(&self.chapter),
            abstract_text: t(&self.abstract_text),
            extra: t(&self.extra),
            archive: t(&self.archive),
            archive_location: t(&self.archive_location),
            call_number: t(&self.call_number),
            number: t(&self.number),
            version: t(&self.version),
            organization: t(&self.organization),
            runtime: if kind.is_media {
                crate::item_kind::normalize_runtime(&self.runtime).unwrap_or_default()
            } else {
                String::new()
            },
            original_date: t(&self.original_date),
            original_title: t(&self.original_title),
            original_publisher: t(&self.original_publisher),
            original_location: t(&self.original_location),
            ..current.clone()
        };
        // At an event (a presentation, slides) the institution is part of the place, and a
        // publisher would make Chicago drop the event's name (see `EntryFields::location`).
        if kind.parent_type == entry::EVENT_TYPE && !edited.publisher.is_empty() {
            edited.location = [edited.publisher.as_str(), edited.location.as_str()]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(", ");
            edited.publisher.clear();
        }
        // A series only a few kinds can carry (a web page's would be refused).
        if !entry::supports_series(kind.entry_type, kind.parent_type) {
            edited.series.clear();
            edited.series_number.clear();
            edited
                .creators
                .retain(|c| c.role != CreatorRole::SeriesEditor);
        }
        // Source data isn't always clean: a field Hayagriva can't read (a language name it
        // doesn't know, a malformed date) is dropped rather than failing the whole record.
        let attempts: [&dyn Fn(&mut entry::EntryFields); 4] = [
            &|_| {},
            &|f| f.language.clear(),
            &|f| {
                f.language.clear();
                f.accessed.clear();
                f.original_date.clear();
            },
            &|f| {
                f.language.clear();
                f.accessed.clear();
                f.original_date.clear();
                f.edition.clear();
                f.volume_total.clear();
                f.page_total.clear();
                f.chapter.clear();
            },
        ];
        let mut last_err = None;
        for fix in attempts {
            let mut try_fields = edited.clone();
            fix(&mut try_fields);
            match entry::apply_fields_to_yaml(&base, &current, &try_fields)
                .and_then(|yaml| entry::parse_single(&yaml, Path::new("<import>")))
            {
                Ok(parsed) => return entry::serialize_entry_as(&parsed.entry, key),
                Err(e) => last_err = Some(e),
            }
        }
        Err(BibError::Import {
            message: format!(
                "could not build entry YAML: {}",
                last_err.map(|e| e.to_string()).unwrap_or_default()
            ),
        })
    }
}

// --- RIS ----------------------------------------------------------------------------------

/// Parse RIS text into works. Tolerates a byte-order mark, CRLF line endings, continuation
/// lines, and records missing their closing `ER` tag.
pub fn parse_ris(text: &str) -> Result<Vec<Work>> {
    let text = text.trim_start_matches('\u{feff}');
    // (tag, value) pairs for the record being read.
    let mut current: Vec<(String, String)> = Vec::new();
    let mut works = Vec::new();

    let finish = |current: &mut Vec<(String, String)>, works: &mut Vec<Work>| {
        if !current.is_empty() {
            works.push(ris_work(current));
            current.clear();
        }
    };

    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if let Some((tag, value)) = ris_line(line) {
            match tag {
                "TY" => {
                    finish(&mut current, &mut works);
                    current.push((tag.to_string(), value.to_string()));
                }
                "ER" => finish(&mut current, &mut works),
                _ => current.push((tag.to_string(), value.to_string())),
            }
        } else if !line.trim().is_empty() {
            // A continuation of the previous value.
            if let Some((_, value)) = current.last_mut() {
                value.push(' ');
                value.push_str(line.trim());
            }
        }
    }
    finish(&mut current, &mut works);

    if works.is_empty() {
        return Err(BibError::Import {
            message: "no RIS records found in that file".to_string(),
        });
    }
    Ok(works)
}

/// `TY  - JOUR` → `("TY", "JOUR")`. The tag is two upper-case letters/digits; the separator is
/// a dash with at least one space before it.
fn ris_line(line: &str) -> Option<(&str, &str)> {
    let tag = line.get(..2)?;
    if !tag
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    {
        return None;
    }
    let rest = line.get(2..)?;
    if !rest.starts_with(' ') {
        return None;
    }
    let rest = rest.trim_start().strip_prefix('-')?;
    Some((tag, rest.trim()))
}

fn ris_kind(code: &str) -> Kind {
    match code {
        "JOUR" | "JFULL" | "EJOUR" | "ABST" | "INPR" => Kind::Article,
        "MGZN" => Kind::Magazine,
        "NEWS" => Kind::Newspaper,
        "BOOK" | "EBOOK" | "SER" => Kind::Book,
        "EDBOOK" | "ANTH" => Kind::Anthology,
        "CHAP" | "ECHAP" => Kind::Chapter,
        "ENCYC" | "DICT" => Kind::Encyclopedia,
        "CONF" | "CPAPER" => Kind::Conference,
        "THES" => Kind::Thesis,
        "RPRT" | "STAND" | "GOVDOC" => Kind::Report,
        "ELEC" | "WEB" => Kind::Web,
        "BLOG" => Kind::Blog,
        "MANSCPT" | "UNPB" => Kind::Manuscript,
        "PCOMM" => Kind::Letter,
        "PAT" => Kind::Patent,
        "CASE" => Kind::Case,
        "STAT" => Kind::Statute,
        "BILL" => Kind::Bill,
        "ART" => Kind::Artwork,
        "MAP" => Kind::Map,
        "COMP" => Kind::Software,
        "DATA" | "AGGR" => Kind::Dataset,
        "SLIDE" => Kind::Slides,
        "MPCT" => Kind::Film,
        "VIDEO" => Kind::Video,
        "SOUND" | "MUSIC" => Kind::Audio,
        _ => Kind::Misc,
    }
}

/// Every RIS tag [`ris_work`] reads; anything else is reported as unmapped.
const RIS_MAPPED: &[&str] = &[
    "TY", "TI", "T1", "T2", "T3", "BT", "JO", "JF", "JA", "J2", "ST", "VL", "IS", "CP", "PB", "CY",
    "DO", "DI", "UR", "L1", "L2", "LA", "ET", "KW", "DA", "PY", "Y1", "Y2", "SP", "EP", "SN", "AU",
    "A1", "A2", "A3", "ED", "A4", "TA", "ID", "ER", "AB", "N2", "DB", "DP", "AN", "CN", "M1", "M3",
    "NV", "RP", "SE",
];

fn ris_work(fields: &[(String, String)]) -> Work {
    let get = |tags: &[&str]| -> String {
        tags.iter()
            .find_map(|t| fields.iter().find(|(k, v)| k == t && !v.is_empty()))
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let all = |tags: &[&str]| -> Vec<String> {
        fields
            .iter()
            .filter(|(k, v)| tags.contains(&k.as_str()) && !v.is_empty())
            .map(|(_, v)| v.clone())
            .collect()
    };

    let kind = ris_kind(&get(&["TY"]));
    let ik = kind.item_kind();
    // Chapters and papers keep their book/proceedings title in T2 (or BT); journals in
    // JO/JF/T2. A book has no container, so its T2 is its series (as Zotero writes it).
    let secondary = get(&["T2", "JO", "JF", "BT"]);
    let (container, series) = if ik.has_container {
        (secondary, get(&["T3"]))
    } else {
        (String::new(), {
            let t3 = get(&["T3"]);
            if t3.is_empty() {
                secondary
            } else {
                t3
            }
        })
    };
    let abbreviation = get(&["J2", "JA"]);
    let (container, container_short) = if container.is_empty() && ik.has_container {
        (abbreviation, String::new())
    } else {
        (container, abbreviation)
    };
    let mut work = Work {
        kind: Some(kind),
        title: get(&["TI", "T1"]),
        short_title: get(&["ST"]),
        container,
        container_short,
        series,
        volume: get(&["VL"]),
        issue: get(&["IS", "CP"]),
        publisher: get(&["PB"]),
        place: get(&["CY"]),
        doi: clean_doi(&get(&["DO", "DI"])),
        url: get(&["UR", "L1", "L2"]),
        accessed: ris_date(&get(&["Y2"])),
        language: get(&["LA"]),
        edition: get(&["ET"]),
        volume_total: get(&["NV"]),
        abstract_text: get(&["AB", "N2"]),
        archive: get(&["DB"]),
        archive_location: get(&["AN"]),
        call_number: get(&["CN"]),
        genre: get(&["M3"]),
        tags: all(&["KW"]),
        date: ris_date(&get(&["DA", "PY", "Y1"])),
        ..Work::default()
    };
    // A book's volume in a series is its number in it.
    if !ik.has_container && !work.series.is_empty() && ik.entry_type == "book" {
        work.series_number = std::mem::take(&mut work.volume);
    }
    // M1 is the record's number: a report's, a patent's, a bill's or a case's docket.
    if matches!(
        kind,
        Kind::Report | Kind::Patent | Kind::Case | Kind::Statute | Kind::Bill
    ) {
        work.number = get(&["M1"]);
    }
    if kind == Kind::Statute {
        let section = get(&["SE"]);
        if !section.is_empty() {
            work.record.insert("section".into(), section);
        }
    }
    let catalog = get(&["DP"]);
    if !catalog.is_empty() {
        work.record.insert("library-catalog".into(), catalog);
    }
    let reprint = get(&["RP"]);
    if !reprint.is_empty() {
        work.record.insert("reprint-edition".into(), reprint);
    }

    let (start, end) = (get(&["SP"]), get(&["EP"]));
    work.pages = match (start.as_str(), end.as_str()) {
        ("", "") => String::new(),
        (s, "") => s.to_string(),
        (s, e) => format!("{s}-{e}"),
    };
    // A book's SP is its page count, not a page.
    if !ik.has_container && end.is_empty() && start.chars().all(|c| c.is_ascii_digit()) {
        work.page_total = std::mem::take(&mut work.pages);
    }

    // SN holds an ISBN for books and an ISSN for serials; tell them apart by the check digit.
    let sn = get(&["SN"]);
    if let Some(isbn) = crate::identify::isbn13(&sn) {
        work.isbn = isbn;
    } else if looks_like_issn(&sn) {
        work.issn = sn.trim().to_string();
    }

    for tag in ["AU", "A1"] {
        for name in all(&[tag]) {
            work.creators.push(person(CreatorRole::Author, &name));
        }
    }
    // A2 is a chapter's or paper's book editor, but a book's series editor (Zotero).
    let a2_role = if ik.has_container {
        CreatorRole::Editor
    } else {
        CreatorRole::SeriesEditor
    };
    for name in all(&["A2"]) {
        work.creators.push(person(a2_role, &name));
    }
    for name in all(&["ED"]) {
        work.creators.push(person(CreatorRole::Editor, &name));
    }
    for name in all(&["A3"]) {
        work.creators.push(person(CreatorRole::SeriesEditor, &name));
    }
    for name in all(&["A4", "TA"]) {
        work.creators.push(person(CreatorRole::Translator, &name));
    }

    let mut unmapped: Vec<String> = fields
        .iter()
        .map(|(k, _)| k.clone())
        .filter(|k| !RIS_MAPPED.contains(&k.as_str()))
        .collect();
    unmapped.sort();
    unmapped.dedup();
    work.unmapped = unmapped;
    work
}

/// RIS dates are `YYYY`, `YYYY/MM/DD/other`, `YYYY/MM//` or `YYYY-MM-DD`.
fn ris_date(raw: &str) -> String {
    let parts: Vec<&str> = raw.split(['/', '-']).map(str::trim).collect();
    let number = |i: usize, digits: usize| {
        parts
            .get(i)
            .filter(|p| p.len() <= digits && !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
            .and_then(|p| p.parse::<u32>().ok())
    };
    let Some(year) = parts
        .first()
        .filter(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_digit()))
    else {
        return String::new();
    };
    match (
        number(1, 2).filter(|m| (1..=12).contains(m)),
        number(2, 2).filter(|d| (1..=31).contains(d)),
    ) {
        (Some(m), Some(d)) => format!("{year}-{m:02}-{d:02}"),
        (Some(m), None) => format!("{year}-{m:02}"),
        _ => (*year).to_string(),
    }
}

/// `Cone, James H.` → family/given; a name with no comma is taken as one unit (an organization).
fn person(role: CreatorRole, name: &str) -> Creator {
    match name.split_once(',') {
        Some((family, given)) => Creator::new(role, family.trim(), given.trim()),
        None => Creator::new_single_field(role, name.trim()),
    }
}

fn clean_doi(raw: &str) -> String {
    let d = raw.trim();
    for prefix in [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
        "doi:",
        "DOI:",
    ] {
        if let Some(rest) = d.strip_prefix(prefix) {
            return rest.trim().to_string();
        }
    }
    d.to_string()
}

fn looks_like_issn(s: &str) -> bool {
    let s = s.trim();
    let digits: Vec<char> = s.chars().filter(|c| *c != '-').collect();
    digits.len() == 8
        && digits[..7].iter().all(char::is_ascii_digit)
        && (digits[7].is_ascii_digit() || matches!(digits[7], 'X' | 'x'))
        && s.chars().filter(|c| *c == '-').count() <= 1
}

// --- CSL-JSON -----------------------------------------------------------------------------

/// Parse CSL-JSON (an array of items, a single item, or `{"items": [...]}`) into works.
pub fn parse_csl_json(text: &str) -> Result<Vec<Work>> {
    let root: Json = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| {
        BibError::Import {
            message: format!("that file isn't valid CSL-JSON: {e}"),
        }
    })?;
    let items: Vec<&Json> = match &root {
        Json::Array(a) => a.iter().collect(),
        Json::Object(o) if o.contains_key("items") => o["items"]
            .as_array()
            .map(|a| a.iter().collect())
            .unwrap_or_default(),
        Json::Object(_) => vec![&root],
        _ => Vec::new(),
    };
    let works: Vec<Work> = items
        .into_iter()
        .filter(|i| i.is_object())
        .map(csl_work)
        .collect();
    if works.is_empty() {
        return Err(BibError::Import {
            message: "no references found in that CSL-JSON file".to_string(),
        });
    }
    Ok(works)
}

fn csl_kind(t: &str) -> Kind {
    match t {
        "article-journal" => Kind::Article,
        "article-magazine" => Kind::Magazine,
        "article-newspaper" => Kind::Newspaper,
        // Zotero writes a preprint as CSL's plain `article`.
        "article" => Kind::Preprint,
        "book" | "classic" => Kind::Book,
        "collection" => Kind::Anthology,
        "chapter" => Kind::Chapter,
        "entry-encyclopedia" | "entry-dictionary" | "entry" => Kind::Encyclopedia,
        "paper-conference" => Kind::Conference,
        "thesis" => Kind::Thesis,
        "report" | "standard" => Kind::Report,
        "webpage" => Kind::Web,
        "post-weblog" => Kind::Blog,
        "post" => Kind::Forum,
        "manuscript" => Kind::Manuscript,
        "personal_communication" => Kind::Letter,
        "patent" => Kind::Patent,
        "legal_case" => Kind::Case,
        "legislation" | "regulation" | "treaty" => Kind::Statute,
        "bill" => Kind::Bill,
        "graphic" | "figure" => Kind::Artwork,
        "map" => Kind::Map,
        "software" => Kind::Software,
        "dataset" => Kind::Dataset,
        "speech" => Kind::Presentation,
        "motion_picture" => Kind::Film,
        "broadcast" => Kind::Broadcast,
        "song" => Kind::Audio,
        "interview" => Kind::Interview,
        _ => Kind::Misc,
    }
}

/// Every CSL-JSON variable [`csl_work`] reads; anything else is reported as unmapped.
const CSL_MAPPED: &[&str] = &[
    "id",
    "citation-key",
    "type",
    "title",
    "title-short",
    "shortTitle",
    "container-title",
    "container-title-short",
    "journalAbbreviation",
    "collection-title",
    "collection-number",
    "volume",
    "issue",
    "page",
    "publisher",
    "publisher-place",
    "DOI",
    "URL",
    "accessed",
    "language",
    "edition",
    "ISBN",
    "ISSN",
    "PMID",
    "PMCID",
    "issued",
    "author",
    "editor",
    "translator",
    "collection-editor",
    "director",
    "interviewer",
    "composer",
    "illustrator",
    "compiler",
    "contributor",
    "producer",
    "executive-producer",
    "keyword",
    "abstract",
    "note",
    "archive",
    "archive_location",
    "archive-location",
    "call-number",
    "number",
    "version",
    "authority",
    "genre",
    "medium",
    "number-of-volumes",
    "number-of-pages",
    "chapter-number",
    "dimensions",
    "scale",
    "source",
    "status",
    "event-title",
    "event",
    "event-place",
    "original-date",
    "original-title",
    "original-publisher",
    "original-publisher-place",
];

fn csl_work(item: &Json) -> Work {
    let text = |k: &str| -> String {
        match &item[k] {
            Json::String(s) => s.trim().to_string(),
            Json::Number(n) => n.to_string(),
            _ => String::new(),
        }
    };
    let first = |keys: &[&str]| -> String {
        keys.iter()
            .map(|k| text(k))
            .find(|v| !v.is_empty())
            .unwrap_or_default()
    };

    let kind = csl_kind(&text("type"));
    let ik = kind.item_kind();
    let mut work = Work {
        kind: Some(kind),
        title: text("title"),
        short_title: first(&["title-short", "shortTitle"]),
        container: first(&["container-title", "event-title", "event"]),
        container_short: first(&["container-title-short", "journalAbbreviation"]),
        series: text("collection-title"),
        series_number: text("collection-number"),
        volume: text("volume"),
        issue: text("issue"),
        pages: text("page"),
        publisher: text("publisher"),
        place: first(&["publisher-place", "event-place"]),
        doi: clean_doi(&text("DOI")),
        pmid: text("PMID"),
        pmcid: text("PMCID"),
        url: text("URL"),
        accessed: csl_date(&item["accessed"]),
        language: text("language"),
        edition: text("edition"),
        volume_total: text("number-of-volumes"),
        page_total: text("number-of-pages"),
        chapter: text("chapter-number"),
        genre: text("genre"),
        abstract_text: text("abstract"),
        // Zotero writes its Extra field as CSL `note`.
        extra: text("note"),
        archive: text("archive"),
        archive_location: first(&["archive_location", "archive-location"]),
        call_number: text("call-number"),
        number: text("number"),
        version: text("version"),
        organization: text("authority"),
        original_date: csl_date(&item["original-date"]),
        original_title: text("original-title"),
        original_publisher: text("original-publisher"),
        original_location: text("original-publisher-place"),
        ..Work::default()
    };
    if ik.is_media {
        work.runtime = text("dimensions");
    }
    for (variable, key) in [
        ("medium", "medium"),
        ("scale", "scale"),
        ("source", "library-catalog"),
        ("status", "legal-status"),
    ] {
        let v = text(variable);
        if !v.is_empty() {
            work.record.insert(key.to_string(), v);
        }
    }
    if let Some(isbn) = crate::identify::isbn13(&text("ISBN")) {
        work.isbn = isbn;
    }
    work.issn = text("ISSN");
    if !looks_like_issn(&work.issn) {
        work.issn.clear();
    }
    work.date = csl_date(&item["issued"]);
    work.key = ["citation-key", "id"]
        .iter()
        .map(|k| text(k))
        .find(|k| plausible_key(k));

    let names = |field: &str| -> Vec<(String, String, String)> {
        item[field]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| {
                (
                    p["family"].as_str().unwrap_or("").trim().to_string(),
                    p["given"].as_str().unwrap_or("").trim().to_string(),
                    p["literal"].as_str().unwrap_or("").trim().to_string(),
                )
            })
            .collect()
    };
    for (field, role) in [
        ("author", CreatorRole::Author),
        ("editor", CreatorRole::Editor),
        ("translator", CreatorRole::Translator),
        ("collection-editor", CreatorRole::SeriesEditor),
        ("director", CreatorRole::Director),
        ("composer", CreatorRole::Composer),
        ("illustrator", CreatorRole::Illustrator),
        ("compiler", CreatorRole::Compiler),
        ("contributor", CreatorRole::Collaborator),
        ("producer", CreatorRole::Producer),
        ("executive-producer", CreatorRole::ExecutiveProducer),
    ] {
        for (family, given, literal) in names(field) {
            if !family.is_empty() {
                work.creators.push(Creator::new(role, &family, &given));
            } else if !literal.is_empty() {
                work.creators
                    .push(Creator::new_single_field(role, &literal));
            }
        }
    }
    // An interview's interviewer is written as its genre (`crate::item_kind`).
    if kind == Kind::Interview {
        let interviewer = names("interviewer")
            .into_iter()
            .map(|(family, given, literal)| {
                if family.is_empty() {
                    literal
                } else if given.is_empty() {
                    family
                } else {
                    format!("{given} {family}")
                }
            })
            .collect::<Vec<_>>()
            .join(" and ");
        work.genre = crate::item_kind::genre_for_interviewer(&interviewer);
    }

    // Zotero writes tags as a `keyword` string ("a, b") in some exports.
    work.tags = text("keyword")
        .split([',', ';'])
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();

    work.unmapped = item
        .as_object()
        .map(|o| {
            o.keys()
                .filter(|k| !CSL_MAPPED.contains(&k.as_str()))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    work
}

fn csl_date(issued: &Json) -> String {
    let part = |i: usize| issued["date-parts"][0][i].as_i64().filter(|n| *n > 0);
    match (part(0), part(1), part(2)) {
        (Some(y), Some(m), Some(d)) => format!("{y:04}-{m:02}-{d:02}"),
        (Some(y), Some(m), None) => format!("{y:04}-{m:02}"),
        (Some(y), None, _) => format!("{y:04}"),
        _ => {
            // `raw`/`literal` dates: take a leading four-digit year if there is one.
            let raw = issued["raw"]
                .as_str()
                .or(issued["literal"].as_str())
                .unwrap_or("");
            raw.split(|c: char| !c.is_ascii_digit())
                .find(|p| p.len() == 4)
                .map(str::to_string)
                .unwrap_or_default()
        }
    }
}

/// Whether `id` looks like a citation key worth keeping (`cone1970black`, `Cone:1970`) rather
/// than an opaque identifier or URL (`http://zotero.org/users/1/items/AB12`).
fn plausible_key(id: &str) -> bool {
    let id = id.trim();
    !id.is_empty()
        && id.len() <= 80
        && id.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':' | '.'))
        && !id.contains("..")
}

// --- Writing them into a library ----------------------------------------------------------

impl Library {
    /// Import RIS text. See [`Library::import_works`].
    pub fn import_ris(&self, text: &str, opts: &ImportOptions) -> Result<ImportReport> {
        self.import_works(parse_ris(text)?, opts)
    }

    /// Import CSL-JSON text. See [`Library::import_works`].
    pub fn import_csl_json(&self, text: &str, opts: &ImportOptions) -> Result<ImportReport> {
        self.import_works(parse_csl_json(text)?, opts)
    }

    /// Write `works` into the library and regenerate `library.yml`.
    ///
    /// A work that carries a usable citation key keeps it; the rest get fresh keys. A work whose
    /// DOI or ISBN is already in the library is left alone and reported (as a collision, with
    /// the existing key) — re-importing the same export adds nothing. A kept key that already
    /// exists is skipped too, unless `opts.overwrite`. Tags go into each entry's note.
    pub fn import_works(&self, works: Vec<Work>, opts: &ImportOptions) -> Result<ImportReport> {
        let mut report = ImportReport::default();
        let today = util::today_iso();
        let mut keyless: Vec<(entry::ParsedEntry, Work)> = Vec::new();
        let mut written: Vec<(String, Work)> = Vec::new();

        for work in works {
            let label = if work.title.is_empty() {
                "(untitled)".to_string()
            } else {
                work.title.clone()
            };

            let existing = if !work.doi.is_empty() {
                self.find_entry_by_doi(&work.doi)?
            } else if !work.isbn.is_empty() {
                self.find_entry_by_isbn(&work.isbn)?
            } else {
                None
            };
            if let Some(existing) = existing {
                if !opts.overwrite || work.key.as_deref() != Some(existing.as_str()) {
                    report.skipped_key_collisions.push(existing);
                    continue;
                }
            }

            match work.key.clone() {
                Some(key) => {
                    if self.entry_path(&key).exists() && !opts.overwrite {
                        report.skipped_key_collisions.push(key);
                        continue;
                    }
                    let parsed = entry::parse_single(&work.to_yaml(&key)?, Path::new("<import>"))?;
                    self.write_entry(&parsed.entry)?;
                    report.imported.push(key.clone());
                    if !work.unmapped.is_empty() {
                        report
                            .unmapped_fields
                            .push((key.clone(), work.unmapped.clone()));
                    }
                    written.push((key, work));
                }
                None => {
                    let yaml = work.to_yaml("_")?;
                    let parsed =
                        entry::parse_single(&yaml, Path::new("<import>")).map_err(|_| {
                            BibError::Import {
                                message: format!("could not read the reference \"{label}\""),
                            }
                        })?;
                    keyless.push((parsed, work));
                }
            }
        }

        if !keyless.is_empty() {
            let entries: Vec<_> = keyless.iter().map(|(p, _)| p.entry.clone()).collect();
            let keys = self.add_entries(&entries)?;
            for (key, (_, work)) in keys.into_iter().zip(keyless) {
                report.imported.push(key.clone());
                if !work.unmapped.is_empty() {
                    report
                        .unmapped_fields
                        .push((key.clone(), work.unmapped.clone()));
                }
                written.push((key, work));
            }
        }

        // Tags (and a date-added) go in each entry's note, with the record fields Hayagriva
        // has no place for and, for a kind written like another, its item type.
        for (key, work) in &written {
            let mut record = work.record.clone();
            let kind = work.kind.unwrap_or(Kind::Misc).item_kind();
            if kind.matches == crate::item_kind::Match::Hint {
                record.insert(crate::record::ITEM_TYPE.to_string(), kind.id.to_string());
            }
            if !record.is_empty() {
                let mut merged = self
                    .load_note(key)?
                    .map(|n| n.frontmatter.record)
                    .unwrap_or_default();
                merged.extend(record);
                self.set_record(key, &merged)?;
            }
            if work.tags.is_empty() {
                continue;
            }
            let mut note = self.load_note(key)?.unwrap_or_default();
            for tag in &work.tags {
                if !note.frontmatter.tags.contains(tag) {
                    note.frontmatter.tags.push(tag.clone());
                }
            }
            if note.frontmatter.date_added.is_none() {
                note.frontmatter.date_added = Some(today.clone());
            }
            self.write_note(key, &note)?;
            report.tags_written.push((key.clone(), work.tags.len()));
        }

        self.regenerate_library_yml()?;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIS: &str = "\u{feff}TY  - JOUR\r\nAU  - Cone, James H.\r\nAU  - Roberts, J. Deotis\r\nTI  - Black Theology and Black Power:\r\n      a first look\r\nJO  - Christianity and Crisis\r\nVL  - 30\r\nIS  - 1\r\nSP  - 6\r\nEP  - 13\r\nPY  - 1970///\r\nDA  - 1970/03/15/\r\nDO  - https://doi.org/10.2307/abc\r\nSN  - 0009-5281\r\nKW  - christology\r\nKW  - liberation\r\nN1  - a private note\r\nER  - \r\n\r\nTY  - BOOK\r\nAU  - Berdyaev, Nikolai\r\nA4  - Duddington, Natalie\r\nT1  - The Destiny of Man\r\nPB  - Geoffrey Bles\r\nCY  - London\r\nPY  - 1937\r\nSN  - 978-0-14-044913-6\r\nER  - \r\n";

    #[test]
    fn ris_records_are_read_with_their_fields() {
        let works = parse_ris(RIS).unwrap();
        assert_eq!(works.len(), 2);
        let a = &works[0];
        assert_eq!(a.kind, Some(Kind::Article));
        assert_eq!(a.title, "Black Theology and Black Power: a first look");
        assert_eq!(a.container, "Christianity and Crisis");
        assert_eq!(
            (a.volume.as_str(), a.issue.as_str(), a.pages.as_str()),
            ("30", "1", "6-13")
        );
        assert_eq!(a.date, "1970-03-15");
        assert_eq!(a.doi, "10.2307/abc");
        assert_eq!(a.issn, "0009-5281");
        assert_eq!(a.isbn, "");
        assert_eq!(a.tags, ["christology", "liberation"]);
        assert_eq!(a.creators.len(), 2);
        assert_eq!(a.creators[0].family, "Cone");
        assert_eq!(a.unmapped, ["N1"]);

        let b = &works[1];
        assert_eq!(b.kind, Some(Kind::Book));
        assert_eq!(b.isbn, "9780140449136");
        assert_eq!(
            (b.publisher.as_str(), b.place.as_str()),
            ("Geoffrey Bles", "London")
        );
        assert_eq!(b.date, "1937");
        assert!(b
            .creators
            .iter()
            .any(|c| c.role == CreatorRole::Translator && c.family == "Duddington"));
    }

    #[test]
    fn ris_without_records_is_an_error_and_a_missing_er_still_reads() {
        assert!(parse_ris("hello world").is_err());
        let works = parse_ris("TY  - BOOK\nTI  - No End Tag\n").unwrap();
        assert_eq!(works[0].title, "No End Tag");
    }

    #[test]
    fn ris_dates_in_their_odd_shapes() {
        assert_eq!(ris_date("1970"), "1970");
        assert_eq!(ris_date("1970///"), "1970");
        assert_eq!(ris_date("1970/03//"), "1970-03");
        assert_eq!(ris_date("1970/03/15/spring"), "1970-03-15");
        assert_eq!(ris_date("1970-03-15"), "1970-03-15");
        assert_eq!(ris_date("c. 1970"), "");
        assert_eq!(ris_date("1970/13/40/"), "1970");
    }

    const CSL: &str = r#"[
      {"id":"cone1970black","type":"article-journal","title":"Black Theology and Black Power",
       "author":[{"family":"Cone","given":"James H."}],
       "container-title":"Christianity and Crisis","volume":"30","issue":"1","page":"6-13",
       "issued":{"date-parts":[[1970,3]]},"DOI":"10.2307/abc","ISSN":"0009-5281",
       "keyword":"christology, liberation","abstract":"A first look."},
      {"id":"http://zotero.org/users/1/items/AB12CD34","type":"book","title":"The Destiny of Man",
       "author":[{"family":"Berdyaev","given":"Nikolai"}],"translator":[{"family":"Duddington","given":"Natalie"}],
       "publisher":"Geoffrey Bles","publisher-place":"London","issued":{"date-parts":[[1937]]},
       "ISBN":"0-14-044913-2","citation-key":"berdyaev1937destiny"},
      {"id":"who2020","type":"report","title":"A Report","author":[{"literal":"World Council of Churches"}],
       "issued":{"raw":"Spring 2020"}}
    ]"#;

    #[test]
    fn csl_json_items_are_read_and_better_bibtex_keys_kept() {
        let works = parse_csl_json(CSL).unwrap();
        assert_eq!(works.len(), 3);
        assert_eq!(works[0].key.as_deref(), Some("cone1970black"));
        assert_eq!(works[0].date, "1970-03");
        assert_eq!(works[0].tags, ["christology", "liberation"]);
        assert!(works[0].unmapped.is_empty(), "{:?}", works[0].unmapped);
        assert_eq!(works[0].abstract_text, "A first look.");
        // `citation-key` wins over an opaque Zotero URL id.
        assert_eq!(works[1].key.as_deref(), Some("berdyaev1937destiny"));
        assert_eq!(works[1].isbn, "9780140449136");
        assert_eq!(works[1].creators.len(), 2);
        assert_eq!(works[2].key.as_deref(), Some("who2020"));
        assert_eq!(works[2].date, "2020");
        assert!(works[2].creators[0].single_field);
    }

    #[test]
    fn csl_json_accepts_a_single_item_or_an_items_wrapper_and_rejects_nonsense() {
        assert_eq!(
            parse_csl_json(r#"{"type":"book","title":"T"}"#)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            parse_csl_json(r#"{"items":[{"title":"A"},{"title":"B"}]}"#)
                .unwrap()
                .len(),
            2
        );
        assert!(parse_csl_json("not json").is_err());
        assert!(parse_csl_json("[]").is_err());
    }

    #[test]
    fn only_key_shaped_ids_are_kept_as_keys() {
        for good in ["cone1970black", "Cone:1970", "a-b_c.d"] {
            assert!(plausible_key(good), "{good}");
        }
        for bad in [
            "",
            "1970cone",
            "http://zotero.org/x",
            "a b",
            "a/../b",
            "../x",
        ] {
            assert!(!plausible_key(bad), "{bad}");
        }
    }

    fn read_back(work: &Work) -> entry::EntryFields {
        let yaml = work.to_yaml("k").unwrap();
        entry::read_fields(&entry::parse_single(&yaml, Path::new("x")).unwrap().entry)
    }

    #[test]
    fn zotero_csl_json_fills_the_whole_field_set() {
        let json = r#"[
          {"id":"doe1999book","type":"book","title":"The Book: A Study","title-short":"The Book",
           "author":[{"family":"Doe","given":"Jane"}],
           "collection-title":"Library of Theology","collection-number":"12",
           "collection-editor":[{"family":"Roe","given":"Rick"}],
           "edition":"2","number-of-pages":"412","language":"en","publisher":"Fortress",
           "issued":{"date-parts":[[1999,5,3]]},"original-date":{"date-parts":[[1937]]},
           "abstract":"About it.","note":"Reprinted 2004.","archive":"Some Archive",
           "archive_location":"Box 4","call-number":"BT 75","source":"WorldCat",
           "URL":"https://example.org/","accessed":{"date-parts":[[2026,11,30]]}},
          {"id":"m","type":"article-magazine","title":"The Age of Example",
           "container-title":"Example Weekly","issued":{"date-parts":[[2020,3,4]]}},
          {"id":"c","type":"legal_case","title":"Doe v. Roe","authority":"Supreme Court",
           "container-title":"U.S.","volume":"410","page":"113","issued":{"date-parts":[[1973]]}},
          {"id":"i","type":"interview","title":"On Hope","author":[{"family":"Doe","given":"Jane"}],
           "interviewer":[{"family":"Ayed","given":"Nahlah"}],"container-title":"Ideas",
           "dimensions":"54 min"}
        ]"#;
        let works = parse_csl_json(json).unwrap();
        assert!(works[0].unmapped.is_empty(), "{:?}", works[0].unmapped);
        let f = read_back(&works[0]);
        assert_eq!(
            (f.series.as_str(), f.series_number.as_str()),
            ("Library of Theology", "12")
        );
        assert!(f
            .creators
            .iter()
            .any(|c| c.role == CreatorRole::SeriesEditor && c.family == "Roe"));
        assert_eq!(f.short_title, "The Book");
        assert_eq!((f.edition.as_str(), f.page_total.as_str()), ("2", "412"));
        assert_eq!(f.year, "1999-05-03");
        assert_eq!(f.original_date, "1937");
        assert_eq!(
            (f.abstract_text.as_str(), f.extra.as_str()),
            ("About it.", "Reprinted 2004.")
        );
        assert_eq!(
            (f.archive_location.as_str(), f.call_number.as_str()),
            ("Box 4", "BT 75")
        );
        assert_eq!(f.accessed, "2026-11-30");
        assert_eq!(
            works[0].record.get("library-catalog").map(String::as_str),
            Some("WorldCat")
        );

        assert_eq!(works[1].kind, Some(Kind::Magazine));
        let f = read_back(&works[1]);
        assert_eq!(
            (f.entry_type.as_str(), f.parent_type.as_str()),
            ("article", "newspaper")
        );

        let f = read_back(&works[2]);
        assert_eq!(
            (f.entry_type.as_str(), f.organization.as_str()),
            ("case", "Supreme Court")
        );
        assert_eq!(f.title, "Doe v. Roe");

        let f = read_back(&works[3]);
        assert_eq!(f.genre, "Interview by Nahlah Ayed");
        assert_eq!(f.runtime, "54:00");
    }

    #[test]
    fn zotero_ris_fills_series_and_record_fields() {
        let ris = "TY  - BOOK\nAU  - Doe, Jane\nA2  - Roe, Rick\nTI  - The Book\nT2  - Library of Theology\nVL  - 12\nPB  - Fortress\nPY  - 1999\nSP  - 412\nST  - Book\nDP  - WorldCat\nCN  - BT 75\nLA  - en\nER  - \nTY  - MGZN\nAU  - Doe, Jane\nTI  - The Age of Example\nT2  - Example Weekly\nDA  - 2020/03/04/\nER  - \n";
        let works = parse_ris(ris).unwrap();
        assert!(works[0].unmapped.is_empty(), "{:?}", works[0].unmapped);
        let f = read_back(&works[0]);
        assert_eq!(
            (f.series.as_str(), f.series_number.as_str()),
            ("Library of Theology", "12")
        );
        assert_eq!(f.volume, "");
        assert_eq!(f.page_total, "412");
        assert_eq!(f.short_title, "Book");
        assert_eq!(f.call_number, "BT 75");
        assert!(f
            .creators
            .iter()
            .any(|c| c.role == CreatorRole::SeriesEditor));
        assert_eq!(
            works[0].record.get("library-catalog").map(String::as_str),
            Some("WorldCat")
        );
        assert_eq!(works[1].kind, Some(Kind::Magazine));
        assert_eq!(read_back(&works[1]).container, "Example Weekly");
    }

    #[test]
    fn a_language_hayagriva_cant_read_is_dropped_not_fatal() {
        let work = Work {
            kind: Some(Kind::Book),
            title: "T".into(),
            language: "English; German".into(),
            ..Work::default()
        };
        let f = read_back(&work);
        assert_eq!(f.title, "T");
        assert_eq!(f.language, "");
    }

    #[test]
    fn import_records_the_kind_and_record_fields_in_the_note() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::init(dir.path()).unwrap();
        let json = r#"[{"id":"m2020","type":"article-magazine","title":"The Age",
            "author":[{"family":"Doe","given":"Jane"}],"container-title":"Example Weekly",
            "issued":{"date-parts":[[2020]]},"source":"EBSCO"}]"#;
        lib.import_csl_json(json, &ImportOptions::default())
            .unwrap();
        let note = lib.load_note("m2020").unwrap().unwrap();
        assert_eq!(
            note.frontmatter
                .record
                .get(crate::record::ITEM_TYPE)
                .map(String::as_str),
            Some("magazine-article")
        );
        assert_eq!(
            note.frontmatter
                .record
                .get("library-catalog")
                .map(String::as_str),
            Some("EBSCO")
        );
    }
}
