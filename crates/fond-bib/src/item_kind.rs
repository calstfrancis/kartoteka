//! The kinds of work the GUI offers ("Book", "Podcast episode", "Interview", …) and how each is
//! written as Hayagriva YAML. Most kinds are one Hayagriva `type`, but recorded media need more
//! than that to cite properly, because of how Hayagriva maps entries onto CSL:
//!
//! - An `audio`/`video` entry has **no container** in Hayagriva (`Entry::get_container`), so a
//!   podcast episode typed `audio` with its show as `parent:` renders without the show's name
//!   in every style. A `scene` whose parent is `audio`/`video` is the one shape that carries
//!   the show/series as `container-title` — so episodes are `scene` > `audio` (podcast, radio)
//!   or `scene` > `video` (TV, a web series).
//! - Hayagriva never produces CSL's `interview` type, nor the `interviewer`/`host`/`guest`
//!   name variables (they resolve to nothing in `hayagriva::csl::taxonomy`), and its
//!   `PersonRole::Unknown` can't be written to YAML. So an interview is cited the way Chicago
//!   and MLA phrase it — the person interviewed as author, and **"Interview by NAME"** as the
//!   entry's `genre`, which Chicago, MLA and SBL print right after the title and APA prints as
//!   the bracketed description. [`interviewer_from_genre`]/[`genre_for_interviewer`] keep the
//!   interviewer editable as a name rather than as that phrase.
//! - `genre` also carries the medium label APA expects ("Podcast episode", "Video"), and
//!   `runtime` (CSL `dimensions`) the running time.
//!
//! These shapes were chosen by rendering each candidate through Chicago (notes and
//! author-date), APA, MLA and SBL — see `tests` below for the shapes they settled on.

use crate::entry::EntryFields;

/// One kind of work offered in the type dropdowns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemKind {
    /// Stable identifier, stored as the note's `record: {item-type: …}` for kinds that are
    /// written the same way as another (see [`Match::Hint`]). Never shown.
    pub id: &'static str,
    /// What the dropdown shows.
    pub label: &'static str,
    /// The Hayagriva `type` written for it.
    pub entry_type: &'static str,
    /// The `type` a newly created `parent:` (its journal, book, show, …) gets.
    pub parent_type: &'static str,
    /// The `genre` written for it by default, if any (the medium label citation styles print).
    pub genre: Option<&'static str>,
    /// Whether this kind sits inside another work (journal, book, show), so the editor offers
    /// its container and numbers up front.
    pub has_container: bool,
    /// Recorded audio/video — the editor offers a running time.
    pub is_media: bool,
    /// What the editor calls the container ("Published in", "Reporter", …).
    pub container_label: &'static str,
    /// How an entry is recognised as this kind, beyond its Hayagriva type.
    pub matches: Match,
    /// Other shapes read as this kind: older Kartoteka shapes that cite badly (rewritten into
    /// this kind's shape the next time the entry is edited) and imported ones that cite fine
    /// as they are (left alone).
    pub reads: &'static [Shape],
}

/// How [`kind_of`] tells kinds that share a Hayagriva type apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    /// The kind an entry of this type is unless something more specific matches.
    Type,
    /// The entry's parent has this type.
    Parent(&'static str),
    /// The entry's genre starts with one of these (lowercase).
    Genre(&'static [&'static str]),
    /// Written exactly like another kind, because that's how it cites correctly (a magazine
    /// article and a newspaper article are both `article` in a `newspaper`): known only from
    /// the `item-type` the note records ([`crate::record::ITEM_TYPE`]). Without one, the
    /// entry reads as the other kind — and still cites the same.
    Hint,
}

/// A Hayagriva entry shape: its type, and optionally its parent's type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    pub entry_type: &'static str,
    pub parent_type: Option<&'static str>,
    /// Rewrite into the kind's own shape on the next edit.
    pub reshape: bool,
}

const fn old(entry_type: &'static str, parent_type: Option<&'static str>) -> Shape {
    Shape {
        entry_type,
        parent_type,
        reshape: true,
    }
}

const fn also(entry_type: &'static str, parent_type: Option<&'static str>) -> Shape {
    Shape {
        entry_type,
        parent_type,
        reshape: false,
    }
}

const PUBLISHED_IN: &str = "Published in";

