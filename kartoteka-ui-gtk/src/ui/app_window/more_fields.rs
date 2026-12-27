//! The fuller Zotero/Mendeley field set on the detail pane's citation form
//! (`docs/FIELDS-PLAN.md`): series, edition, short titles, original publication, extra
//! identifiers, archive data, abstract, … Almost every field here is plain Hayagriva (see
//! `fond_bib::entry::EntryFields`); the few Hayagriva has no place for (Rights, Scale, …)
//! are the note's `record:` map (`fond_bib::record`), saved separately.
//!
//! The form stays short by default: each field shows when it already holds a value, when it is
//! one the selected kind of work usually needs (a book's series and edition, a web page's
//! access date), or when "All fields" is on. Nothing with data in it is ever hidden.

use std::collections::BTreeMap;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::Orientation;

use fond_bib::entry::EntryFields;
use fond_bib::item_kind::ItemKind;
use fond_bib::record::{RecordField, RECORD_FIELDS};

/// Which field a row edits — used to read it back and to decide when it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Genre,
    ShortTitle,
    ContainerShort,
    Edition,
    VolumeTotal,
    PageTotal,
    Chapter,
    OriginalDate,
    OriginalTitle,
    OriginalPublisher,
    OriginalLocation,
    Language,
    Issn,
    Pmid,
    Pmcid,
    Arxiv,
    Version,
    Number,
    Accessed,
    Organization,
    Archive,
    ArchiveLocation,
    CallNumber,
    Extra,
}

impl Field {
    fn get(self, f: &EntryFields) -> &str {
        match self {
            Field::Genre => &f.genre,
            Field::ShortTitle => &f.short_title,
            Field::ContainerShort => &f.container_short,
            Field::Edition => &f.edition,
            Field::VolumeTotal => &f.volume_total,
            Field::PageTotal => &f.page_total,
            Field::Chapter => &f.chapter,
            Field::OriginalDate => &f.original_date,
            Field::OriginalTitle => &f.original_title,
            Field::OriginalPublisher => &f.original_publisher,
            Field::OriginalLocation => &f.original_location,
            Field::Language => &f.language,
            Field::Issn => &f.issn,
            Field::Pmid => &f.pmid,
            Field::Pmcid => &f.pmcid,
            Field::Arxiv => &f.arxiv,
            Field::Version => &f.version,
            Field::Number => &f.number,
            Field::Accessed => &f.accessed,
            Field::Organization => &f.organization,
            Field::Archive => &f.archive,
            Field::ArchiveLocation => &f.archive_location,
            Field::CallNumber => &f.call_number,
            Field::Extra => &f.extra,
        }
    }

    fn set(self, f: &mut EntryFields, value: String) {
        *match self {
            Field::Genre => &mut f.genre,
            Field::ShortTitle => &mut f.short_title,
            Field::ContainerShort => &mut f.container_short,
            Field::Edition => &mut f.edition,
            Field::VolumeTotal => &mut f.volume_total,
            Field::PageTotal => &mut f.page_total,
            Field::Chapter => &mut f.chapter,
            Field::OriginalDate => &mut f.original_date,
            Field::OriginalTitle => &mut f.original_title,
            Field::OriginalPublisher => &mut f.original_publisher,
            Field::OriginalLocation => &mut f.original_location,
            Field::Language => &mut f.language,
            Field::Issn => &mut f.issn,
            Field::Pmid => &mut f.pmid,
            Field::Pmcid => &mut f.pmcid,
            Field::Arxiv => &mut f.arxiv,
            Field::Version => &mut f.version,
            Field::Number => &mut f.number,
            Field::Accessed => &mut f.accessed,
            Field::Organization => &mut f.organization,
            Field::Archive => &mut f.archive,
            Field::ArchiveLocation => &mut f.archive_location,
            Field::CallNumber => &mut f.call_number,
            Field::Extra => &mut f.extra,
        } = value;
    }

