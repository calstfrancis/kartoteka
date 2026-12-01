//! Record-keeping fields with no home in Hayagriva (`docs/FIELDS-PLAN.md` phase 4): Rights,
//! Library Catalog, a map's Scale, software's System, a patent's Country, … No citation style
//! prints them, and `entries/<key>.yml` stays pure Hayagriva, so they live in the note's
//! frontmatter as a `record:` map, next to tags and custom-field values:
//!
//! ```yaml
//! record:
//!   item-type: magazine-article
//!   rights: CC BY 4.0
//! ```
//!
//! [`ITEM_TYPE`] is also kept here: which of two kinds written the same way the entry is
//! (`item_kind::Match::Hint`).

/// The `record:` key naming the entry's kind (an `item_kind::ItemKind::id`).
pub const ITEM_TYPE: &str = "item-type";

/// One record field the editor offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordField {
    /// The key under `record:`.
    pub key: &'static str,
    pub label: &'static str,
    pub placeholder: &'static str,
    /// Kind ids (`ItemKind::id`) the field means something for; empty for every kind.
    pub kinds: &'static [&'static str],
    /// Kind ids that usually want it, so it shows without "All fields".
    pub core: &'static [&'static str],
}

const fn field(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    kinds: &'static [&'static str],
    core: &'static [&'static str],
) -> RecordField {
    RecordField {
        key,
        label,
        placeholder,
        kinds,
        core,
    }
}

/// Every record field, in display order.
pub const RECORD_FIELDS: &[RecordField] = &[
    field(
        "medium",
        "Medium / format",
        "e.g. Vinyl, DVD, Microfilm",
        &[
            "audio",
            "video",
            "film",
            "interview",
            "podcast-episode",
            "tv-episode",
            "manuscript",
            "letter",
        ],
        &[],
    ),
    field("scale", "Scale", "e.g. 1:50,000", &["map"], &["map"]),
    field(
        "system",
        "System",
        "e.g. Linux, Windows",
        &["software"],
        &["software"],
    ),
    field(
        "programming-language",
        "Programming language",
        "",
        &["software"],
        &[],
    ),
    field(
        "country",
        "Country",
        "",
        &["patent", "statute", "bill", "case"],
        &["patent"],
    ),
    field(
        "legal-status",
        "Legal status",
        "e.g. Granted, Pending, Enacted",
        &["patent", "bill", "statute"],
        &[],
    ),
    field(
        "code",
        "Code",
        "e.g. U.S.C.",
        &["statute", "bill"],
        &["statute"],
    ),
    field(
        "section",
        "Section",
        "e.g. § 1983",
        &["statute", "bill"],
        &["statute"],
    ),
    field("session", "Session", "", &["bill", "statute"], &[]),
    field(
        "legislative-body",
        "Legislative body",
        "",
        &["bill", "statute"],
        &["bill"],
    ),
    field(
        "department",
        "Department",
        "University department",
        &["thesis", "report"],
        &[],
    ),
    field(
        "reprint-edition",
        "Reprint edition",
        "",
        &["book", "anthology"],
        &[],
    ),
    field("rights", "Rights", "Licence or copyright holder", &[], &[]),
    field(
        "library-catalog",
        "Library catalog",
        "Where the record came from, e.g. WorldCat",
        &[],
        &[],
    ),
];

impl RecordField {
    /// Whether the field means anything for the kind with this id (`None`: unknown kind).
    pub fn applies(&self, kind_id: Option<&str>) -> bool {
        self.kinds.is_empty() || kind_id.map_or(true, |id| self.kinds.contains(&id))
    }

    pub fn is_core(&self, kind_id: Option<&str>) -> bool {
        kind_id.is_some_and(|id| self.core.contains(&id))
    }
}

/// Look a record field up by its key.
pub fn by_key(key: &str) -> Option<&'static RecordField> {
    RECORD_FIELDS.iter().find(|f| f.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_id_named_exists() {
        for f in RECORD_FIELDS {
            for id in f.kinds.iter().chain(f.core) {
                assert!(crate::item_kind::by_id(id).is_some(), "{}: {id}", f.key);
            }
            for id in f.core {
                assert!(
                    f.kinds.is_empty() || f.kinds.contains(id),
                    "{}: {id}",
                    f.key
                );
            }
        }
        assert!(
            by_key(ITEM_TYPE).is_none(),
            "item-type is not an editable field"
        );
    }
}