const fn kind(
    id: &'static str,
    label: &'static str,
    entry_type: &'static str,
    parent_type: &'static str,
    has_container: bool,
) -> ItemKind {
    ItemKind {
        id,
        label,
        entry_type,
        parent_type,
        genre: None,
        has_container,
        is_media: false,
        container_label: PUBLISHED_IN,
        matches: Match::Type,
        reads: &[],
    }
}

const fn media(
    id: &'static str,
    label: &'static str,
    entry_type: &'static str,
    parent_type: &'static str,
    genre: Option<&'static str>,
    has_container: bool,
) -> ItemKind {
    ItemKind {
        id,
        label,
        entry_type,
        parent_type,
        genre,
        has_container,
        is_media: true,
        container_label: "Show / series",
        matches: Match::Type,
        reads: &[],
    }
}

impl ItemKind {
    const fn matching(mut self, matches: Match) -> Self {
        self.matches = matches;
        self
    }
    const fn genre(mut self, genre: &'static str) -> Self {
        self.genre = Some(genre);
        self
    }
    const fn container(mut self, label: &'static str) -> Self {
        self.container_label = label;
        self
    }
    const fn reading(mut self, reads: &'static [Shape]) -> Self {
        self.reads = reads;
        self
    }

    /// Whether it sits inside an event (a meeting, a course): the editor's Location is then the
    /// event's place, not a place of publication — see `EntryFields::location`.
    pub fn is_event(&self) -> bool {
        self.parent_type == crate::entry::EVENT_TYPE
    }

    /// Whether `fields` (an entry already read as this kind) is in one of the older shapes
    /// this kind rewrites into its own on the next edit.
    pub fn should_reshape(&self, fields: &EntryFields) -> bool {
        self.reads
            .iter()
            .any(|s| s.reshape && shape_matches(s, fields))
    }
}

fn shape_matches(shape: &Shape, fields: &EntryFields) -> bool {
    shape.entry_type == fields.entry_type
        && shape.parent_type.map_or(true, |p| p == fields.parent_type)
}

