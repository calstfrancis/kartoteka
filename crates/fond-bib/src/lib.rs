//! `fond-bib` — the Hayagriva bibliography model and the on-disk vault layout shared
//! across the Fond suite (Kartoteka, Zerkalo, Skrizhal).
//!
//! The files on disk are authoritative; `library.yml` is derived and regenerated here.
//! This crate's public API exposes no UI-framework types (`docs/ARCHITECTURE.md` §4) and
//! re-exports the Hayagriva types callers need so they need not depend on `hayagriva`
//! directly for common cases.

#[cfg(feature = "acquire")]
pub mod acquire;
pub mod ai;
pub mod annotation;
pub mod attachment_name;
pub mod cite;
pub mod collection;
pub mod creator;
pub mod custom_field;
pub mod entry;
pub mod error;
pub mod extra_note;
pub mod identify;
pub mod import;
pub mod item_kind;
pub mod key;
pub mod library;
pub mod node;
pub mod note;
pub mod project;
pub mod record;
pub mod records;
pub mod relation;
pub mod render;
pub mod util;
pub mod zotero;

pub use ai::AiMetadata;
pub use annotation::{Annotation, AnnotationKind, AnnotationSidecar};
pub use collection::Collection;
pub use creator::{Creator, CreatorRole};
pub use custom_field::{CustomFieldDef, CustomFieldDefs, CustomFieldType};
pub use error::{BibError, Result};
pub use extra_note::{generate_note_id, is_valid_note_id, ExtraNote, ExtraNoteFrontmatter};
pub use identify::{arxiv_base, identify, isbn13, Identified};
pub use import::{ImportOptions, ImportReport};
pub use library::{DeleteReport, FsckReport, Library, RelationReconcile, Target, UsageMap};
pub use node::{Node, NodeFrontmatter, NodeType};
pub use note::{
    split_facet, Attachment, CitePrefs, Note, NoteFrontmatter, PageLabelOverride, Progress,
    ReadStatus, Task,
};
pub use project::Project;
pub use records::{parse_csl_json, parse_ris, Kind, Work};
pub use relation::{Predicate, Relation, TargetKind};
pub use render::{
    resolve_style, style_choices, style_from_csl, suggest_styles, RenderedEntry, StyleChoice,
};

// Re-export the CSL output format and style type so the CLI need not depend on
// `hayagriva` directly.
pub use hayagriva::citationberg::IndependentStyle;
pub use hayagriva::BufWriteFormat;

// Re-export the Hayagriva entry types so downstream crates can name them without a direct
// `hayagriva` dependency.
pub use hayagriva::Entry;
pub use hayagriva::Library as HayagrivaLibrary;