    /// Caption, placeholder.
    fn text(self) -> (&'static str, &'static str) {
        match self {
            Field::Genre => (
                "Type",
                "Printed after the title: PhD diss., Oil on canvas, Lecture, …",
            ),
            Field::ShortTitle => ("Short title", "As used in notes after the first citation"),
            Field::ContainerShort => ("Journal abbreviation", "e.g. JTS"),
            Field::Edition => ("Edition", "e.g. 2 or Revised"),
            Field::VolumeTotal => ("Number of volumes", ""),
            Field::PageTotal => ("Number of pages", ""),
            Field::Chapter => ("Chapter number", ""),
            Field::OriginalDate => ("Originally published", "Year, e.g. 1937"),
            Field::OriginalTitle => ("Original title", ""),
            Field::OriginalPublisher => ("Original publisher", ""),
            Field::OriginalLocation => ("Original place", "City of the original publication"),
            Field::Language => ("Language", "Code, e.g. en, de, grc"),
            Field::Issn => ("ISSN", ""),
            Field::Pmid => ("PMID", ""),
            Field::Pmcid => ("PMCID", ""),
            Field::Arxiv => ("arXiv ID", ""),
            Field::Version => ("Version", "e.g. 2.1"),
            Field::Number => ("Number", "Report, patent, bill or docket number"),
            Field::Accessed => ("Accessed", "YYYY-MM-DD"),
            Field::Organization => ("Authority / organization", "Issuing body or court"),
            Field::Archive => ("Archive", ""),
            Field::ArchiveLocation => ("Location in archive", "e.g. Box 4, folder 2"),
            Field::CallNumber => ("Call number", ""),
            Field::Extra => ("Extra", "Printed by some styles after the entry"),
        }
    }

    /// Whether this kind of work usually wants the field, so it shows without "All fields".
    fn is_core(self, kind: Option<&ItemKind>) -> bool {
        let id = kind.map(|k| k.id).unwrap_or("");
        match self {
            Field::Genre => matches!(
                id,
                "thesis" | "artwork" | "presentation" | "slides" | "report" | "letter"
            ),
            Field::Edition => matches!(
                id,
                "book" | "anthology" | "book-chapter" | "anthology-piece" | "encyclopedia-entry"
            ),
            Field::Accessed => matches!(
                id,
                "web-page" | "blog-post" | "forum-post" | "software" | "dataset"
            ),
            Field::Number => matches!(
                id,
                "report" | "patent" | "bill" | "statute" | "case" | "report-section"
            ),
            Field::Organization => matches!(id, "patent" | "case" | "bill"),
            Field::Archive | Field::ArchiveLocation => {
                matches!(id, "letter" | "manuscript" | "artwork")
            }
            Field::Arxiv => id == "preprint",
            Field::Version => matches!(id, "software" | "dataset"),
            _ => false,
        }
    }

    /// Whether the field can mean anything for this kind at all ("All fields" still leaves it
    /// out otherwise, unless it already holds a value).
    fn applies(self, kind: Option<&ItemKind>) -> bool {
        match self {
            Field::ContainerShort => kind.map_or(true, |k| k.has_container),
            // An interview's genre is its interviewer, edited in its own row.
            Field::Genre => kind.map_or(true, |k| k.label != "Interview"),
            Field::Version => kind.map_or(true, |k| {
                matches!(k.id, "software" | "dataset" | "preprint" | "misc")
            }),
            _ => true,
        }
    }
}

/// Every field in display order, grouped by the blank lines between sections of the form.
const LAYOUT: &[&[Field]] = &[
    &[Field::Genre, Field::ShortTitle, Field::ContainerShort],
    &[
        Field::Edition,
        Field::VolumeTotal,
        Field::PageTotal,
        Field::Chapter,
    ],
    &[
        Field::OriginalDate,
        Field::OriginalTitle,
        Field::OriginalPublisher,
        Field::OriginalLocation,
    ],
    &[
        Field::Language,
        Field::Issn,
        Field::Pmid,
        Field::Pmcid,
        Field::Arxiv,
        Field::Version,
        Field::Number,
        Field::Accessed,
        Field::Organization,
    ],
    &[
        Field::Archive,
        Field::ArchiveLocation,
        Field::CallNumber,
        Field::Extra,
    ],
];

/// The series row (title + number), shown with the core fields for kinds that sit in series.
#[derive(Clone)]
pub(super) struct SeriesRow {
    pub widget: gtk4::Box,
    title: gtk4::Entry,
    number: gtk4::Entry,
}