/// Every kind offered, in dropdown order. Where kinds share a Hayagriva type, [`kind_of`]
/// tells them apart by [`Match`]. Each shape below was chosen by rendering it through
/// Chicago (notes and author-date), APA, MLA and SBL; where Hayagriva has a closer-sounding
/// type that cites worse (a `conference`, an `entry` in a `reference`), the one that cites
/// right wins.
pub const ITEM_KINDS: &[ItemKind] = &[
    kind("book", "Book", "book", "periodical", false),
    kind("book-chapter", "Book chapter", "chapter", "anthology", true).container("Book"),
    kind(
        "journal-article",
        "Journal article",
        "article",
        "periodical",
        true,
    )
    .container("Journal"),
    // A magazine and a newspaper article cite identically: Hayagriva never produces CSL's
    // `article-magazine`, and an `article` in a `periodical` loses the full date (APA, SBL).
    kind(
        "magazine-article",
        "Magazine article",
        "article",
        "newspaper",
        true,
    )
    .matching(Match::Hint)
    .container("Magazine"),
    // Before 0.27 this was a `newspaper` (the paper itself) in a `periodical`, which cites
    // as a book with no newspaper name.
    kind(
        "newspaper-article",
        "Newspaper article",
        "article",
        "newspaper",
        true,
    )
    .matching(Match::Parent("newspaper"))
    .container("Newspaper")
    .reading(&[old("newspaper", None)]),
    // A paper in published proceedings cites like a chapter: an `article` in `proceedings`
    // (what BibTeX's @inproceedings becomes) prints the proceedings' title twice in Chicago
    // and MLA, and the older `conference` in `proceedings` loses it.
    kind(
        "conference-paper",
        "Conference paper",
        "chapter",
        "anthology",
        true,
    )
    .matching(Match::Hint)
    .container("Proceedings")
    .reading(&[
        old("conference", None),
        also("article", Some("proceedings")),
    ]),
    // Cites like a chapter, which is how Chicago and APA treat signed reference entries;
    // Hayagriva's `entry` in a `reference` (BibTeX's @inreference) loses the work's title.
    kind(
        "encyclopedia-entry",
        "Encyclopedia or dictionary entry",
        "chapter",
        "book",
        true,
    )
    .matching(Match::Hint)
    .container("Encyclopedia or dictionary")
    .reading(&[old("entry", None)]),
    kind("thesis", "Thesis", "thesis", "periodical", false),
    kind("report", "Report", "report", "periodical", false),
    kind(
        "report-section",
        "Report section",
        "chapter",
        "report",
        true,
    )
    .matching(Match::Parent("report"))
    .container("Report"),
    kind("preprint", "Preprint", "article", "repository", false)
        .matching(Match::Genre(&["preprint"]))
        .genre("Preprint"),
    kind(
        "manuscript",
        "Manuscript",
        "manuscript",
        "periodical",
        false,
    ),
    kind("letter", "Letter", "manuscript", "periodical", false)
        .matching(Match::Genre(&["letter"]))
        .genre("Letter"),
    kind("email", "Email", "manuscript", "periodical", false)
        .matching(Match::Genre(&["email", "e-mail"]))
        .genre("Email"),
    // Hayagriva has no sermon type; "manuscript" (an unpublished written text) is the closest
    // fit, and "Sermon" prints as its description.
    kind("sermon", "Sermon", "manuscript", "periodical", false)
        .matching(Match::Genre(&["sermon"]))
        .genre("Sermon"),
    // A talk at a conference: CSL's `speech` isn't something Hayagriva produces, but a `misc`
    // in a `conference` prints the meeting's name and place as the event.
    kind("presentation", "Presentation", "misc", "conference", true)
        .matching(Match::Parent("conference"))
        .genre("Paper presentation")
        .container("Meeting or event"),
    // Lecture or presentation slides (a PowerPoint, Keynote or PDF deck): the same shape as a
    // presentation, so the course prints as the event and the institution and city as its
    // place — Chicago's "Lecture slides. HIST 210, Example University, Toronto, March 4,
    // 2026." The genre names the format and tells it apart (see `kind_of`).
    kind("slides", "Slides", "misc", "conference", true)
        .matching(Match::Genre(&[
            "lecture slides",
            "slides",
            "slide deck",
            "powerpoint",
            "presentation slides",
            "google slides",
        ]))
        .genre("Lecture slides")
        .container("Course or event"),
    // A `web` page in a `web` site: in a `periodical` (before 0.27) the site's name is lost.
    kind("web-page", "Web page", "web", "web", true)
        .container("Website")
        .reading(&[old("web", Some("periodical"))]),
    // An `article` in a `blog`: a `blog` in a `periodical` (before 0.27) loses the blog's
    // name, and a `post` in a `blog` is missing from Chicago's bibliography.
    kind("blog-post", "Blog post", "article", "blog", true)
        .matching(Match::Parent("blog"))
        .container("Blog")
        .reading(&[old("blog", None)]),
    kind("forum-post", "Forum post", "post", "thread", true).container("Forum or thread"),
    media(
        "podcast-episode",
        "Podcast episode",
        "scene",
        "audio",
        Some("Podcast episode"),
        true,
    ),
    // Default parent `audio`; an interview already inside a video series keeps its `video`
    // parent (see `retype`).
    media(
        "interview",
        "Interview",
        "scene",
        "audio",
        Some(INTERVIEW),
        true,
    ),
    media(
        "tv-episode",
        "TV or video episode",
        "scene",
        "video",
        None,
        true,
    ),
    media("video", "Video", "video", "video", Some("Video"), false),
    media("film", "Film", "video", "video", Some("Film"), false).matching(Match::Genre(&[
        "film",
        "motion picture",
        "movie",
    ])),
    media("audio", "Audio recording", "audio", "audio", None, false),
    kind("artwork", "Artwork", "artwork", "periodical", false),
    kind("map", "Map", "artwork", "periodical", false)
        .matching(Match::Genre(&["map"]))
        .genre("Map"),
    kind("software", "Software", "repository", "periodical", false),
    kind("dataset", "Dataset", "repository", "periodical", false)
        .matching(Match::Genre(&["data set", "dataset"]))
        .genre("Data set"),
    kind("patent", "Patent", "patent", "periodical", false),
    // The reporter as a `book` parent: with volume and first page, Chicago and APA cite
    // "Doe v. Roe, 410 U.S. 113 (Supreme Court 1973)". Hayagriva title-cases " v. " to
    // " V. " unless it's written `{v.}`, which `entry::apply_fields_to_yaml` does for cases.
    kind("case", "Legal case", "case", "book", true).container("Reporter"),
    // Hayagriva cites `legislation` with a publisher as a statute and without one as a bill.
    kind("statute", "Statute", "legislation", "periodical", false),
    kind("bill", "Bill", "legislation", "periodical", false).matching(Match::Hint),
    // An anthology's own `anthology` parent is its series (Hayagriva's `get_collection`), so
    // it has no "Published in" — see `entry::series_host_is_entry`.
    kind("anthology", "Anthology", "anthology", "anthology", false),
    // Hayagriva's `anthos` — a poem, story or essay printed in an anthology.
    kind(
        "anthology-piece",
        "Anthology piece",
        "anthos",
        "anthology",
        true,
    )
    .container("Anthology"),
    kind(
        "periodical",
        "Periodical",
        "periodical",
        "periodical",
        false,
    ),
    kind("misc", "Miscellaneous", "misc", "periodical", false),
];

/// The genre an interview with no interviewer named carries.
const INTERVIEW: &str = "Interview";

/// Look a kind up by its label.
pub fn by_label(label: &str) -> Option<&'static ItemKind> {
    ITEM_KINDS.iter().find(|k| k.label == label)
}

/// Look a kind up by its [`ItemKind::id`].
pub fn by_id(id: &str) -> Option<&'static ItemKind> {
    ITEM_KINDS.iter().find(|k| k.id == id)
}

/// Index into [`ITEM_KINDS`] of the kind an entry with these fields is, or `None` for a
/// Hayagriva type no kind covers (the caller keeps it as-is rather than retyping it).
pub fn kind_of(fields: &EntryFields) -> Option<usize> {
    kind_of_hinted(fields, None)
}

/// [`kind_of`], given the `item-type` the entry's note records, which settles kinds written
/// the same way ([`Match::Hint`]). A hint that doesn't fit the entry's shape is ignored.
pub fn kind_of_hinted(fields: &EntryFields, hint: Option<&str>) -> Option<usize> {
    let ty = fields.entry_type.as_str();
    let position = |pred: &dyn Fn(&ItemKind) -> bool| ITEM_KINDS.iter().position(pred);
    if let Some(i) = hint.and_then(|h| position(&|k| k.id == h)) {
        let k = &ITEM_KINDS[i];
        if k.entry_type == ty || k.reads.iter().any(|s| shape_matches(s, fields)) {
            return Some(i);
        }
    }
    if ty == "scene" {
        let label = if interviewer_from_genre(&fields.genre).is_some() {
            "Interview"
        } else if fields.parent_type == "video" {
            "TV or video episode"
        } else {
            "Podcast episode"
        };
        return position(&|k| k.label == label);
    }
    let genre = fields.genre.trim().to_lowercase();
    let genre_matches = |k: &ItemKind| matches!(k.matches, Match::Genre(gs) if gs.iter().any(|g| genre.starts_with(g)));
    // A genre settles kinds that share a parent too (slides and a presentation are both a
    // `misc` in a `conference`), so it's tried before the parent alone.
    position(&|k| k.entry_type == ty && k.parent_type == fields.parent_type && genre_matches(k))
        .or_else(|| {
            position(&|k| {
                k.entry_type == ty
                    && matches!(k.matches, Match::Parent(p) if p == fields.parent_type)
            })
        })
        .or_else(|| {
            position(&|k| {
                k.reads
                    .iter()
                    .any(|s| s.parent_type.is_some() && shape_matches(s, fields))
            })
        })
        .or_else(|| position(&|k| k.entry_type == ty && genre_matches(k)))
        .or_else(|| position(&|k| k.entry_type == ty && k.matches == Match::Type))
        .or_else(|| position(&|k| k.reads.iter().any(|s| shape_matches(s, fields))))
}

/// Re-type `fields` as `to`: its Hayagriva type, its parent's type, and its genre — but a
/// genre the person wrote themselves (not the previous kind's default, nor an interview line
/// the new kind doesn't want) is kept.
pub fn retype(fields: &mut EntryFields, to: &ItemKind) {
    let from_genre_is_default = fields.genre.is_empty()
        || ITEM_KINDS
            .iter()
            .any(|k| k.genre == Some(fields.genre.as_str()))
        || interviewer_from_genre(&fields.genre).is_some();
    fields.entry_type = to.entry_type.to_string();
    let keep_media_parent =
        to.label == "Interview" && matches!(fields.parent_type.as_str(), "audio" | "video");
    if !keep_media_parent {
        fields.parent_type = to.parent_type.to_string();
    }
    if from_genre_is_default {
        let keeps_interviewer =
            to.label == "Interview" && interviewer_from_genre(&fields.genre).is_some();
        if !keeps_interviewer {
            fields.genre = to.genre.unwrap_or_default().to_string();
        }
    }
}