/// The extra fields: the series row (placed by the caller near the top of the form) and the
/// rest (placed further down, cell by cell), plus the "Show all fields" toggle.
#[derive(Clone)]
pub(super) struct MoreFields {
    pub series: SeriesRow,
    /// "Show all fields" / "Show fewer fields".
    pub toggle: gtk4::Button,
    rows: Vec<(Field, gtk4::Box, gtk4::Entry)>,
    /// The note's `record:` fields, after the Hayagriva ones.
    record_rows: Vec<(&'static RecordField, gtk4::Box, gtk4::Entry)>,
    abstract_row: gtk4::Box,
    abstract_view: gtk4::TextView,
}

impl MoreFields {
    pub fn new(
        f: &EntryFields,
        record: &BTreeMap<String, String>,
        labeled: impl Fn(&str, &gtk4::Widget) -> gtk4::Box,
    ) -> Self {
        let series_title = gtk4::Entry::builder()
            .text(&f.series)
            .placeholder_text("Series the work belongs to")
            .hexpand(true)
            .build();
        let series_number = gtk4::Entry::builder()
            .text(&f.series_number)
            .has_frame(false)
            .width_chars(4)
            .max_width_chars(6)
            .build();
        let series_box = gtk4::Box::new(Orientation::Horizontal, 8);
        let title_cell = labeled("Series", series_title.upcast_ref());
        title_cell.remove_css_class("fond-field-cell");
        title_cell.set_hexpand(true);
        series_box.append(&title_cell);
        // The number in the series sits on the same line, after a short caption of its own.
        let number_cell = gtk4::Box::new(Orientation::Horizontal, 8);
        let number_caption = gtk4::Label::new(Some("No."));
        number_caption.add_css_class("dim-label");
        number_caption.set_tooltip_text(Some("Number in series"));
        number_cell.append(&number_caption);
        number_cell.append(&series_number);
        series_box.append(&number_cell);

        let mut rows = Vec::new();
        for group in LAYOUT {
            for field in group.iter().copied() {
                let (caption, placeholder) = field.text();
                let entry = gtk4::Entry::builder().text(field.get(f)).build();
                if !placeholder.is_empty() {
                    entry.set_placeholder_text(Some(placeholder));
                }
                let row = labeled(caption, entry.upcast_ref());
                rows.push((field, row, entry));
            }
        }

        let mut record_rows = Vec::new();
        for field in RECORD_FIELDS {
            let entry = gtk4::Entry::builder()
                .text(record.get(field.key).map(String::as_str).unwrap_or(""))
                .build();
            if !field.placeholder.is_empty() {
                entry.set_placeholder_text(Some(field.placeholder));
            }
            entry.set_tooltip_text(Some(
                "Kept in the note for your records — citation styles don't print it",
            ));
            let row = labeled(field.label, entry.upcast_ref());
            record_rows.push((field, row, entry));
        }

        let abstract_view = gtk4::TextView::builder()
            .wrap_mode(gtk4::WrapMode::WordChar)
            .top_margin(6)
            .bottom_margin(6)
            .left_margin(6)
            .right_margin(6)
            .build();
        abstract_view.buffer().set_text(&f.abstract_text);
        let abstract_frame = gtk4::Frame::new(None);
        abstract_frame.set_child(Some(&abstract_view));
        let abstract_row = labeled("Abstract", abstract_frame.upcast_ref());

        let toggle = gtk4::Button::new();
        toggle.add_css_class("flat");
        toggle.set_halign(gtk4::Align::Start);

        MoreFields {
            series: SeriesRow {
                widget: series_box,
                title: series_title,
                number: series_number,
            },
            toggle,
            rows,
            record_rows,
            abstract_row,
            abstract_view,
        }
    }

    /// Every row except the series row, in [`LAYOUT`] order, then the record fields and the
    /// abstract — for the caller to place.
    pub fn cells(&self) -> Vec<gtk4::Box> {
        self.rows
            .iter()
            .map(|(_, row, _)| row.clone())
            .chain(self.record_rows.iter().map(|(_, row, _)| row.clone()))
            .chain(std::iter::once(self.abstract_row.clone()))
            .collect()
    }

    fn abstract_text(&self) -> String {
        let buffer = self.abstract_view.buffer();
        buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .trim()
            .to_string()
    }