/// The interviewer named by an interview's genre — `Some("")` for a bare "Interview", `None`
/// when the genre isn't an interview line at all.
pub fn interviewer_from_genre(genre: &str) -> Option<String> {
    let g = genre.trim();
    let lower = g.to_lowercase();
    if lower == "interview" {
        return Some(String::new());
    }
    lower
        .strip_prefix("interview by ")
        .map(|_| g["interview by ".len()..].trim().to_string())
}

/// The genre that names `interviewer`: "Interview by NAME", or plain "Interview".
pub fn genre_for_interviewer(interviewer: &str) -> String {
    let name = interviewer.trim();
    if name.is_empty() {
        INTERVIEW.to_string()
    } else {
        format!("Interview by {name}")
    }
}

/// Slides' genre split into the format and the week or class it's for: "Lecture slides, week 8"
/// → `("Lecture slides", "8")`, "Lecture slides, class 12" → `("Lecture slides", "class 12")`.
/// The week is written into the genre because that's the one place every style prints it
/// ("Lecture slides, week 8. HIST 210, …" in Chicago, "[Lecture slides, week 8]" in APA, and
/// SBL too); no number field prints cleanly for a `misc`. No week → `(genre, "")`.
pub fn slides_week(genre: &str) -> (&str, String) {
    let genre = genre.trim();
    let Some((format, rest)) = genre.split_once(", ") else {
        return (genre, String::new());
    };
    let rest = rest.trim();
    let week = match rest.get(..5) {
        Some(w) if w.eq_ignore_ascii_case("week ") => rest[5..].trim(),
        _ => rest,
    };
    (format.trim(), week.to_string())
}

/// The genre for slides in `format` ("Lecture slides") for `week`, as typed: a bare number
/// is a week ("8" → "Lecture slides, week 8"); anything else is kept, starting lowercase
/// since it follows a comma ("Class 12" → "Lecture slides, class 12"; "HIST" stays).
pub fn genre_with_week(format: &str, week: &str) -> String {
    let format = format.trim();
    let week = week.trim();
    if week.is_empty() {
        return format.to_string();
    }
    let is_number = week
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '-' | '–' | '/' | ' '));
    let week = if is_number {
        format!("week {week}")
    } else {
        let first_word = week.split_whitespace().next().unwrap_or("");
        let capitalized =
            first_word.chars().skip(1).all(|c| !c.is_uppercase()) && first_word.len() > 1;
        if capitalized {
            let mut chars = week.chars();
            let first = chars
                .next()
                .map(|c| c.to_lowercase().to_string())
                .unwrap_or_default();
            format!("{first}{}", chars.as_str())
        } else {
            week.to_string()
        }
    };
    if format.is_empty() {
        week
    } else {
        format!("{format}, {week}")
    }
}

/// Normalize a typed or scraped running time into the `[[hh:]mm:]ss` form Hayagriva's
/// `runtime` field parses (`54:00`, `01:02:03`) (anything else fails the entry's parse). Accepts `54:00`,
/// `1:02:03`, ISO 8601 (`PT54M`, `PT1H2M3S`), plain seconds (`3240`), and spelled-out units
/// (`54 min`, `1h 2m`, `1 hr 30 mins`). `None` when it can't be read.
pub fn normalize_runtime(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let seconds = if s.contains(':') {
        let parts: Vec<u64> = s
            .split(':')
            .map(|p| p.trim().parse::<u64>().ok())
            .collect::<Option<_>>()?;
        if parts.len() > 3 {
            return None;
        }
        parts.iter().fold(0, |acc, p| acc * 60 + p)
    } else if let Ok(n) = s.parse::<u64>() {
        n
    } else {
        unit_seconds(
            s.strip_prefix("PT")
                .or_else(|| s.strip_prefix("pt"))
                .unwrap_or(s),
        )?
    };
    if seconds == 0 {
        return None;
    }
    Some(format_seconds(seconds))
}

/// `1h 2m 3s`, `54 min`, `1H2M3S` → seconds.
fn unit_seconds(s: &str) -> Option<u64> {
    let mut total = 0;
    let mut number = String::new();
    let mut unit = String::new();
    let mut found = false;
    let mut flush = |number: &mut String, unit: &mut String| -> Option<()> {
        if number.is_empty() {
            return if unit.is_empty() { Some(()) } else { None };
        }
        let n: u64 = number.parse().ok()?;
        let u = unit.to_lowercase();
        let factor = match u.as_str() {
            "h" | "hr" | "hrs" | "hour" | "hours" => 3600,
            "m" | "min" | "mins" | "minute" | "minutes" => 60,
            "s" | "sec" | "secs" | "second" | "seconds" => 1,
            _ => return None,
        };
        total += n * factor;
        found = true;
        number.clear();
        unit.clear();
        Some(())
    };
    for c in s.chars() {
        if c.is_ascii_digit() {
            if !unit.is_empty() {
                flush(&mut number, &mut unit)?;
            }
            number.push(c);
        } else if c.is_alphabetic() {
            unit.push(c);
        } else if c.is_whitespace() || c == ',' {
            if !unit.is_empty() {
                flush(&mut number, &mut unit)?;
            }
        } else {
            return None;
        }
    }
    flush(&mut number, &mut unit)?;
    found.then_some(total)
}