    /// Copy every field's current value into `edited` — a value that only differs from
    /// `current` by surrounding space counts as untouched, so tabbing through doesn't rewrite.
    pub fn read_into(&self, current: &EntryFields, edited: &mut EntryFields) {
        let same = |text: String, was: &str| {
            if text.trim() == was.trim() {
                was.to_string()
            } else {
                text.trim().to_string()
            }
        };
        edited.series = same(self.series.title.text().to_string(), &current.series);
        edited.series_number = same(
            self.series.number.text().to_string(),
            &current.series_number,
        );
        for (field, _, entry) in &self.rows {
            field.set(edited, same(entry.text().to_string(), field.get(current)));
        }
        edited.abstract_text = same(self.abstract_text(), &current.abstract_text);
    }

    /// Show `f`'s values after a save changed some of them itself (a new kind's default
    /// genre), so the next save doesn't read the old text back. Leaves alone any row
    /// already showing the value.
    pub fn show_values(&self, f: &EntryFields) {
        for (field, _, entry) in &self.rows {
            if entry.text().trim() != field.get(f).trim() {
                entry.set_text(field.get(f));
            }
        }
    }

    /// `current` (the note's whole `record:` map) with the record fields' values in place —
    /// keys this form doesn't show (`item-type`, a newer version's) are kept.
    pub fn read_record(&self, current: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        let mut record = current.clone();
        for (field, _, entry) in &self.record_rows {
            let value = entry.text().trim().to_string();
            if value.is_empty() {
                record.remove(field.key);
            } else {
                record.insert(field.key.to_string(), value);
            }
        }
        record
    }

    /// Save the record fields on Enter and on leaving one.
    pub fn connect_record_save(&self, save: Rc<dyn Fn()>) {
        for (_, _, entry) in &self.record_rows {
            let s = save.clone();
            entry.connect_activate(move |_| s());
            let s = save.clone();
            let focus = gtk4::EventControllerFocus::new();
            focus.connect_leave(move |_| s());
            entry.add_controller(focus);
        }
    }

    /// Save on Enter and on leaving any field, like the rest of the citation form.
    pub fn connect_save(&self, save: Rc<dyn Fn()>) {
        let entries = [&self.series.title, &self.series.number]
            .into_iter()
            .chain(self.rows.iter().map(|(_, _, e)| e));
        for entry in entries {
            let s = save.clone();
            entry.connect_activate(move |_| s());
            let s = save.clone();
            let focus = gtk4::EventControllerFocus::new();
            focus.connect_leave(move |_| s());
            entry.add_controller(focus);
        }
        let s = save;
        let focus = gtk4::EventControllerFocus::new();
        focus.connect_leave(move |_| s());
        self.abstract_view.add_controller(focus);
    }

    /// Show each field that has a value, that `kind` usually needs, or — with `show_all` —
    /// every field that applies to `kind`. The series row shows only for kinds whose series a
    /// citation style can find (`fond_bib::entry::supports_series`), unless it has a value.
    pub fn update_visibility(&self, kind: Option<&ItemKind>, show_all: bool) {
        let series_ok = kind.map_or(true, |k| {
            fond_bib::entry::supports_series(k.entry_type, k.parent_type)
                && !k.is_media
                && !matches!(k.id, "newspaper-article" | "magazine-article" | "case")
        });
        let series_core = kind.is_some_and(|k| {
            matches!(
                k.id,
                "book" | "anthology" | "book-chapter" | "anthology-piece" | "conference-paper"
            )
        });
        let series_has_value =
            !self.series.title.text().is_empty() || !self.series.number.text().is_empty();
        self.series
            .widget
            .set_visible(series_has_value || (series_ok && (series_core || show_all)));

        for (field, row, entry) in &self.rows {
            let visible = !entry.text().is_empty()
                || (field.applies(kind) && (field.is_core(kind) || show_all));
            row.set_visible(visible);
        }
        let kind_id = kind.map(|k| k.id);
        for (field, row, entry) in &self.record_rows {
            let visible = !entry.text().is_empty()
                || (field.applies(kind_id) && (field.is_core(kind_id) || show_all));
            row.set_visible(visible);
        }
        self.abstract_row
            .set_visible(show_all || !self.abstract_text().is_empty());
        self.toggle.set_label(if show_all {
            "Show fewer fields"
        } else {
            "Show all fields"
        });
        self.toggle.set_tooltip_text(Some(if show_all {
            "Show only the fields this kind of work usually needs, plus any with a value"
        } else {
            "Show every field: series, edition, original publication, identifiers, archive, \
             rights, abstract, …"
        }));
    }
}