/// Seconds as `mm:ss` / `hh:mm:ss` (Hayagriva's duration parser wants two digits a part).
pub fn format_seconds(total: u64) -> String {
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(ty: &str, parent: &str, genre: &str) -> EntryFields {
        EntryFields {
            entry_type: ty.into(),
            parent_type: parent.into(),
            genre: genre.into(),
            ..Default::default()
        }
    }

    fn label_of(f: &EntryFields) -> &'static str {
        ITEM_KINDS[kind_of(f).unwrap()].label
    }

    #[test]
    fn media_kinds_are_told_apart() {
        assert_eq!(
            label_of(&fields("scene", "audio", "Podcast episode")),
            "Podcast episode"
        );
        assert_eq!(label_of(&fields("scene", "audio", "")), "Podcast episode");
        assert_eq!(
            label_of(&fields("scene", "audio", "Interview by Nahlah Ayed")),
            "Interview"
        );
        assert_eq!(
            label_of(&fields("scene", "video", "Interview")),
            "Interview"
        );
        assert_eq!(
            label_of(&fields("scene", "video", "")),
            "TV or video episode"
        );
        assert_eq!(label_of(&fields("video", "", "Video")), "Video");
        assert_eq!(label_of(&fields("audio", "", "")), "Audio recording");
        assert_eq!(label_of(&fields("book", "", "")), "Book");
        // Two kinds share `manuscript`; the first listed wins, as before.
        assert_eq!(label_of(&fields("manuscript", "", "")), "Manuscript");
        assert_eq!(label_of(&fields("patent", "", "")), "Patent");
        assert_eq!(kind_of(&fields("exhibition", "", "")), None);
    }

    #[test]
    fn kinds_sharing_a_type_are_told_apart() {
        assert_eq!(
            label_of(&fields("article", "periodical", "")),
            "Journal article"
        );
        assert_eq!(label_of(&fields("article", "", "")), "Journal article");
        assert_eq!(
            label_of(&fields("article", "newspaper", "")),
            "Newspaper article"
        );
        assert_eq!(label_of(&fields("article", "blog", "")), "Blog post");
        assert_eq!(label_of(&fields("article", "", "Preprint")), "Preprint");
        assert_eq!(
            label_of(&fields("article", "proceedings", "")),
            "Conference paper"
        );
        assert_eq!(
            label_of(&fields("chapter", "anthology", "")),
            "Book chapter"
        );
        assert_eq!(label_of(&fields("chapter", "book", "")), "Book chapter");
        assert_eq!(label_of(&fields("chapter", "report", "")), "Report section");
        assert_eq!(label_of(&fields("manuscript", "", "Letter")), "Letter");
        assert_eq!(
            label_of(&fields("manuscript", "", "Letter to Rick Roe")),
            "Letter"
        );
        assert_eq!(label_of(&fields("manuscript", "", "Sermon")), "Sermon");
        assert_eq!(label_of(&fields("manuscript", "", "")), "Manuscript");
        assert_eq!(
            label_of(&fields("misc", "conference", "Lecture")),
            "Presentation"
        );
        assert_eq!(
            label_of(&fields("misc", "conference", "Lecture slides")),
            "Slides"
        );
        assert_eq!(
            label_of(&fields("misc", "conference", "PowerPoint presentation")),
            "Slides"
        );
        assert_eq!(label_of(&fields("misc", "", "Slides")), "Slides");
        assert_eq!(
            label_of(&fields("misc", "conference", "Keynote address")),
            "Presentation"
        );
        assert_eq!(label_of(&fields("misc", "", "")), "Miscellaneous");
        assert_eq!(label_of(&fields("artwork", "", "Map")), "Map");
        assert_eq!(label_of(&fields("artwork", "", "Oil on canvas")), "Artwork");
        assert_eq!(label_of(&fields("repository", "", "Data set")), "Dataset");
        assert_eq!(label_of(&fields("repository", "", "")), "Software");
        assert_eq!(label_of(&fields("video", "", "Film")), "Film");
        assert_eq!(label_of(&fields("legislation", "", "")), "Statute");
        assert_eq!(label_of(&fields("case", "book", "")), "Legal case");
        assert_eq!(label_of(&fields("post", "thread", "")), "Forum post");
    }

    #[test]
    fn a_recorded_item_type_settles_kinds_written_the_same_way() {
        let hinted =
            |f: &EntryFields, h: &str| ITEM_KINDS[kind_of_hinted(f, Some(h)).unwrap()].label;
        let news = fields("article", "newspaper", "");
        assert_eq!(hinted(&news, "magazine-article"), "Magazine article");
        let chapter = fields("chapter", "book", "");
        assert_eq!(
            hinted(&chapter, "encyclopedia-entry"),
            "Encyclopedia or dictionary entry"
        );
        assert_eq!(hinted(&chapter, "conference-paper"), "Conference paper");
        assert_eq!(hinted(&fields("legislation", "", ""), "bill"), "Bill");
        // A hint that doesn't fit the entry is ignored.
        assert_eq!(hinted(&fields("book", "", ""), "magazine-article"), "Book");
        // Every hint-only kind shares its shape with a kind found without one.
        for k in ITEM_KINDS.iter().filter(|k| k.matches == Match::Hint) {
            let f = fields(k.entry_type, k.parent_type, k.genre.unwrap_or_default());
            assert_ne!(label_of(&f), k.label, "{} needs its hint", k.label);
            assert_eq!(hinted(&f, k.id), k.label);
        }
    }

    #[test]
    fn every_kind_reads_back_as_itself() {
        for k in ITEM_KINDS {
            let f = fields(k.entry_type, k.parent_type, k.genre.unwrap_or_default());
            let i = kind_of_hinted(&f, Some(k.id)).unwrap();
            assert_eq!(ITEM_KINDS[i].label, k.label);
        }
        let ids: std::collections::HashSet<_> = ITEM_KINDS.iter().map(|k| k.id).collect();
        assert_eq!(ids.len(), ITEM_KINDS.len(), "duplicate kind id");
    }

    #[test]
    fn older_shapes_are_read_and_marked_for_reshaping() {
        let old_news = fields("newspaper", "periodical", "");
        let k = &ITEM_KINDS[kind_of(&old_news).unwrap()];
        assert_eq!(k.label, "Newspaper article");
        assert!(k.should_reshape(&old_news));
        let old_web = fields("web", "periodical", "");
        let k = &ITEM_KINDS[kind_of(&old_web).unwrap()];
        assert_eq!(k.label, "Web page");
        assert!(k.should_reshape(&old_web));
        assert!(!k.should_reshape(&fields("web", "web", "")));
        let k = &ITEM_KINDS[kind_of(&fields("blog", "periodical", "")).unwrap()];
        assert_eq!(k.label, "Blog post");
        let k = &ITEM_KINDS[kind_of(&fields("conference", "proceedings", "")).unwrap()];
        assert_eq!(k.label, "Conference paper");
        let k = &ITEM_KINDS[kind_of(&fields("entry", "reference", "")).unwrap()];
        assert_eq!(k.label, "Encyclopedia or dictionary entry");
        // BibTeX's @inproceedings shape is read, not rewritten.
        let inproc = fields("article", "proceedings", "");
        assert!(!ITEM_KINDS[kind_of(&inproc).unwrap()].should_reshape(&inproc));
    }

    #[test]
    fn retype_sets_parent_and_genre_but_keeps_a_custom_genre() {
        let mut f = fields("web", "periodical", "");
        retype(&mut f, by_label("Podcast episode").unwrap());
        assert_eq!(
            (f.entry_type.as_str(), f.parent_type.as_str()),
            ("scene", "audio")
        );
        assert_eq!(f.genre, "Podcast episode");

        retype(&mut f, by_label("Interview").unwrap());
        assert_eq!(f.genre, "Interview");
        f.genre = genre_for_interviewer("Nahlah Ayed");

        // Back to a podcast episode: the interview line goes.
        retype(&mut f, by_label("Podcast episode").unwrap());
        assert_eq!(f.genre, "Podcast episode");

        // An interview inside a video series stays in it.
        let mut f = fields("scene", "video", "");
        retype(&mut f, by_label("Interview").unwrap());
        assert_eq!(f.parent_type, "video");

        // A genre the person typed survives a change of kind.
        let mut f = fields("video", "", "Lecture recording");
        retype(&mut f, by_label("Audio recording").unwrap());
        assert_eq!(f.genre, "Lecture recording");
    }

    #[test]
    fn slides_week_round_trips_through_genre() {
        assert_eq!(
            genre_with_week("Lecture slides", "8"),
            "Lecture slides, week 8"
        );
        assert_eq!(
            genre_with_week("Lecture slides", " 8–9 "),
            "Lecture slides, week 8–9"
        );
        assert_eq!(
            genre_with_week("PowerPoint slides", "Class 12"),
            "PowerPoint slides, class 12"
        );
        assert_eq!(
            genre_with_week("Lecture slides", "HIST lab"),
            "Lecture slides, HIST lab"
        );
        assert_eq!(genre_with_week("Lecture slides", ""), "Lecture slides");
        assert_eq!(
            slides_week("Lecture slides, week 8"),
            ("Lecture slides", "8".to_string())
        );
        assert_eq!(
            slides_week("Lecture slides, Week 8"),
            ("Lecture slides", "8".to_string())
        );
        assert_eq!(
            slides_week("Lecture slides, class 12"),
            ("Lecture slides", "class 12".to_string())
        );
        assert_eq!(
            slides_week("Lecture slides"),
            ("Lecture slides", String::new())
        );
        for week in ["8", "class 12", "unit 3: Reform"] {
            let genre = genre_with_week("Lecture slides", week);
            let (format, back) = slides_week(&genre);
            assert_eq!((format, back.as_str()), ("Lecture slides", week));
        }
        // A week doesn't change the kind.
        let f = fields("misc", "conference", "Lecture slides, week 8");
        assert_eq!(label_of(&f), "Slides");
    }

    #[test]
    fn interviewer_round_trips_through_genre() {
        assert_eq!(
            interviewer_from_genre("Interview by Nahlah Ayed").as_deref(),
            Some("Nahlah Ayed")
        );
        assert_eq!(interviewer_from_genre("interview").as_deref(), Some(""));
        assert_eq!(interviewer_from_genre("Podcast episode"), None);
        assert_eq!(
            genre_for_interviewer(" Nahlah Ayed "),
            "Interview by Nahlah Ayed"
        );
        assert_eq!(genre_for_interviewer(""), "Interview");
    }

    #[test]
    fn runtimes_normalize_to_what_hayagriva_parses() {
        for (input, want) in [
            ("54:00", "54:00"),
            ("3240", "54:00"),
            ("PT54M", "54:00"),
            ("PT1H2M3S", "01:02:03"),
            ("PT0M19S", "00:19"),
            ("1h 2m", "01:02:00"),
            ("54 min", "54:00"),
            ("1 hr 30 mins", "01:30:00"),
            ("90:00", "01:30:00"),
        ] {
            let got = normalize_runtime(input).unwrap_or_else(|| panic!("{input}"));
            assert_eq!(got, want, "{input}");
            assert!(
                got.parse::<hayagriva::types::Duration>().is_ok(),
                "{got} must parse as a Hayagriva duration"
            );
        }
        for bad in ["", "soon", "1:2:3:4", "0", "5 parsecs"] {
            assert_eq!(normalize_runtime(bad), None, "{bad}");
        }
    }
}
