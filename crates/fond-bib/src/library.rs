//! The on-disk library layout: the authoritative source of truth. Everything here reads
//! and writes plain files under a library root (see `docs/DATA-MODEL.md`). Derived state
//! (`library.yml` aside, which is regenerated here) is not this module's concern.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use hayagriva::Library as HLibrary;

use crate::ai::AiMetadata;
use crate::annotation::AnnotationSidecar;
use crate::collection::Collection;
use crate::custom_field::CustomFieldDefs;
use crate::entry::{self, ParsedEntry};
use crate::error::{BibError, Result};
use crate::extra_note::{generate_note_id, is_valid_note_id, ExtraNote};
use crate::key;
use crate::node::Node;
use crate::note::Attachment;
use crate::note::Note;
use crate::project::{self, Project};
use crate::relation::{Predicate, Relation};

pub const ENTRIES_DIR: &str = "entries";
pub const NOTES_DIR: &str = "notes";
/// Standalone (item-less) notes — `docs/NOTES-SPEC.md` Tier 1. Child notes live under
/// `NOTES_DIR/<key>/` instead, alongside that entry's primary `NOTES_DIR/<key>.md`.
pub const STANDALONE_NOTES_DIR: &str = "standalone-notes";
pub const ANNOTS_DIR: &str = "annots";
pub const COLLECTIONS_DIR: &str = "collections";
pub const AI_DIR: &str = "ai";
pub const PROJECTS_DIR: &str = "projects";
pub const NODES_DIR: &str = "nodes";
pub const ATTACHMENTS_DIR: &str = "attachments";
pub const DERIVED_DIR: &str = ".kartoteka";
pub const LIBRARY_YML: &str = "library.yml";
pub const CUSTOM_FIELDS_YML: &str = "custom-fields.yml";

const GITIGNORE_BODY: &str = "attachments/\n.kartoteka/\n";

/// A handle to a library rooted at a directory. Cheap to clone; holds only the root path.
#[derive(Debug, Clone)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// Open an existing library. The root must exist and be a directory; individual
    /// subdirectories are tolerated as absent (an empty library is valid).
    pub fn open(root: impl Into<PathBuf>) -> Result<Library> {
        let root = root.into();
        if !root.is_dir() {
            return Err(BibError::Layout {
                path: root,
                message: "library root does not exist or is not a directory".into(),
            });
        }
        Ok(Library { root })
    }

    /// Create the layout at `root` (making the root if needed): the subdirectories and a
    /// `.gitignore` excluding `attachments/` and `.kartoteka/`. Idempotent.
    pub fn init(root: impl Into<PathBuf>) -> Result<Library> {
        let root = root.into();
        for dir in [
            ENTRIES_DIR,
            NOTES_DIR,
            ANNOTS_DIR,
            COLLECTIONS_DIR,
            AI_DIR,
            PROJECTS_DIR,
            NODES_DIR,
            STANDALONE_NOTES_DIR,
        ] {
            let path = root.join(dir);
            fs::create_dir_all(&path).map_err(|e| BibError::io(&path, e))?;
        }
        let gitignore = root.join(".gitignore");
        if !gitignore.exists() {
            crate::util::write_atomic(&gitignore, GITIGNORE_BODY)
                .map_err(|e| BibError::io(&gitignore, e))?;
        }
        Library::open(root)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn entry_path(&self, key: &str) -> PathBuf {
        self.root.join(ENTRIES_DIR).join(format!("{key}.yml"))
    }

    pub fn note_path(&self, key: &str) -> PathBuf {
        self.root.join(NOTES_DIR).join(format!("{key}.md"))
    }

    /// The directory holding `key`'s child notes (`docs/NOTES-SPEC.md` Tier 1). May not
    /// exist — an entry with no child notes has no directory here at all.
    pub fn child_note_dir(&self, key: &str) -> PathBuf {
        self.root.join(NOTES_DIR).join(key)
    }

    pub fn child_note_path(&self, key: &str, note_id: &str) -> PathBuf {
        self.child_note_dir(key).join(format!("{note_id}.md"))
    }

    pub fn standalone_note_path(&self, note_id: &str) -> PathBuf {
        self.root
            .join(STANDALONE_NOTES_DIR)
            .join(format!("{note_id}.md"))
    }

    pub fn collection_path(&self, slug: &str) -> PathBuf {
        self.root.join(COLLECTIONS_DIR).join(format!("{slug}.yml"))
    }

    pub fn annot_path(&self, key: &str) -> PathBuf {
        self.root.join(ANNOTS_DIR).join(format!("{key}.json"))
    }

    pub fn ai_path(&self, key: &str) -> PathBuf {
        self.root.join(AI_DIR).join(format!("{key}.yml"))
    }

    pub fn node_path(&self, slug: &str) -> PathBuf {
        self.root.join(NODES_DIR).join(format!("{slug}.md"))
    }

    pub fn library_yml_path(&self) -> PathBuf {
        self.root.join(LIBRARY_YML)
    }

    pub fn custom_fields_path(&self) -> PathBuf {
        self.root.join(CUSTOM_FIELDS_YML)
    }

    fn dir_stems(&self, dir: &str, ext: &str) -> Result<Vec<String>> {
        let path = self.root.join(dir);
        if !path.is_dir() {
            return Ok(Vec::new());
        }
        let mut stems = Vec::new();
        for entry in fs::read_dir(&path).map_err(|e| BibError::io(&path, e))? {
            let entry = entry.map_err(|e| BibError::io(&path, e))?;
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some(ext) {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    stems.push(stem.to_string());
                }
            }
        }
        stems.sort();
        Ok(stems)
    }

    /// Every citation key currently on disk (the `entries/*.yml` filenames). The filename
    /// is the authority for collision detection — no database needed.
    pub fn existing_keys(&self) -> Result<HashSet<String>> {
        Ok(self.dir_stems(ENTRIES_DIR, "yml")?.into_iter().collect())
    }

    /// Keys in ascending order.
    pub fn keys_sorted(&self) -> Result<Vec<String>> {
        self.dir_stems(ENTRIES_DIR, "yml")
    }

    pub fn collection_slugs(&self) -> Result<Vec<String>> {
        self.dir_stems(COLLECTIONS_DIR, "yml")
    }

    /// Every node slug currently on disk (the `nodes/*.md` filenames), ascending. The
    /// filename is the authority for slug identity — no database needed.
    pub fn node_slugs(&self) -> Result<Vec<String>> {
        self.dir_stems(NODES_DIR, "md")
    }

    /// Read an entry file's raw text.
    pub fn read_entry_raw(&self, key: &str) -> Result<String> {
        let path = self.entry_path(key);
        fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))
    }

    /// Load and validate a single entry, checking the filename/inner-key invariant.
    pub fn load_entry(&self, key: &str) -> Result<ParsedEntry> {
        let path = self.entry_path(key);
        let text = fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))?;
        let parsed = entry::parse_single(&text, &path)?;
        if parsed.key != key {
            return Err(BibError::KeyMismatch {
                path,
                inner: parsed.key,
                file: key.to_string(),
            });
        }
        Ok(parsed)
    }

    /// Write an entry to `entries/<entry.key()>.yml`, preserving its own key (no key
    /// generation). Used by import, where the source's citation keys must be kept so
    /// existing `@key` references in the user's documents keep working.
    pub fn write_entry(&self, entry: &hayagriva::Entry) -> Result<PathBuf> {
        let path = self.entry_path(entry.key());
        let text = entry::serialize_entry(entry)?;
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, text).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Apply the structured citation editor's `edited` fields to `key`, preserving every
    /// field the form doesn't manage (see [`entry::apply_fields_to_yaml`]). The citation key
    /// is not changed. The result is validated by a parse round-trip before it is written, so
    /// a malformed edit fails without touching the file. The search index is derived state;
    /// the caller reindexes afterward.
    pub fn edit_fields(&self, key: &str, edited: &entry::EntryFields) -> Result<()> {
        let parsed = self.load_entry(key)?;
        let current = entry::read_fields(&parsed.entry);
        let original_yaml = entry::serialize_entry(&parsed.entry)?;
        let new_yaml = entry::apply_fields_to_yaml(&original_yaml, &current, edited)?;
        // Validate + normalize by round-tripping through Hayagriva before writing.
        let reparsed = entry::parse_single(&new_yaml, &self.entry_path(key))?;
        self.write_entry(&reparsed.entry)?;
        self.refresh_library_yml();
        Ok(())
    }

    /// Brings `library.yml` up to date after a single change. The change itself is already
    /// on disk and `entries/` is the truth, so a failure here (an unrelated unreadable entry,
    /// which `fsck` reports) must not turn a completed edit into a reported failure.
    pub fn refresh_library_yml(&self) {
        let _ = self.regenerate_library_yml();
    }

    /// Replace `key`'s note `record:` map (see [`crate::record`]) with `record`, dropping
    /// empty values. Writes nothing when it's unchanged, and creates no note just to record
    /// nothing.
    pub fn set_record(&self, key: &str, record: &BTreeMap<String, String>) -> Result<()> {
        let record: BTreeMap<String, String> = record
            .iter()
            .map(|(k, v)| (k.clone(), v.trim().to_string()))
            .filter(|(_, v)| !v.is_empty())
            .collect();
        let existing = self.load_note(key)?;
        if existing.is_none() && record.is_empty() {
            return Ok(());
        }
        let mut note = existing.unwrap_or_default();
        if note.frontmatter.record == record {
            return Ok(());
        }
        note.frontmatter.record = record;
        self.write_note(key, &note)?;
        Ok(())
    }

    /// Set (or, with an empty `value`, remove) one `record:` value on `key`'s note.
    pub fn set_record_value(&self, key: &str, field: &str, value: &str) -> Result<()> {
        let mut record = self
            .load_note(key)?
            .map(|n| n.frontmatter.record)
            .unwrap_or_default();
        record.insert(field.to_string(), value.to_string());
        self.set_record(key, &record)
    }

    /// Write a note to `notes/<key>.md`.
    pub fn write_note(&self, key: &str, note: &Note) -> Result<PathBuf> {
        let path = self.note_path(key);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, note.to_text()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Child note ids for `key`, ascending — which, since ids are date-prefixed
    /// (`extra_note::generate_note_id`), is also creation order. Empty (not an error) if the
    /// entry has no `notes/<key>/` directory at all.
    pub fn child_note_ids(&self, key: &str) -> Result<Vec<String>> {
        let dir = self.child_note_dir(key);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut ids = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| BibError::io(&dir, e))? {
            let entry = entry.map_err(|e| BibError::io(&dir, e))?;
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("md") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    ids.push(stem.to_string());
                }
            }
        }
        ids.sort();
        Ok(ids)
    }

    /// Every key that has a `notes/<key>/` child-note directory, ascending. Used by `fsck` to
    /// find one whose parent entry no longer exists.
    fn child_note_dir_keys(&self) -> Result<Vec<String>> {
        let dir = self.root.join(NOTES_DIR);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut keys = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| BibError::io(&dir, e))? {
            let entry = entry.map_err(|e| BibError::io(&dir, e))?;
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    keys.push(name.to_string());
                }
            }
        }
        keys.sort();
        Ok(keys)
    }

    /// Standalone note ids, ascending.
    pub fn standalone_note_ids(&self) -> Result<Vec<String>> {
        self.dir_stems(STANDALONE_NOTES_DIR, "md")
    }

    pub fn load_child_note(&self, key: &str, note_id: &str) -> Result<ExtraNote> {
        let path = self.child_note_path(key, note_id);
        let text = fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))?;
        ExtraNote::parse(&text, &path)
    }

    pub fn write_child_note(&self, key: &str, note_id: &str, note: &ExtraNote) -> Result<PathBuf> {
        let path = self.child_note_path(key, note_id);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, note.to_text()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Create a new child note for `key` with `body`, returning its freshly generated id.
    pub fn create_child_note(&self, key: &str, body: impl Into<String>) -> Result<String> {
        let id = generate_note_id();
        self.write_child_note(key, &id, &ExtraNote::new(body))?;
        Ok(id)
    }

    /// Delete one child note. Also removes `notes/<key>/` itself if that was the last note in
    /// it, so a fully-emptied child-note directory doesn't linger for `fsck` to flag as
    /// orphaned (it isn't orphaned — the parent entry is still fine — just empty).
    pub fn delete_child_note(&self, key: &str, note_id: &str) -> Result<()> {
        let path = self.child_note_path(key, note_id);
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(BibError::io(&path, e)),
        }
        // Best-effort: fails silently if the directory still has other notes in it (or
        // never existed) — both fine, nothing to clean up in that case.
        let _ = fs::remove_dir(self.child_note_dir(key));
        Ok(())
    }

    pub fn load_standalone_note(&self, note_id: &str) -> Result<ExtraNote> {
        let path = self.standalone_note_path(note_id);
        let text = fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))?;
        ExtraNote::parse(&text, &path)
    }

    pub fn write_standalone_note(&self, note_id: &str, note: &ExtraNote) -> Result<PathBuf> {
        let path = self.standalone_note_path(note_id);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, note.to_text()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Create a new standalone note with `body`, returning its freshly generated id.
    pub fn create_standalone_note(&self, body: impl Into<String>) -> Result<String> {
        let id = generate_note_id();
        self.write_standalone_note(&id, &ExtraNote::new(body))?;
        Ok(id)
    }

    pub fn delete_standalone_note(&self, note_id: &str) -> Result<()> {
        let path = self.standalone_note_path(note_id);
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(BibError::io(&path, e)),
        }
    }

    /// Load and parse a single node from `nodes/<slug>.md`. Slug/filename agreement is an
    /// `fsck` concern (a slug is stable even if the `label` is later edited), so this does
    /// not enforce it — it just reads and parses.
    pub fn load_node(&self, slug: &str) -> Result<Node> {
        let path = self.node_path(slug);
        let text = fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))?;
        Node::parse(&text, &path)
    }

    /// Write a node to `nodes/<slug>.md`.
    pub fn write_node(&self, slug: &str, node: &Node) -> Result<PathBuf> {
        let path = self.node_path(slug);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, node.to_text()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Resolve a relation `target` to what it points at (`docs/M3-SPEC.md` §3): an existing
    /// entry key, else an existing node slug, else dangling. `entries/` wins on the
    /// (discouraged) chance a slug collides with a key. This is the one mechanism that makes
    /// a relation `target` polymorphic across the note and node file types.
    pub fn resolve_target(&self, target: &str) -> Result<Target> {
        if self.entry_path(target).is_file() {
            Ok(Target::Entry(target.to_string()))
        } else if self.node_path(target).is_file() {
            Ok(Target::Node(target.to_string()))
        } else {
            Ok(Target::Dangling(target.to_string()))
        }
    }

    /// Load the relation host for `id`, for a *write* that may create it. A node slug loads
    /// its (mandatory) node file; an entry key — or a not-yet-existing id — is a note,
    /// created empty if absent, so an id can be handed a maintained inverse edge before its
    /// note exists (and a dangling target is treated as a future entry key, matching M2).
    fn load_host(&self, id: &str) -> Result<RelationHost> {
        match self.resolve_target(id)? {
            Target::Node(slug) => Ok(RelationHost::Node {
                node: self.load_node(&slug)?,
                slug,
            }),
            Target::Entry(key) | Target::Dangling(key) => Ok(RelationHost::Note {
                note: Box::new(self.load_note(&key)?.unwrap_or_default()),
                key,
            }),
        }
    }

    /// Load the relation host for `id` only if its backing file already exists (never
    /// creates one). Used when *removing* an edge — there is nothing to touch if the host
    /// file isn't there.
    fn load_host_existing(&self, id: &str) -> Result<Option<RelationHost>> {
        match self.resolve_target(id)? {
            Target::Node(slug) => Ok(Some(RelationHost::Node {
                node: self.load_node(&slug)?,
                slug,
            })),
            Target::Entry(key) | Target::Dangling(key) => {
                Ok(self.load_note(&key)?.map(|note| RelationHost::Note {
                    key,
                    note: Box::new(note),
                }))
            }
        }
    }

    /// Persist a relation host back to its backing file.
    fn save_host(&self, host: &RelationHost) -> Result<()> {
        match host {
            RelationHost::Note { key, note } => self.write_note(key, note).map(|_| ()),
            RelationHost::Node { slug, node } => self.write_node(slug, node).map(|_| ()),
        }
    }

    pub fn attachments_dir(&self) -> PathBuf {
        self.root.join(ATTACHMENTS_DIR)
    }

    /// `(bare hex hash, blob path)` for each of `key`'s recorded attachments whose blob is
    /// present on disk. Empty when the entry has no note or it can't be read.
    pub fn attachment_blobs(&self, key: &str) -> Vec<(String, PathBuf)> {
        self.load_note(key)
            .ok()
            .flatten()
            .map(|n| n.frontmatter.attachments)
            .unwrap_or_default()
            .iter()
            .filter_map(|att| {
                let hex = strip_hash_prefix(&att.hash).to_string();
                let path = self.attachment_blob_path(&hex);
                path.exists().then_some((hex, path))
            })
            .collect()
    }

    /// Path where the blob with the given bare hex hash lives.
    pub fn attachment_blob_path(&self, hex: &str) -> PathBuf {
        self.root.join(ATTACHMENTS_DIR).join(hex)
    }

    /// Store a PDF (or any file) as an attachment of `key`: hash it (blake3), copy the blob
    /// into `attachments/`, and record it in the entry's note (creating the note if
    /// needed). `pages` is supplied by the caller (via `fond-doc`) so this crate stays
    /// PDFium-free. Returns the attachment record.
    pub fn store_attachment(
        &self,
        key: &str,
        src: &Path,
        pages: Option<u32>,
    ) -> Result<Attachment> {
        let bytes = fs::read(src).map_err(|e| BibError::io(src, e))?;
        let hex = blake3::hash(&bytes).to_hex().to_string();
        let hash = format!("blake3:{hex}");

        fs::create_dir_all(self.attachments_dir())
            .map_err(|e| BibError::io(self.attachments_dir(), e))?;
        let dest = self.attachment_blob_path(&hex);
        if !dest.exists() {
            crate::util::write_atomic(&dest, &bytes).map_err(|e| BibError::io(&dest, e))?;
        }

        let mut note = self.load_note(key)?.unwrap_or_default();

        // Already attached (re-storing the same bytes, e.g. a re-run import): keep the
        // existing record rather than minting a second name for identical content.
        if let Some(existing) = note.frontmatter.attachments.iter().find(|a| a.hash == hash) {
            return Ok(existing.clone());
        }

        let source_filename = src
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("attachment")
            .to_string();
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("");
        // Prefer a human-readable "Author Year - Title.ext" name over whatever the source
        // file was called (a download slug, a scanner's default, `libgen_12345.pdf`, …).
        // Falls back to the source name when the entry has no usable author/title yet, e.g.
        // an attachment added before the entry is identified.
        let base_filename = self
            .load_entry(key)
            .ok()
            .and_then(|parsed| crate::attachment_name::citation_filename(&parsed.entry, ext))
            .unwrap_or(source_filename);
        // Disambiguate against this entry's other attachments (a preprint plus the
        // published PDF would otherwise both want the same name).
        let taken: Vec<String> = note
            .frontmatter
            .attachments
            .iter()
            .map(|a| a.filename.clone())
            .collect();
        let filename = crate::attachment_name::dedupe(&base_filename, &taken);

        let attachment = Attachment {
            hash,
            filename,
            bytes: bytes.len() as u64,
            pages,
        };

        note.frontmatter.attachments.push(attachment.clone());
        if note.frontmatter.date_added.is_none() {
            note.frontmatter.date_added = Some(crate::util::today_iso());
        }
        self.write_note(key, &note)?;

        Ok(attachment)
    }

    /// Rename `key`'s already-stored attachments to the current citation-based scheme (see
    /// `attachment_name::citation_filename`) — for attachments filed under an old or
    /// original-download name before this naming existed, or before the entry was
    /// identified. An attachment whose entry still has no usable author/title, or whose
    /// name already matches, keeps its current name. Returns `(old filename, new filename)`
    /// pairs for the attachments actually renamed, in note order; if none changed, the note
    /// is left untouched (no write). `dry_run` computes the same pairs without writing.
    pub fn rename_attachments_to_citation_names(
        &self,
        key: &str,
        dry_run: bool,
    ) -> Result<Vec<(String, String)>> {
        let Some(mut note) = self.load_note(key)? else {
            return Ok(Vec::new());
        };
        if note.frontmatter.attachments.is_empty() {
            return Ok(Vec::new());
        }
        let entry = self.load_entry(key).ok().map(|parsed| parsed.entry);

        let mut renamed = Vec::new();
        let mut taken: Vec<String> = Vec::new();
        for att in &mut note.frontmatter.attachments {
            let ext = Path::new(&att.filename)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            let candidate = entry
                .as_ref()
                .and_then(|e| crate::attachment_name::citation_filename(e, ext))
                .unwrap_or_else(|| att.filename.clone());
            let new_name = crate::attachment_name::dedupe(&candidate, &taken);
            taken.push(new_name.clone());
            if new_name != att.filename {
                renamed.push((att.filename.clone(), new_name.clone()));
                if !dry_run {
                    att.filename = new_name;
                }
            }
        }

        if !dry_run && !renamed.is_empty() {
            self.write_note(key, &note)?;
        }
        Ok(renamed)
    }

    /// Directory holding cached cover images (fetched from OpenLibrary by ISBN), keyed by
    /// normalized ISBN rather than content hash — a re-fetch for the same ISBN should just
    /// overwrite the same file, not accumulate blobs. Derived, gitignored state alongside
    /// `attachments/` (see `DERIVED_DIR`).
    pub fn covers_dir(&self) -> PathBuf {
        self.root.join(DERIVED_DIR).join("covers")
    }

    /// Where a cached cover for `isbn` would live, whether or not it has been fetched yet.
    /// Normalizes the ISBN the same way `acquire::fetch_isbn_cover` does, so lookups are
    /// hyphenation-insensitive.
    pub fn cover_cache_path(&self, isbn: &str) -> PathBuf {
        let isbn = isbn.trim().replace(['-', ' '], "");
        self.covers_dir().join(format!("{isbn}.jpg"))
    }

    /// Save fetched cover bytes for `isbn` into the cache, creating `covers_dir()` if
    /// needed. Idempotent: a re-fetch just overwrites the same path.
    pub fn store_cover(&self, isbn: &str, bytes: &[u8]) -> Result<PathBuf> {
        let dir = self.covers_dir();
        fs::create_dir_all(&dir).map_err(|e| BibError::io(&dir, e))?;
        let path = self.cover_cache_path(isbn);
        crate::util::write_atomic(&path, bytes).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Load a note if one exists for the key.
    pub fn load_note(&self, key: &str) -> Result<Option<Note>> {
        let path = self.note_path(key);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(Note::parse(&text, &path)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(BibError::io(&path, e)),
        }
    }

    /// The related-entry keys recorded on `key`'s note (empty if none / no note).
    pub fn related(&self, key: &str) -> Result<Vec<String>> {
        Ok(self
            .load_note(key)?
            .map(|n| n.frontmatter.related)
            .unwrap_or_default())
    }

    /// Set `key`'s related list to `targets`, keeping links symmetric: every target gains
    /// `key` in its own note, and any entry previously linked but no longer in `targets`
    /// loses it. Self-links are ignored. Writes only the notes that actually change.
    pub fn set_related(&self, key: &str, targets: &[String]) -> Result<()> {
        let old: HashSet<String> = self.related(key)?.into_iter().collect();
        let new: HashSet<String> = targets
            .iter()
            .filter(|t| t.as_str() != key)
            .cloned()
            .collect();

        // Write key's own list (sorted for stable diffs).
        let mut own = self.load_note(key)?.unwrap_or_default();
        let mut list: Vec<String> = new.iter().cloned().collect();
        list.sort();
        own.frontmatter.related = list;
        self.write_note(key, &own)?;

        // Add key to newly linked targets.
        for t in new.difference(&old) {
            let mut note = self.load_note(t)?.unwrap_or_default();
            if !note.frontmatter.related.iter().any(|k| k == key) {
                note.frontmatter.related.push(key.to_string());
                note.frontmatter.related.sort();
                self.write_note(t, &note)?;
            }
        }
        // Remove key from dropped targets.
        for t in old.difference(&new) {
            if let Some(mut note) = self.load_note(t)? {
                let before = note.frontmatter.related.len();
                note.frontmatter.related.retain(|k| k != key);
                if note.frontmatter.related.len() != before {
                    self.write_note(t, &note)?;
                }
            }
        }
        Ok(())
    }

    // ---- Typed relations (see docs/M2-SPEC.md §1) -------------------------------------

    /// All relation edges recorded on `id`'s host (forward and inverse), empty if none.
    /// `id` may be an entry key (edges in its note) or a node slug (edges in its node file).
    pub fn relations(&self, id: &str) -> Result<Vec<Relation>> {
        Ok(self
            .load_host_existing(id)?
            .map(|h| h.relations().clone())
            .unwrap_or_default())
    }

    /// Just the user-authored forward edges on `key` (the ones `key` "owns").
    pub fn forward_relations(&self, key: &str) -> Result<Vec<Relation>> {
        Ok(self
            .relations(key)?
            .into_iter()
            .filter(|r| !r.inverse)
            .collect())
    }

    /// Replace `key`'s forward edges with `forward`, maintaining the matching edge on each
    /// target. `key`'s inverse edges (maintained by other notes) are preserved untouched.
    ///
    /// For an asymmetric predicate the target gains an `inverse: true` edge carrying the
    /// inverse predicate; for the self-inverse `Related` the target gains a plain forward
    /// edge back to `key` (symmetric, matching legacy `set_related`). Writes only the notes
    /// that actually change.
    pub fn set_relations(&self, key: &str, forward: &[Relation]) -> Result<()> {
        let new = normalize_forward(key, forward);
        let old = self.forward_relations(key)?;

        // Rewrite the host's own edges: new forward edges + its existing inverse edges,
        // re-sorted. The host may be a note (entry key) or a node file (slug).
        let mut own = self.load_host(key)?;
        let kept_inverse: Vec<Relation> = own
            .relations()
            .iter()
            .filter(|r| r.inverse)
            .cloned()
            .collect();
        let mut relations = new.clone();
        relations.extend(kept_inverse);
        sort_relations(&mut relations);
        *own.relations_mut() = relations;
        self.save_host(&own)?;

        let new_ids: HashSet<(Predicate, &str)> = new.iter().map(|r| r.identity()).collect();
        let old_ids: HashSet<(Predicate, &str)> = old.iter().map(|r| r.identity()).collect();

        // Added forward edges → add the counterpart edge on the target (note or node).
        for r in &new {
            if !old_ids.contains(&r.identity()) {
                self.add_counterpart_edge(&r.target, counterpart(r.predicate, key))?;
            }
        }
        // Removed forward edges → drop the counterpart edge on the (old) target.
        for r in &old {
            if !new_ids.contains(&r.identity()) {
                let cp = counterpart(r.predicate, key);
                self.remove_edge(&r.target, cp.predicate, key)?;
            }
        }
        Ok(())
    }

    /// Add a single forward edge `key --predicate--> target` (idempotent).
    pub fn add_relation(&self, key: &str, predicate: Predicate, target: &str) -> Result<()> {
        let mut forward = self.forward_relations(key)?;
        let wanted = (predicate, target);
        if !forward.iter().any(|r| r.identity() == wanted) {
            forward.push(Relation::forward(predicate, target));
        }
        self.set_relations(key, &forward)
    }

    /// Remove the forward edge `key --predicate--> target` (idempotent).
    pub fn remove_relation(&self, key: &str, predicate: Predicate, target: &str) -> Result<()> {
        let forward: Vec<Relation> = self
            .forward_relations(key)?
            .into_iter()
            .filter(|r| r.identity() != (predicate, target))
            .collect();
        self.set_relations(key, &forward)
    }

    /// Add `edge` to `target`'s host (note or node) if an edge with the same identity isn't
    /// already there. Creates the host (a note) if the target doesn't exist yet.
    fn add_counterpart_edge(&self, target: &str, edge: Relation) -> Result<()> {
        let mut host = self.load_host(target)?;
        if !host
            .relations()
            .iter()
            .any(|r| r.identity() == edge.identity())
        {
            host.relations_mut().push(edge);
            sort_relations(host.relations_mut());
            self.save_host(&host)?;
        }
        Ok(())
    }

    /// Remove any edge on `target`'s host with identity `(predicate, other)`. A no-op if the
    /// host file doesn't exist.
    fn remove_edge(&self, target: &str, predicate: Predicate, other: &str) -> Result<()> {
        if let Some(mut host) = self.load_host_existing(target)? {
            let before = host.relations().len();
            host.relations_mut()
                .retain(|r| r.identity() != (predicate, other));
            if host.relations().len() != before {
                self.save_host(&host)?;
            }
        }
        Ok(())
    }

    /// Reconcile every relation host's *maintained* edges against the forward edges that are
    /// the source of truth (see docs/M2-SPEC.md §1.5). Asymmetric inverse edges are fully
    /// derived (dropped and regenerated); self-inverse `Related` edges are symmetric-completed
    /// (a missing reciprocal is added, never silently removed).
    ///
    /// From M3 the relation-bearing universe is *notes ∪ nodes* and the valid-target set is
    /// *entry keys ∪ node slugs* (`docs/M3-SPEC.md` §3): a forward edge may live on a node and
    /// point at an entry, or vice-versa, and the maintained counterpart lands on whichever
    /// file type the target resolves to. A target that resolves to neither is dangling.
    ///
    /// With `fix == false` it only reports; with `fix == true` it rewrites the hosts that
    /// need it. Idempotent: a second run with `fix` finds nothing. Best-effort against a
    /// corrupt vault: a host whose backing file doesn't parse is skipped here (and reported
    /// separately by [`fsck`](Self::fsck)) rather than aborting the whole pass.
    pub fn reconcile_relations(&self, fix: bool) -> Result<RelationReconcile> {
        let mut report = RelationReconcile::default();
        let key_set = self.existing_keys()?;
        let slug_set: HashSet<String> = self.node_slugs()?.into_iter().collect();
        let is_valid_target = |t: &str| key_set.contains(t) || slug_set.contains(t);

        // Every relation-bearing host id: entry keys (edges in their notes) plus node slugs
        // (edges in their node files). A slug that collides with an entry key is skipped —
        // entries win, so the note is the canonical host (matching `resolve_target`).
        let mut host_ids: Vec<String> = self.keys_sorted()?;
        for slug in self.node_slugs()? {
            if !key_set.contains(&slug) {
                host_ids.push(slug);
            }
        }

        // Expected maintained edges per host, derived from every forward edge in the vault.
        // expected[owner] = edges that owner must carry because of others' forward edges.
        let mut expected: HashMap<String, Vec<Relation>> = HashMap::new();
        let mut unloadable: HashSet<String> = HashSet::new();
        for id in &host_ids {
            // A host whose backing file doesn't parse is skipped here: fsck's dedicated
            // parse checks report it, and we can't reconcile what we can't read.
            let Ok(host) = self.load_host(id) else {
                unloadable.insert(id.clone());
                continue;
            };
            for r in host.relations().iter().filter(|r| !r.inverse) {
                if !is_valid_target(&r.target) {
                    report
                        .dangling_targets
                        .push((id.clone(), r.predicate, r.target.clone()));
                    continue;
                }
                expected
                    .entry(r.target.clone())
                    .or_default()
                    .push(counterpart(r.predicate, id));
            }
        }

        // Repairing with a host we couldn't read would judge every inverse edge that points
        // back at it "orphaned" (its forward edges generated no expectations) and delete
        // valid data. Refuse instead; a plain report still runs, minus those false positives.
        if fix && !unloadable.is_empty() {
            let mut names: Vec<&String> = unloadable.iter().collect();
            names.sort();
            return Err(BibError::RefusedRepair {
                message: format!(
                    "{} note/node file(s) could not be read ({}); fix or remove them first, \
                     otherwise valid inverse edges pointing at them would be deleted",
                    names.len(),
                    names
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            });
        }

        for id in &host_ids {
            // Load the host (an entry key with no note yet loads as an empty note — it may
            // still be owed a maintained inverse edge from another host's forward edge). An
            // unparseable host is skipped, as in the gathering pass above.
            let Ok(mut host) = self.load_host(id) else {
                continue;
            };
            let want = expected.remove(id).unwrap_or_default();
            let want_ids: HashSet<(Predicate, &str)> = want.iter().map(|r| r.identity()).collect();

            // Partition the host's edges into user-authored forward (kept as-is) and
            // maintained (inverse edges + self-inverse reciprocals we materialized).
            let mut rebuilt: Vec<Relation> = Vec::new();
            for r in host.relations() {
                if r.inverse {
                    // Derived asymmetric inverse: keep only if still expected.
                    if want_ids.contains(&r.identity()) || unloadable.contains(&r.target) {
                        rebuilt.push(r.clone());
                    } else {
                        report
                            .orphaned
                            .push((id.clone(), r.predicate, r.target.clone()));
                    }
                } else {
                    // Forward edge (asymmetric-authored or self-inverse): always kept.
                    rebuilt.push(r.clone());
                }
            }
            // Add any expected maintained edge that's missing (identity not already present).
            let present: HashSet<(Predicate, String)> = rebuilt
                .iter()
                .map(|r| (r.predicate, r.target.clone()))
                .collect();
            for e in want {
                if !present.contains(&(e.predicate, e.target.clone())) {
                    report
                        .missing
                        .push((id.clone(), e.predicate, e.target.clone()));
                    rebuilt.push(e);
                }
            }

            sort_relations(&mut rebuilt);
            if &rebuilt != host.relations() && fix {
                *host.relations_mut() = rebuilt;
                self.save_host(&host)?;
            }
        }

        Ok(report)
    }

    /// Lift every note's legacy untyped `related:` list into typed `relations` edges with
    /// `predicate: related`, then clear `related`. Runs [`reconcile_relations`] afterward so
    /// the old two-sided symmetric storage collapses to the canonical form and any missing
    /// reciprocal is materialized. Idempotent: a note with no legacy `related` is untouched.
    /// Returns the number of notes changed.
    ///
    /// [`reconcile_relations`]: Library::reconcile_relations
    pub fn migrate_related_to_relations(&self) -> Result<usize> {
        let mut changed = 0;
        for key in self.keys_sorted()? {
            let Some(mut note) = self.load_note(&key)? else {
                continue;
            };
            if note.frontmatter.related.is_empty() {
                continue;
            }
            let legacy = std::mem::take(&mut note.frontmatter.related);
            for target in legacy {
                if target == key {
                    continue;
                }
                let id = (Predicate::Related, target.as_str());
                if !note
                    .frontmatter
                    .relations
                    .iter()
                    .any(|r| r.identity() == id)
                {
                    note.frontmatter
                        .relations
                        .push(Relation::forward(Predicate::Related, target));
                }
            }
            sort_relations(&mut note.frontmatter.relations);
            self.write_note(&key, &note)?;
            changed += 1;
        }
        // Symmetric-complete any reciprocals the per-note lift didn't reach.
        self.reconcile_relations(true)?;
        Ok(changed)
    }

    /// Load an entry's annotation sidecar if one exists.
    pub fn load_annotations(&self, key: &str) -> Result<Option<AnnotationSidecar>> {
        let path = self.annot_path(key);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(AnnotationSidecar::parse(&text, &path)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(BibError::io(&path, e)),
        }
    }

    /// Write an entry's annotation sidecar.
    pub fn write_annotations(&self, sidecar: &AnnotationSidecar) -> Result<PathBuf> {
        let path = self.annot_path(&sidecar.key);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, sidecar.to_json()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Load an entry's AI-metadata sidecar if one exists.
    pub fn load_ai(&self, key: &str) -> Result<Option<AiMetadata>> {
        let path = self.ai_path(key);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(AiMetadata::parse(&text, &path)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(BibError::io(&path, e)),
        }
    }

    /// Write an entry's AI-metadata sidecar. This is the *only* path that writes AI data,
    /// and it writes solely to `ai/<key>.yml` — it never touches the note or entry, keeping
    /// the "AI output never overwrites curated fields" boundary structural.
    pub fn write_ai(&self, key: &str, ai: &AiMetadata) -> Result<PathBuf> {
        let path = self.ai_path(key);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, ai.to_yaml()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Load the library-wide custom field definitions. An absent file (no custom fields
    /// defined yet — the common case) is not an error, just an empty list.
    pub fn load_custom_field_defs(&self) -> Result<CustomFieldDefs> {
        let path = self.custom_fields_path();
        if !path.is_file() {
            return Ok(CustomFieldDefs::default());
        }
        let text = fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))?;
        CustomFieldDefs::parse(&text, &path)
    }

    /// Write the library-wide custom field definitions.
    pub fn save_custom_field_defs(&self, defs: &CustomFieldDefs) -> Result<PathBuf> {
        let path = self.custom_fields_path();
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, defs.to_text()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    pub fn load_collection(&self, slug: &str) -> Result<Collection> {
        let path = self.collection_path(slug);
        let text = fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))?;
        Collection::parse(&text, &path)
    }

    /// Write a collection to `collections/<slug>.yml`.
    pub fn save_collection(&self, slug: &str, collection: &Collection) -> Result<PathBuf> {
        let path = self.collection_path(slug);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, collection.to_text()?)
            .map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Add `key` to the collection at `slug`, if it isn't already a member. A no-op (not an
    /// error) if it's already there — matches the idempotent load-mutate-save pattern the
    /// membership dialog and `delete_entry`/merge already use inline, factored out here so a
    /// single-collection assignment (e.g. dragging an entry onto a collection row) doesn't
    /// need to reimplement it.
    pub fn add_to_collection(&self, slug: &str, key: &str) -> Result<()> {
        let mut coll = self.load_collection(slug)?;
        if !coll.keys.iter().any(|k| k == key) {
            coll.keys.push(key.to_string());
            self.save_collection(slug, &coll)?;
        }
        Ok(())
    }

    /// Remove `key` from the collection at `slug`, if present. A no-op (not an error) if it
    /// isn't there. See `add_to_collection`.
    pub fn remove_from_collection(&self, slug: &str, key: &str) -> Result<()> {
        let mut coll = self.load_collection(slug)?;
        if coll.keys.iter().any(|k| k == key) {
            coll.keys.retain(|k| k != key);
            self.save_collection(slug, &coll)?;
        }
        Ok(())
    }

    /// Create a new collection named `name`, optionally nested under `parent` (a slug).
    /// Slugified from `name` (`zotero::slugify`, the same routine Zotero-import collection
    /// names already go through), with a numeric `-2`, `-3`, … suffix appended if that slug
    /// is already taken — otherwise two differently-named collections that slugify the same
    /// way (e.g. "Theology" and "theology!!") would silently overwrite one another, since the
    /// slug alone is the filename. Returns the slug actually used.
    pub fn create_collection(&self, name: &str, parent: Option<&str>) -> Result<String> {
        let base = crate::zotero::slugify(name);
        let base = if base.is_empty() {
            "collection".to_string()
        } else {
            base
        };
        let existing = self.collection_slugs()?;
        let mut slug = base.clone();
        let mut n = 2;
        while existing.iter().any(|s| s == &slug) {
            slug = format!("{base}-{n}");
            n += 1;
        }
        self.save_collection(
            &slug,
            &Collection {
                name: name.to_string(),
                description: None,
                parent: parent.map(|s| s.to_string()),
                keys: Vec::new(),
            },
        )?;
        Ok(slug)
    }

    /// Rename a collection in place — the slug (and so its filename, and every other
    /// collection's `parent` reference to it) is unaffected, since `name` and the on-disk
    /// slug are independent (see `docs/DATA-MODEL.md`).
    pub fn rename_collection(&self, slug: &str, new_name: &str) -> Result<()> {
        let mut collection = self.load_collection(slug)?;
        collection.name = new_name.to_string();
        self.save_collection(slug, &collection)?;
        Ok(())
    }

    /// Whether setting `slug`'s parent to `new_parent` would create a cycle — true when
    /// `new_parent` is `slug` itself, or is currently one of `slug`'s own descendants
    /// (walking `new_parent`'s parent chain upward and finding `slug` along the way means
    /// `new_parent` sits *under* `slug` today, so making `slug` a child of it would loop).
    /// `new_parent: None` (moving to top level) can never cycle.
    pub fn would_create_cycle(&self, slug: &str, new_parent: Option<&str>) -> bool {
        let mut current = new_parent.map(|s| s.to_string());
        let mut steps = 0u32;
        while let Some(c) = current {
            if c == slug {
                return true;
            }
            // Bound the walk in case of a pre-existing cycle from hand-edited files — this
            // check exists precisely so the UI can't *create* one, but shouldn't itself hang
            // if one already slipped in some other way.
            steps += 1;
            if steps > 10_000 {
                return true;
            }
            current = self.load_collection(&c).ok().and_then(|col| col.parent);
        }
        false
    }

    /// Move a collection under a new parent (`None` for top level), rejecting a change that
    /// would create a cycle (see `would_create_cycle`) — the one invariant `parent` must
    /// hold that creation-time alone can't guarantee once re-parenting is possible.
    pub fn reparent_collection(&self, slug: &str, new_parent: Option<&str>) -> Result<()> {
        if new_parent == Some(slug) || self.would_create_cycle(slug, new_parent) {
            return Err(BibError::Collection {
                slug: slug.to_string(),
                message: "would create a cycle".to_string(),
            });
        }
        // A parent that doesn't exist would leave this collection unreachable in the tree.
        if let Some(parent) = new_parent {
            if !self.collection_path(parent).is_file() {
                return Err(BibError::Collection {
                    slug: slug.to_string(),
                    message: format!("parent collection '{parent}' does not exist"),
                });
            }
        }
        let mut collection = self.load_collection(slug)?;
        collection.parent = new_parent.map(|s| s.to_string());
        self.save_collection(slug, &collection)?;
        Ok(())
    }

    /// Delete a collection file, promoting any of its child collections (ones whose `parent`
    /// names this slug) to top-level first, so they aren't left pointing at a parent that no
    /// longer exists. Membership (`keys`) in the deleted collection is simply discarded — the
    /// entries themselves are untouched. Missing is not an error.
    pub fn delete_collection(&self, slug: &str) -> Result<()> {
        for child_slug in self.collection_slugs()? {
            if child_slug == slug {
                continue;
            }
            if let Ok(mut child) = self.load_collection(&child_slug) {
                if child.parent.as_deref() == Some(slug) {
                    child.parent = None;
                    self.save_collection(&child_slug, &child)?;
                }
            }
        }
        let path = self.collection_path(slug);
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(BibError::io(&path, e)),
        }
    }

    /// Delete an entry and everything derived from or pointing at it, leaving the vault
    /// consistent. Removes `entries/<key>.yml` and its sidecars (note, annotations, AI);
    /// strips every relation edge that names `key` from all other notes/nodes; drops `key`
    /// from every collection; and garbage-collects attachment blobs no surviving note still
    /// references (a blob shared by another entry is kept). Best-effort and idempotent: a
    /// missing file or an unparseable host is skipped rather than aborting. The search index
    /// is derived state, so the caller reindexes afterward.
    pub fn delete_entry(&self, key: &str) -> Result<DeleteReport> {
        let mut report = DeleteReport::default();

        // Capture this entry's attachment hashes before its note is removed, so we can GC any
        // blob that becomes unreferenced. A missing or unparseable note just yields none.
        let own_hashes: Vec<String> = match self.load_note(key) {
            Ok(Some(note)) => note
                .frontmatter
                .attachments
                .iter()
                .map(|a| a.hash.clone())
                .collect(),
            _ => Vec::new(),
        };

        // 1. Strip every relation edge naming `key` (forward or inverse) from all other hosts.
        //    We drop edges wholesale rather than routing through `set_relations`, so a corrupt
        //    counterpart elsewhere can't block the delete.
        report.relations_cleared = self.strip_all_edges_to(key)?;
        // ...and the two note-only references `strip_all_edges_to` doesn't cover: legacy
        // untyped `related:` lists and a book-part's `derived_from_book`. They used to be
        // left dangling (and `fsck` didn't notice).
        for other in self.keys_sorted()? {
            if other == key {
                continue;
            }
            let Ok(Some(mut note)) = self.load_note(&other) else {
                continue;
            };
            let before = (
                note.frontmatter.related.len(),
                note.frontmatter.derived_from_book.clone(),
            );
            note.frontmatter.related.retain(|k| k != key);
            if note.frontmatter.derived_from_book.as_deref() == Some(key) {
                note.frontmatter.derived_from_book = None;
                note.frontmatter.derived_from_role = None;
            }
            if before
                != (
                    note.frontmatter.related.len(),
                    note.frontmatter.derived_from_book.clone(),
                )
            {
                self.write_note(&other, &note)?;
            }
        }

        // 2. Remove `key` from every collection that lists it.
        for slug in self.collection_slugs()? {
            let Ok(mut coll) = self.load_collection(&slug) else {
                continue;
            };
            let before = coll.keys.len();
            coll.keys.retain(|k| k != key);
            if coll.keys.len() != before {
                self.save_collection(&slug, &coll)?;
                report.collections_updated.push(slug);
            }
        }

        // 3. Remove the entry file and its sidecars. Missing is fine.
        for path in [
            self.entry_path(key),
            self.note_path(key),
            self.annot_path(key),
            self.ai_path(key),
        ] {
            match fs::remove_file(&path) {
                Ok(()) => report.files_removed.push(path),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(BibError::io(&path, e)),
            }
        }
        self.refresh_library_yml();
        // 3b. Remove any child notes (`docs/NOTES-SPEC.md` Tier 1) along with the entry —
        // otherwise they'd linger as an orphaned `notes/<key>/` directory for fsck to flag.
        let child_note_dir = self.child_note_dir(key);
        if child_note_dir.is_dir() {
            match fs::remove_dir_all(&child_note_dir) {
                Ok(()) => report.files_removed.push(child_note_dir),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(BibError::io(&child_note_dir, e)),
            }
        }

        // 4. GC attachment blobs no surviving note references (the note above is now gone, so
        //    it no longer counts toward the reference set).
        //    If any other note can't be read we can't know what it references, so keep every
        //    blob rather than risk deleting one that's still in use (a leaked blob is
        //    harmless and `fsck` reports it; a deleted one is gone).
        if !own_hashes.is_empty() {
            let still_referenced = match self.referenced_attachment_hashes() {
                Ok(set) => set,
                Err(_) => return Ok(report),
            };
            for hash in own_hashes {
                if still_referenced.contains(&hash) {
                    continue;
                }
                let hex = strip_hash_prefix(&hash);
                // A hand-edited hash such as `blake3:../../x` must never let `remove_file`
                // step outside `attachments/`.
                if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    continue;
                }
                let blob = self.attachment_blob_path(hex);
                match fs::remove_file(&blob) {
                    Ok(()) => report.blobs_removed.push(blob),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(BibError::io(&blob, e)),
                }
            }
        }

        Ok(report)
    }

    /// Delete a knowledge-graph node: strip every relation edge (forward or inverse) naming
    /// it from every other host, then remove `nodes/<slug>.md`. The simpler subset of
    /// `delete_entry`'s work — a node has no attachments or collection membership — reusing
    /// the same `strip_all_edges_to` cleanup (it already spans notes ∪ nodes) and the same
    /// `DeleteReport` shape, with `collections_updated`/`blobs_removed` always empty. The
    /// search index is derived state, so the caller reindexes afterward.
    pub fn delete_node(&self, slug: &str) -> Result<DeleteReport> {
        let mut report = DeleteReport {
            relations_cleared: self.strip_all_edges_to(slug)?,
            ..Default::default()
        };
        let path = self.node_path(slug);
        match fs::remove_file(&path) {
            Ok(()) => report.files_removed.push(path),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(BibError::io(&path, e)),
        }
        Ok(report)
    }

    /// Remove every relation edge (forward or inverse) whose target is `key`, from every
    /// relation host (notes ∪ nodes). Returns the number of hosts changed. The host `key`
    /// itself is skipped (its own files are being removed). Unparseable hosts are skipped.
    fn strip_all_edges_to(&self, key: &str) -> Result<usize> {
        let mut changed = 0usize;
        let key_set = self.existing_keys()?;
        let mut host_ids: Vec<String> = self.keys_sorted()?;
        for slug in self.node_slugs()? {
            if !key_set.contains(&slug) {
                host_ids.push(slug);
            }
        }
        for id in &host_ids {
            if id == key {
                continue;
            }
            let Ok(Some(mut host)) = self.load_host_existing(id) else {
                continue;
            };
            let before = host.relations().len();
            host.relations_mut().retain(|r| r.target != key);
            if host.relations().len() != before {
                self.save_host(&host)?;
                changed += 1;
            }
        }
        Ok(changed)
    }

    /// Every attachment hash referenced by any note currently on disk. Used to decide which
    /// blobs are safe to GC after an entry is deleted.
    fn referenced_attachment_hashes(&self) -> Result<HashSet<String>> {
        let mut set = HashSet::new();
        for key in self.keys_sorted()? {
            // `?`, not `if let Ok(..)`: an unreadable note must fail the whole computation.
            // Treating it as "references nothing" made blob GC delete attachments that note
            // still owned.
            if let Some(note) = self.load_note(&key)? {
                for a in &note.frontmatter.attachments {
                    set.insert(a.hash.clone());
                }
            }
        }
        Ok(set)
    }

    // ---- Projects & usage (see docs/M2-SPEC.md §5) ------------------------------------

    pub fn project_path(&self, slug: &str) -> PathBuf {
        self.root.join(PROJECTS_DIR).join(format!("{slug}.yml"))
    }

    pub fn project_slugs(&self) -> Result<Vec<String>> {
        self.dir_stems(PROJECTS_DIR, "yml")
    }

    pub fn load_project(&self, slug: &str) -> Result<Project> {
        let path = self.project_path(slug);
        let text = fs::read_to_string(&path).map_err(|e| BibError::io(&path, e))?;
        Project::parse(&text, &path)
    }

    pub fn save_project(&self, slug: &str, project: &Project) -> Result<PathBuf> {
        let path = self.project_path(slug);
        ensure_parent(&path)?;
        crate::util::write_atomic(&path, project.to_text()?).map_err(|e| BibError::io(&path, e))?;
        Ok(path)
    }

    /// Scan every project's declared Typst documents for `@key` citations and build the
    /// reverse "used in" map. This is **derived** state: it is persisted under `.kartoteka/`
    /// (never into notes), rebuildable at any time. A document path that can't be read is
    /// skipped and recorded in `unreadable`, not fatal.
    pub fn scan_usage(&self) -> Result<UsageMap> {
        let mut map = UsageMap::default();
        for slug in self.project_slugs()? {
            let project = self.load_project(&slug)?;
            for doc in &project.documents {
                let path = expand_tilde(doc);
                match fs::read_to_string(&path) {
                    Ok(src) => {
                        for key in project::scan_typst_citation_keys(&src) {
                            let uses = map.by_key.entry(key).or_default();
                            let entry = (slug.clone(), path.display().to_string());
                            if !uses.contains(&entry) {
                                uses.push(entry);
                            }
                        }
                    }
                    Err(_) => map.unreadable.push((slug.clone(), path)),
                }
            }
        }
        for uses in map.by_key.values_mut() {
            uses.sort();
        }
        Ok(map)
    }

    /// Scan usage and persist it to `.kartoteka/usage.json` (derived, gitignored). Returns
    /// the map so callers need not re-read it.
    pub fn write_usage(&self) -> Result<UsageMap> {
        let map = self.scan_usage()?;
        let dir = self.root.join(DERIVED_DIR);
        fs::create_dir_all(&dir).map_err(|e| BibError::io(&dir, e))?;
        let path = dir.join("usage.json");
        let json = serde_json::to_string_pretty(&map.by_key).map_err(|e| BibError::Yaml {
            path: path.clone(),
            message: e.to_string(),
        })?;
        crate::util::write_atomic(&path, json).map_err(|e| BibError::io(&path, e))?;
        Ok(map)
    }

    /// Add one or more entries from a Hayagriva YAML snippet. Keys in the snippet are
    /// treated as placeholders: each entry gets a freshly generated, collision-free key.
    /// Writes `entries/<key>.yml` for each, regenerates `library.yml`, and returns the
    /// assigned keys in input order.
    pub fn add_from_yaml(&self, input: &str) -> Result<Vec<String>> {
        let entries = entry::parse_all(input, Path::new("<input>"))?;
        self.add_entries(&entries)
    }

    /// Add entries parsed from a BibLaTeX/BibTeX snippet, generating fresh citation keys
    /// (unlike `import_bibtex`, which preserves the source keys). Used by acquisition.
    pub fn add_bibtex(&self, source: &str) -> Result<Vec<String>> {
        self.add_entries(&entry::parse_bibtex(source)?)
    }

    /// Every tag used across the library, with how many entries carry it, sorted by name.
    pub fn all_tags(&self) -> Result<Vec<(String, usize)>> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for key in self.keys_sorted()? {
            if let Some(note) = self.load_note(&key)? {
                for tag in note.frontmatter.tags {
                    *counts.entry(tag).or_default() += 1;
                }
            }
        }
        let mut tags: Vec<(String, usize)> = counts.into_iter().collect();
        tags.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(tags)
    }

    /// Rename `old` to `new` across all notes (merging if `new` already exists). An empty
    /// `new` deletes the tag. Returns the number of notes changed.
    pub fn rename_tag(&self, old: &str, new: &str) -> Result<usize> {
        let mut changed = 0;
        for key in self.keys_sorted()? {
            let Some(mut note) = self.load_note(&key)? else {
                continue;
            };
            if !note.frontmatter.tags.iter().any(|t| t == old) {
                continue;
            }
            let mut seen = HashSet::new();
            note.frontmatter.tags = note
                .frontmatter
                .tags
                .into_iter()
                .map(|t| if t == old { new.to_string() } else { t })
                .filter(|t| !t.is_empty() && seen.insert(t.clone()))
                .collect();
            self.write_note(&key, &note)?;
            changed += 1;
        }
        Ok(changed)
    }

    /// The key of an entry already in the library with this DOI (compared without regard to
    /// case or a `doi:`/URL prefix), if any. An unreadable entry file is skipped, never fatal:
    /// this runs before every add, and one bad file must not block adding.
    pub fn find_entry_by_doi(&self, doi: &str) -> Result<Option<String>> {
        let wanted = crate::zotero::normalize_doi(doi);
        if wanted.is_empty() {
            return Ok(None);
        }
        Ok(self.keys_sorted()?.into_iter().find(|key| {
            self.load_entry(key)
                .ok()
                .and_then(|p| p.entry.doi().map(crate::zotero::normalize_doi))
                .is_some_and(|d| d == wanted)
        }))
    }

    /// The key of an entry already in the library with this ISBN, if any — an ISBN-10 matches
    /// the ISBN-13 of the same book. Unreadable entry files are skipped.
    pub fn find_entry_by_isbn(&self, isbn: &str) -> Result<Option<String>> {
        let Some(wanted) = crate::identify::isbn13(isbn) else {
            return Ok(None);
        };
        Ok(self.keys_sorted()?.into_iter().find(|key| {
            self.load_entry(key)
                .ok()
                .and_then(|p| p.entry.isbn().and_then(crate::identify::isbn13))
                .is_some_and(|i| i == wanted)
        }))
    }

    /// Find groups of entries that look like duplicates, matched by DOI, else ISBN, else
    /// folded title + year. Returns each group of 2+ keys (singletons excluded).
    pub fn find_duplicates(&self) -> Result<Vec<Vec<String>>> {
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for key in self.keys_sorted()? {
            let parsed = self.load_entry(&key)?;
            let e = &parsed.entry;
            let bucket = if let Some(doi) = e.doi() {
                format!("doi:{}", crate::zotero::normalize_doi(doi))
            } else if let Some(isbn) = e.isbn() {
                format!("isbn:{}", isbn.replace(['-', ' '], ""))
            } else if let Some(title) = entry::title_string(e) {
                let folded = crate::key::ascii_fold(&title);
                if folded.is_empty() {
                    continue;
                }
                let year = entry::year(e).map(|y| y.to_string()).unwrap_or_default();
                format!("ty:{folded}:{year}")
            } else {
                continue;
            };
            groups.entry(bucket).or_default().push(key);
        }
        let mut dups: Vec<Vec<String>> = groups.into_values().filter(|g| g.len() > 1).collect();
        dups.sort();
        Ok(dups)
    }

    /// Fuzzy duplicate candidates: entries `find_duplicates` didn't already group by exact
    /// DOI/ISBN/title+year, but whose titles are still highly similar (Dice bigram
    /// coefficient ≥ 0.82) with compatible years (equal, or either missing) — catches a typo
    /// or a differently-punctuated subtitle the exact bucketing above would miss. Returned
    /// separately, not merged into `find_duplicates`'s result, since these are guesses rather
    /// than certainties — the caller should present them as "possible" duplicates a user can
    /// dismiss, not merge automatically.
    pub fn find_duplicates_fuzzy(&self) -> Result<Vec<Vec<String>>> {
        let exact: HashSet<String> = self.find_duplicates()?.into_iter().flatten().collect();

        let mut items: Vec<(String, String, Option<i32>)> = Vec::new();
        for key in self.keys_sorted()? {
            if exact.contains(&key) {
                continue;
            }
            let parsed = self.load_entry(&key)?;
            let Some(title) = entry::title_string(&parsed.entry) else {
                continue;
            };
            let folded = crate::key::ascii_fold(&title);
            if folded.trim().is_empty() {
                continue;
            }
            items.push((key, folded, entry::year(&parsed.entry)));
        }

        let mut groups: Vec<Vec<String>> = Vec::new();
        let mut used = vec![false; items.len()];
        for i in 0..items.len() {
            if used[i] {
                continue;
            }
            let mut group = vec![items[i].0.clone()];
            for (j, item) in items.iter().enumerate().skip(i + 1) {
                if used[j] {
                    continue;
                }
                let years_compatible = match (items[i].2, item.2) {
                    (Some(a), Some(b)) => a == b,
                    _ => true,
                };
                if years_compatible && title_dice_similarity(&items[i].1, &item.1) >= 0.82 {
                    group.push(item.0.clone());
                    used[j] = true;
                }
            }
            if group.len() > 1 {
                used[i] = true;
                groups.push(group);
            }
        }
        groups.sort();
        Ok(groups)
    }

    /// Merge a duplicate group into `into`. Folds the others' data into the target — tags,
    /// attachments, prose, annotations, **and** everything else a note carries (rating, read
    /// status, dates, progress, tasks, custom fields, cite prefs, relations, book-part
    /// provenance, child notes, AI sidecar, and any bibliographic field the target lacks such
    /// as a DOI/ISBN) — then deletes the others' files, replaces them in every collection, and
    /// re-points every other record's edge/`related`/`derived_from_book` at the target so
    /// nothing is left dangling. Where both sides have a single-valued field, the target's
    /// wins. `into` must be one of `keys`. Regenerates `library.yml`.
    ///
    /// Everything is read and validated before the first write.
    pub fn merge_group(&self, keys: &[String], into: &str) -> Result<()> {
        let others: Vec<&String> = keys.iter().filter(|k| k.as_str() != into).collect();
        let other_keys: Vec<String> = others.iter().map(|k| k.to_string()).collect();

        let mut note = self.load_note(into)?.unwrap_or_default();
        let existing_annots = self.load_annotations(into)?;
        let into_had_annots = existing_annots.is_some();
        let mut annots = existing_annots.unwrap_or_else(|| AnnotationSidecar::new(into));

        // Read every source up front so a corrupt one aborts before anything is written.
        let mut other_notes = Vec::new();
        let mut other_annots = Vec::new();
        for other in &others {
            other_notes.push(self.load_note(other)?);
            other_annots.push(self.load_annotations(other)?);
        }
        let mut fields = entry::read_fields(&self.load_entry(into)?.entry);
        let mut fields_changed = false;
        for other in &others {
            let of = entry::read_fields(&self.load_entry(other)?.entry);
            for (mine, theirs) in [
                (&mut fields.doi, of.doi),
                (&mut fields.isbn, of.isbn),
                (&mut fields.publisher, of.publisher),
                (&mut fields.location, of.location),
                (&mut fields.year, of.year),
                (&mut fields.short_title, of.short_title),
                (&mut fields.edition, of.edition),
                (&mut fields.volume_total, of.volume_total),
                (&mut fields.page_total, of.page_total),
                (&mut fields.language, of.language),
                (&mut fields.abstract_text, of.abstract_text),
                (&mut fields.issn, of.issn),
                (&mut fields.pmid, of.pmid),
                (&mut fields.pmcid, of.pmcid),
                (&mut fields.arxiv, of.arxiv),
                (&mut fields.version, of.version),
                (&mut fields.call_number, of.call_number),
            ] {
                if mine.trim().is_empty() && !theirs.trim().is_empty() {
                    *mine = theirs;
                    fields_changed = true;
                }
            }
            if fields.creators.is_empty() && !of.creators.is_empty() {
                fields.creators = of.creators;
                fields_changed = true;
            }
        }

        for (other_note, sidecar) in other_notes.into_iter().zip(other_annots) {
            if let Some(other_note) = other_note {
                merge_frontmatter(&mut note.frontmatter, other_note.frontmatter);
                let body = other_note.body.trim();
                if !body.is_empty() {
                    if !note.body.trim().is_empty() {
                        note.body.push_str("\n\n");
                    }
                    note.body.push_str(body);
                    note.body.push('\n');
                }
            }
            if let Some(sidecar) = sidecar {
                // The sidecar records which PDF its quadpoints were authored against; a
                // freshly created target sidecar must inherit that, or a later re-anchor
                // check has nothing to compare against.
                if annots.pdf_hash.is_none() && !into_had_annots {
                    annots.pdf_hash = sidecar.pdf_hash.clone();
                }
                for a in sidecar.annotations {
                    annots.upsert(a);
                }
            }
        }

        // Edges that pointed at a merged-away key now point at the target; a self-edge that
        // results (the two duplicates related to each other) is dropped.
        for r in note.frontmatter.relations.iter_mut() {
            if other_keys.contains(&r.target) {
                r.target = into.to_string();
            }
        }
        note.frontmatter.relations.retain(|r| r.target != into);
        dedupe_relations(&mut note.frontmatter.relations);
        note.frontmatter
            .related
            .retain(|k| k != into && !other_keys.contains(k));

        if fields_changed {
            self.edit_fields(into, &fields)?;
        }
        self.write_note(into, &note)?;
        if !annots.annotations.is_empty() {
            annots.key = into.to_string();
            self.write_annotations(&annots)?;
        }

        for other in &others {
            // Child notes and the AI sidecar live outside the note file; carry them over
            // instead of orphaning them.
            let src_dir = self.child_note_dir(other);
            if src_dir.is_dir() {
                let dest_dir = self.child_note_dir(into);
                fs::create_dir_all(&dest_dir).map_err(|e| BibError::io(&dest_dir, e))?;
                for ent in fs::read_dir(&src_dir).map_err(|e| BibError::io(&src_dir, e))? {
                    let ent = ent.map_err(|e| BibError::io(&src_dir, e))?;
                    let mut dest = dest_dir.join(ent.file_name());
                    if dest.exists() {
                        let name = ent.file_name().to_string_lossy().into_owned();
                        dest = dest_dir.join(format!("{other}-{name}"));
                    }
                    fs::rename(ent.path(), &dest).map_err(|e| BibError::io(&dest, e))?;
                }
                let _ = fs::remove_dir_all(&src_dir);
            }
            let ai_src = self.ai_path(other);
            if ai_src.is_file() {
                let ai_dest = self.ai_path(into);
                if ai_dest.exists() {
                    let _ = fs::remove_file(&ai_src);
                } else {
                    ensure_parent(&ai_dest)?;
                    fs::rename(&ai_src, &ai_dest).map_err(|e| BibError::io(&ai_dest, e))?;
                }
            }
            let _ = fs::remove_file(self.entry_path(other));
            let _ = fs::remove_file(self.note_path(other));
            let _ = fs::remove_file(self.annot_path(other));
        }

        self.repoint_references(&other_keys, into)?;

        // Replace merged keys in every collection (deduped, order preserved).
        for slug in self.collection_slugs()? {
            let mut coll = self.load_collection(&slug)?;
            let before = coll.keys.clone();
            let mut seen = HashSet::new();
            coll.keys = coll
                .keys
                .into_iter()
                .map(|k| {
                    if others.iter().any(|o| o.as_str() == k) {
                        into.to_string()
                    } else {
                        k
                    }
                })
                .filter(|k| seen.insert(k.clone()))
                .collect();
            if coll.keys != before {
                self.save_collection(&slug, &coll)?;
            }
        }

        self.regenerate_library_yml()?;
        Ok(())
    }

    /// Change an entry's citation key from `old` to `new`: the entry file (and the key inside
    /// it), its note, child notes, annotation and AI sidecars, its place in every collection,
    /// and every relation, `related:` list and book-part link that names it. Regenerates
    /// `library.yml`; the search index is derived, so the caller reindexes.
    ///
    /// Typst documents that cite `@old` are not edited — they're the writer's own files; see
    /// [`Library::documents_citing`] to find them. Refuses a `new` that is not a valid key
    /// ([`crate::key::key_problem`]) or that another entry already has. Everything is read
    /// before the first write, and the old entry file is removed last, so a failure part-way
    /// leaves the entry under both keys rather than under neither.
    pub fn rename_key(&self, old: &str, new: &str) -> Result<()> {
        if old == new {
            return Ok(());
        }
        if let Some(problem) = crate::key::key_problem(new) {
            return Err(BibError::BadKey {
                message: problem.to_string(),
            });
        }
        let existing = self.existing_keys()?;
        if existing.contains(new) {
            return Err(BibError::BadKey {
                message: format!("Another entry already has the key “{new}”."),
            });
        }
        let parsed = self.load_entry(old)?;
        let annots = self.load_annotations(old)?;
        let text = entry::serialize_entry_as(&parsed.entry, new)?;
        // Validate before writing, as `edit_fields` does.
        entry::parse_single(&text, &self.entry_path(new))?;

        let new_path = self.entry_path(new);
        ensure_parent(&new_path)?;
        crate::util::write_atomic(&new_path, text).map_err(|e| BibError::io(&new_path, e))?;

        let move_path = |from: PathBuf, to: PathBuf| -> Result<()> {
            if from.exists() {
                ensure_parent(&to)?;
                fs::rename(&from, &to).map_err(|e| BibError::io(&to, e))?;
            }
            Ok(())
        };
        move_path(self.note_path(old), self.note_path(new))?;
        move_path(self.child_note_dir(old), self.child_note_dir(new))?;
        move_path(self.ai_path(old), self.ai_path(new))?;
        if let Some(mut sidecar) = annots {
            sidecar.key = new.to_string();
            self.write_annotations(&sidecar)?;
            let old_annots = self.annot_path(old);
            fs::remove_file(&old_annots).map_err(|e| BibError::io(&old_annots, e))?;
        }

        for slug in self.collection_slugs()? {
            let mut coll = self.load_collection(&slug)?;
            if coll.keys.iter().any(|k| k == old) {
                for k in coll.keys.iter_mut() {
                    if k == old {
                        *k = new.to_string();
                    }
                }
                self.save_collection(&slug, &coll)?;
            }
        }

        let old_path = self.entry_path(old);
        fs::remove_file(&old_path).map_err(|e| BibError::io(&old_path, e))?;
        self.repoint_references(&[old.to_string()], new)?;
        self.regenerate_library_yml()?;
        Ok(())
    }

    /// The Typst documents of every project (`projects/*.yml`) that cite `key`, for warning
    /// before a key changes. A document that can't be read is skipped.
    pub fn documents_citing(&self, key: &str) -> Result<Vec<PathBuf>> {
        let usage = self.scan_usage()?;
        let mut found: Vec<PathBuf> = usage
            .by_key
            .get(key)
            .map(|uses| uses.iter().map(|(_, path)| PathBuf::from(path)).collect())
            .unwrap_or_default();
        found.dedup();
        Ok(found)
    }

    /// Re-point every record's references to any of `from` (a merged-away key) at `to`: typed
    /// relation targets on every note and node, legacy `related` lists, and a book-part's
    /// `derived_from_book`. Unparseable records are skipped, as in `strip_all_edges_to`.
    fn repoint_references(&self, from: &[String], to: &str) -> Result<()> {
        let key_set = self.existing_keys()?;
        let mut host_ids: Vec<String> = self.keys_sorted()?;
        for slug in self.node_slugs()? {
            if !key_set.contains(&slug) {
                host_ids.push(slug);
            }
        }
        for id in &host_ids {
            let Ok(Some(mut host)) = self.load_host_existing(id) else {
                continue;
            };
            let mut changed = false;
            for r in host.relations_mut().iter_mut() {
                if from.contains(&r.target) {
                    r.target = to.to_string();
                    changed = true;
                }
            }
            if let RelationHost::Note { note, .. } = &mut host {
                if note.frontmatter.related.iter().any(|k| from.contains(k)) {
                    for k in note.frontmatter.related.iter_mut() {
                        if from.contains(k) {
                            *k = to.to_string();
                        }
                    }
                    let mut seen = HashSet::new();
                    note.frontmatter
                        .related
                        .retain(|k| k != id && seen.insert(k.clone()));
                    changed = true;
                }
                if note
                    .frontmatter
                    .derived_from_book
                    .as_ref()
                    .is_some_and(|b| from.contains(b))
                {
                    note.frontmatter.derived_from_book = Some(to.to_string());
                    changed = true;
                }
            }
            if changed {
                // A host that was the target itself must not end up with an edge to itself.
                host.relations_mut().retain(|r| r.target != *id);
                dedupe_relations(host.relations_mut());
                self.save_host(&host)?;
            }
        }
        Ok(())
    }

    /// Add entries with freshly generated, collision-free citation keys. Writes each
    /// `entries/<key>.yml` and regenerates `library.yml`. Returns the assigned keys.
    pub fn add_entries(&self, entries: &[hayagriva::Entry]) -> Result<Vec<String>> {
        let mut existing = self.existing_keys()?;
        let mut assigned = Vec::with_capacity(entries.len());

        // Two passes: derive every key and serialize every entry first, and only then write.
        // Writing inside the loop meant an unkeyable (or unserializable) entry part-way through
        // a batch left the ones before it on disk, un-indexed, with the call reporting failure.
        let mut pending: Vec<(String, String)> = Vec::with_capacity(entries.len());
        for e in entries {
            let family = entry::family_name(e);
            let year = entry::year(e);
            let title = entry::title_string(e);
            let base = key::generate_base_key(family.as_deref(), year, title.as_deref())?;
            let assigned_key = key::assign_key(&base, &existing);
            existing.insert(assigned_key.clone());
            let text = entry::serialize_entry_as(e, &assigned_key)?;
            pending.push((assigned_key, text));
        }
        for (assigned_key, text) in pending {
            let path = self.entry_path(&assigned_key);
            ensure_parent(&path)?;
            crate::util::write_atomic(&path, text).map_err(|e| BibError::io(&path, e))?;
            assigned.push(assigned_key);
        }

        self.regenerate_library_yml()?;
        Ok(assigned)
    }

    /// Regenerate the committed, Typst-consumable `library.yml` from `entries/`. Entries
    /// are concatenated in ascending-key order into one canonical Hayagriva document.
    /// Deterministic: same inputs always yield byte-identical output. `entries/` always
    /// wins — this never reads `library.yml` back.
    pub fn regenerate_library_yml(&self) -> Result<()> {
        let keys = self.keys_sorted()?;
        let mut lib = HLibrary::new();
        for key in &keys {
            let parsed = self.load_entry(key)?;
            lib.push(&parsed.entry);
        }
        let yaml = if lib.is_empty() {
            String::new()
        } else {
            hayagriva::io::to_yaml_str(&lib).map_err(|e| BibError::Yaml {
                path: self.library_yml_path(),
                message: e.to_string(),
            })?
        };
        let path = self.library_yml_path();
        crate::util::write_atomic(&path, yaml).map_err(|e| BibError::io(&path, e))?;
        Ok(())
    }

    /// Check the library for structural problems. Never mutates; returns everything found.
    pub fn fsck(&self) -> Result<FsckReport> {
        let mut report = FsckReport::default();
        let keys = self.keys_sorted()?;
        let key_set: HashSet<&String> = keys.iter().collect();

        // Entry files: parse + filename/inner-key agreement.
        for key in &keys {
            match self.load_entry(key) {
                Ok(parsed) => {
                    if entry::has_legacy_location(&parsed.entry) {
                        report.legacy_locations.push(key.clone());
                    }
                }
                Err(BibError::KeyMismatch { inner, file, .. }) => {
                    report.key_filename_mismatches.push((file, inner));
                }
                Err(e) => {
                    report
                        .unparseable_entries
                        .push((self.entry_path(key).display().to_string(), e.to_string()));
                }
            }
        }

        // Node files: parse + filename is a well-formed slug (the node analogue of the entry
        // key/filename check — a node stores no inner slug, so "agreement" is that the
        // filename is itself a valid, reachable slug; see docs/M3-SPEC.md §4).
        for slug in self.node_slugs()? {
            if !is_valid_node_slug(&slug) {
                report.malformed_node_slugs.push(slug.clone());
            }
            if let Err(e) = self.load_node(&slug) {
                report
                    .unparseable_nodes
                    .push((self.node_path(&slug).display().to_string(), e.to_string()));
            }
        }

        // Collections: dangling key references.
        let mut parents: HashMap<String, Option<String>> = HashMap::new();
        for slug in self.collection_slugs()? {
            let collection = match self.load_collection(&slug) {
                Ok(c) => c,
                Err(e) => {
                    report.unreadable.push((
                        self.collection_path(&slug).display().to_string(),
                        e.to_string(),
                    ));
                    continue;
                }
            };
            for key in &collection.keys {
                if !key_set.contains(key) {
                    report
                        .dangling_collection_refs
                        .push((slug.clone(), key.clone()));
                }
            }
            parents.insert(slug.clone(), collection.parent.clone());
        }
        // A parent that doesn't exist, or a cycle (only a hand-edit can make one — the UI's
        // reparenting rejects them).
        for (slug, parent) in &parents {
            let Some(parent) = parent else { continue };
            if !parents.contains_key(parent) {
                report
                    .bad_collection_parents
                    .push((slug.clone(), format!("parent '{parent}' does not exist")));
                continue;
            }
            let mut seen = HashSet::new();
            let mut cur = Some(slug.clone());
            while let Some(c) = cur {
                if !seen.insert(c.clone()) {
                    report
                        .bad_collection_parents
                        .push((slug.clone(), "parent chain forms a cycle".to_string()));
                    break;
                }
                cur = parents.get(&c).cloned().flatten();
            }
        }

        // Attachments: gather every record (from notes), then reconcile with blobs.
        let mut recorded: HashSet<String> = HashSet::new();
        for key in &keys {
            let note = match self.load_note(key) {
                Ok(n) => n,
                Err(e) => {
                    report
                        .unreadable
                        .push((self.note_path(key).display().to_string(), e.to_string()));
                    continue;
                }
            };
            if let Some(note) = note {
                for att in &note.frontmatter.attachments {
                    let hex = strip_hash_prefix(&att.hash);
                    recorded.insert(hex.to_string());
                    if !self.attachment_blob_path(hex).exists() {
                        report
                            .missing_attachments
                            .push((key.clone(), att.hash.clone()));
                    }
                }
                for target in &note.frontmatter.related {
                    if !key_set.contains(target) {
                        report
                            .dangling_references
                            .push((key.clone(), target.clone()));
                    }
                }
                if let Some(book) = &note.frontmatter.derived_from_book {
                    if !key_set.contains(book) {
                        report.dangling_references.push((key.clone(), book.clone()));
                    }
                }
            }
        }
        // Record files whose entry is gone (`add_counterpart_edge` can also create a bare
        // note for a dangling relation target).
        for stem in self.dir_stems(NOTES_DIR, "md")? {
            if !key_set.contains(&stem) {
                report
                    .orphaned_records
                    .push(format!("{NOTES_DIR}/{stem}.md"));
            }
        }
        for stem in self.dir_stems(ANNOTS_DIR, "json")? {
            if !key_set.contains(&stem) {
                report
                    .orphaned_records
                    .push(format!("{ANNOTS_DIR}/{stem}.json"));
            }
        }
        for stem in self.dir_stems(AI_DIR, "yml")? {
            if !key_set.contains(&stem) {
                report.orphaned_records.push(format!("{AI_DIR}/{stem}.yml"));
            }
        }

        let attach_dir = self.root.join(ATTACHMENTS_DIR);
        if attach_dir.is_dir() {
            for entry in fs::read_dir(&attach_dir).map_err(|e| BibError::io(&attach_dir, e))? {
                let entry = entry.map_err(|e| BibError::io(&attach_dir, e))?;
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let name = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                if !recorded.contains(&name) {
                    report.orphaned_attachments.push(name.clone());
                }
                // Hash-mismatch: the blob's bytes must hash to its own filename.
                let bytes = match fs::read(&path) {
                    Ok(b) => b,
                    Err(e) => {
                        report
                            .unreadable
                            .push((path.display().to_string(), e.to_string()));
                        continue;
                    }
                };
                let actual = blake3::hash(&bytes).to_hex().to_string();
                if actual != name {
                    report
                        .hash_mismatched_attachments
                        .push((name, format!("content hashes to {actual}")));
                }
            }
        }

        // Annotation sidecars: parse, filename/inner-key agreement, and pdf_hash linkage.
        for stem in self.dir_stems(ANNOTS_DIR, "json")? {
            let path = self.annot_path(&stem);
            let text = match fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => {
                    report
                        .unreadable
                        .push((path.display().to_string(), e.to_string()));
                    continue;
                }
            };
            let sidecar = match AnnotationSidecar::parse(&text, &path) {
                Ok(s) => s,
                Err(e) => {
                    report
                        .unparseable_annotations
                        .push((path.display().to_string(), e.to_string()));
                    continue;
                }
            };
            if sidecar.key != stem {
                report
                    .annotation_key_mismatches
                    .push((stem.clone(), sidecar.key.clone()));
            }
            if let Some(pdf_hash) = &sidecar.pdf_hash {
                let hex = strip_hash_prefix(pdf_hash);
                let attached: bool = self
                    .load_note(&stem)
                    .ok()
                    .flatten()
                    .map(|note| {
                        note.frontmatter
                            .attachments
                            .iter()
                            .any(|a| strip_hash_prefix(&a.hash) == hex)
                    })
                    .unwrap_or(false);
                if !attached {
                    report
                        .annotation_pdf_unmatched
                        .push((stem.clone(), pdf_hash.clone()));
                }
            }
        }

        // Typed relations: report-only reconciliation (repair is `reconcile_relations(true)`).
        match self.reconcile_relations(false) {
            Ok(r) => report.relations = r,
            Err(e) => report
                .unreadable
                .push(("relations".to_string(), e.to_string())),
        }

        // Projects: document paths that don't resolve to a readable file.
        for slug in self.project_slugs()? {
            let project = match self.load_project(&slug) {
                Ok(p) => p,
                Err(e) => {
                    report.unreadable.push((
                        self.project_path(&slug).display().to_string(),
                        e.to_string(),
                    ));
                    continue;
                }
            };
            for doc in &project.documents {
                if !expand_tilde(doc).is_file() {
                    report
                        .dangling_project_docs
                        .push((slug.clone(), doc.display().to_string()));
                }
            }
        }

        // Child/standalone notes (`docs/NOTES-SPEC.md` Tier 1): malformed ids, unparseable
        // files, and a child-note directory whose parent entry no longer exists.
        for dir_key in self.child_note_dir_keys()? {
            if !key_set.contains(&dir_key) {
                report.orphaned_child_note_dirs.push(dir_key.clone());
            }
            for id in self.child_note_ids(&dir_key)? {
                if !is_valid_note_id(&id) {
                    report
                        .malformed_note_ids
                        .push(format!("{NOTES_DIR}/{dir_key}/{id}.md"));
                }
                if let Err(e) = self.load_child_note(&dir_key, &id) {
                    report.unparseable_notes.push((
                        self.child_note_path(&dir_key, &id).display().to_string(),
                        e.to_string(),
                    ));
                }
            }
        }
        for id in self.standalone_note_ids()? {
            if !is_valid_note_id(&id) {
                report
                    .malformed_note_ids
                    .push(format!("{STANDALONE_NOTES_DIR}/{id}.md"));
            }
            if let Err(e) = self.load_standalone_note(&id) {
                report.unparseable_notes.push((
                    self.standalone_note_path(&id).display().to_string(),
                    e.to_string(),
                ));
            }
        }

        Ok(report)
    }
}

/// Strip a `blake3:` (or any `algo:`) prefix from a content hash, leaving the bare hex
/// used as the on-disk blob filename.
/// Ensure the directory that will hold `path` exists (so writes into a freshly opened or
/// partially-populated library don't fail with "no such file or directory").
fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| BibError::io(parent, e))?;
    }
    Ok(())
}

fn strip_hash_prefix(hash: &str) -> &str {
    hash.split_once(':').map(|(_, hex)| hex).unwrap_or(hash)
}

/// True when `s` has the canonical node-slug shape: non-empty, lowercase ASCII alphanumerics
/// grouped into words joined by single hyphens, with no leading/trailing/double hyphen. This
/// is exactly the shape [`key::node_slug`](crate::key::node_slug) produces (plus its `b`/`c`
/// collision suffixes), so a hand-created node file with spaces or uppercase is flagged.
fn is_valid_node_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Expand a leading `~/` (or bare `~`) in a path using `$HOME`. Any other path is returned
/// unchanged. Kept dependency-free (no `shellexpand`) since this is the only place in the
/// crate that needs it and only the home shorthand matters for project document paths.
fn expand_tilde(path: &Path) -> PathBuf {
    let Some(s) = path.to_str() else {
        return path.to_path_buf();
    };
    let Ok(home) = std::env::var("HOME") else {
        return path.to_path_buf();
    };
    if s == "~" {
        PathBuf::from(home)
    } else if let Some(rest) = s.strip_prefix("~/") {
        PathBuf::from(home).join(rest)
    } else {
        path.to_path_buf()
    }
}

/// The reverse "used in" map produced by [`Library::scan_usage`]: for each citation key, the
/// `(project slug, document path)` pairs that cite it. Derived, never authoritative.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct UsageMap {
    /// `key -> [(project slug, document path), …]`.
    pub by_key: HashMap<String, Vec<(String, String)>>,
    /// `(project slug, path)` documents that could not be read during the scan.
    #[serde(skip)]
    pub unreadable: Vec<(String, PathBuf)>,
}

/// A relation-bearing file: the note backing an entry key, or a node file backing a node
/// slug (`docs/M3-SPEC.md` §3). Abstracts load/mutate/save of a `Vec<Relation>` so the M2
/// edge algorithms (`set_relations`, `reconcile_relations`, …) operate uniformly over the
/// notes ∪ nodes universe without caring which file type backs a given id.
enum RelationHost {
    Note { key: String, note: Box<Note> },
    Node { slug: String, node: Node },
}

impl RelationHost {
    fn relations(&self) -> &Vec<Relation> {
        match self {
            RelationHost::Note { note, .. } => &note.frontmatter.relations,
            RelationHost::Node { node, .. } => &node.frontmatter.relations,
        }
    }

    fn relations_mut(&mut self) -> &mut Vec<Relation> {
        match self {
            RelationHost::Note { note, .. } => &mut note.frontmatter.relations,
            RelationHost::Node { node, .. } => &mut node.frontmatter.relations,
        }
    }
}

/// The edge that `subject`'s target must carry pointing back at `subject`. For an
/// asymmetric predicate this is the inverse predicate as an `inverse: true` edge; for the
/// self-inverse `Related` it is a plain forward edge (symmetric).
fn counterpart(predicate: Predicate, subject: &str) -> Relation {
    Relation {
        predicate: predicate.inverse(),
        target: subject.to_string(),
        inverse: !predicate.is_self_inverse(),
    }
}

/// Normalize a requested forward-edge list for `key`: drop self-links, force `inverse`
/// off, and dedup by `(predicate, target)` identity (first occurrence wins).
fn normalize_forward(key: &str, forward: &[Relation]) -> Vec<Relation> {
    let mut seen: HashSet<(Predicate, String)> = HashSet::new();
    let mut out = Vec::new();
    for r in forward {
        if r.target == key {
            continue;
        }
        if seen.insert((r.predicate, r.target.clone())) {
            out.push(Relation::forward(r.predicate, r.target.clone()));
        }
    }
    out
}

/// Stable ordering for a note's relation list: forward edges before inverse, then by
/// predicate name, then target — so diffs stay minimal across rewrites.
fn sort_relations(relations: &mut [Relation]) {
    relations.sort_by(|a, b| {
        a.inverse
            .cmp(&b.inverse)
            .then_with(|| predicate_key(a.predicate).cmp(predicate_key(b.predicate)))
            .then_with(|| a.target.cmp(&b.target))
    });
}

/// A stable sort key for a predicate (its serialized name).
fn predicate_key(p: Predicate) -> &'static str {
    use Predicate::*;
    match p {
        Cites => "cites",
        CitedBy => "cited-by",
        Critiques => "critiques",
        CritiquedBy => "critiqued-by",
        Reviews => "reviews",
        ReviewedBy => "reviewed-by",
        CommentaryOn => "commentary-on",
        HasCommentary => "has-commentary",
        TranslationOf => "translation-of",
        HasTranslation => "has-translation",
        EditionOf => "edition-of",
        HasEdition => "has-edition",
        Supersedes => "supersedes",
        SupersededBy => "superseded-by",
        RepliesTo => "replies-to",
        RepliedToBy => "replied-to-by",
        Expands => "expands",
        ExpandedBy => "expanded-by",
        Influenced => "influenced",
        InfluencedBy => "influenced-by",
        Authored => "authored",
        AuthoredBy => "authored-by",
        MemberOf => "member-of",
        HasMember => "has-member",
        About => "about",
        DiscussedIn => "discussed-in",
        PartOf => "part-of",
        HasPart => "has-part",
        Related => "related",
    }
}

/// What a relation `target` resolves to (see [`Library::resolve_target`]). A target is
/// polymorphic from M3 on: it may name an entry key or a node slug, or resolve to neither.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// An existing `entries/<key>.yml`.
    Entry(String),
    /// An existing `nodes/<slug>.md`.
    Node(String),
    /// Resolves to neither an entry nor a node (a broken edge; `fsck` warns).
    Dangling(String),
}

impl Target {
    /// The underlying identifier string, regardless of what it resolved to.
    pub fn id(&self) -> &str {
        match self {
            Target::Entry(s) | Target::Node(s) | Target::Dangling(s) => s,
        }
    }
}

/// The result of [`Library::reconcile_relations`]. Empty means every relation host's
/// maintained edges already match the forward edges that are the source of truth.
#[derive(Debug, Default)]
pub struct RelationReconcile {
    /// `(host id, predicate, target)` — a maintained edge that should exist but didn't.
    pub missing: Vec<(String, Predicate, String)>,
    /// `(host id, predicate, target)` — an `inverse` edge with no forward edge behind it.
    pub orphaned: Vec<(String, Predicate, String)>,
    /// `(host id, predicate, target)` — a forward edge whose target resolves to neither an
    /// entry nor a node.
    pub dangling_targets: Vec<(String, Predicate, String)>,
}

impl RelationReconcile {
    pub fn is_clean(&self) -> bool {
        self.missing.is_empty() && self.orphaned.is_empty() && self.dangling_targets.is_empty()
    }
}

/// What [`Library::delete_entry`] removed or touched. Paths are under the library root.
#[derive(Debug, Default)]
pub struct DeleteReport {
    /// The entry file and any sidecars (note, annotations, AI) that were removed.
    pub files_removed: Vec<PathBuf>,
    /// How many other hosts (notes/nodes) had an edge to the deleted key stripped.
    pub relations_cleared: usize,
    /// Collection slugs the key was removed from.
    pub collections_updated: Vec<String>,
    /// Attachment blobs garbage-collected (no surviving note referenced them).
    pub blobs_removed: Vec<PathBuf>,
}

/// The result of [`Library::fsck`]. Empty means the library is structurally clean.
#[derive(Debug, Default)]
pub struct FsckReport {
    /// `(collection slug, referenced key that has no entry)`.
    pub dangling_collection_refs: Vec<(String, String)>,
    /// `(filename key, disagreeing inner key)`.
    pub key_filename_mismatches: Vec<(String, String)>,
    /// `(entry path, parse error)`.
    pub unparseable_entries: Vec<(String, String)>,
    /// `(node path, parse error)`.
    pub unparseable_nodes: Vec<(String, String)>,
    /// Node filenames that are not a well-formed slug (lowercase alphanumerics joined by
    /// single hyphens) — so they can't serve as a reachable relation target.
    pub malformed_node_slugs: Vec<String>,
    /// `(entry key, attachment hash with no blob present)`.
    pub missing_attachments: Vec<(String, String)>,
    /// Blob filenames in `attachments/` with no record referencing them.
    pub orphaned_attachments: Vec<String>,
    /// `(blob filename, detail)` where the blob's bytes do not hash to its name.
    pub hash_mismatched_attachments: Vec<(String, String)>,
    /// `(annotation path, parse error)`.
    pub unparseable_annotations: Vec<(String, String)>,
    /// `(filename key, disagreeing inner key)` for annotation sidecars.
    pub annotation_key_mismatches: Vec<(String, String)>,
    /// `(entry key, pdf_hash)` where a sidecar's `pdf_hash` matches no attachment recorded
    /// for that entry.
    pub annotation_pdf_unmatched: Vec<(String, String)>,
    /// Typed-relation reconciliation findings (desynced inverse edges, dangling targets).
    /// Repaired by [`Library::reconcile_relations`]`(true)`.
    pub relations: RelationReconcile,
    /// `(project slug, document path)` where a project's declared document does not exist.
    pub dangling_project_docs: Vec<(String, String)>,
    /// Keys with a `notes/<key>/` child-note directory but no matching entry
    /// (`docs/NOTES-SPEC.md` Tier 1).
    pub orphaned_child_note_dirs: Vec<String>,
    /// `(note path, parse error)` for a child or standalone note.
    pub unparseable_notes: Vec<(String, String)>,
    /// Paths of child/standalone note files whose filename stem isn't a well-formed note id.
    pub malformed_note_ids: Vec<String>,
    /// `(path, error)` for any other record that could not be read or parsed — a note, a
    /// collection, a project, an annotation file or a blob. `fsck` reports these and keeps
    /// going; it used to abort at the first one, so a single corrupt file meant no report.
    pub unreadable: Vec<(String, String)>,
    /// Record files (`notes/<key>.md`, `annots/<key>.json`, `ai/<key>.yml`) for a key that has
    /// no entry.
    pub orphaned_records: Vec<String>,
    /// `(collection slug, detail)`: a `parent` that doesn't exist, or a parent cycle.
    pub bad_collection_parents: Vec<(String, String)>,
    /// `(entry key, target)`: a legacy `related` entry or `derived_from_book` naming a key
    /// with no entry.
    pub dangling_references: Vec<(String, String)>,
    /// Entries whose place of publication is still a top-level `location:` (where older
    /// versions wrote it) instead of `publisher.location` — citation styles never see it.
    /// Opening the entry and saving its Location field moves it.
    pub legacy_locations: Vec<String>,
}

impl FsckReport {
    pub fn is_clean(&self) -> bool {
        self.problem_count() == 0
    }

    pub fn problem_count(&self) -> usize {
        self.dangling_collection_refs.len()
            + self.key_filename_mismatches.len()
            + self.unparseable_entries.len()
            + self.unparseable_nodes.len()
            + self.malformed_node_slugs.len()
            + self.missing_attachments.len()
            + self.orphaned_attachments.len()
            + self.hash_mismatched_attachments.len()
            + self.unparseable_annotations.len()
            + self.annotation_key_mismatches.len()
            + self.annotation_pdf_unmatched.len()
            + self.relations.missing.len()
            + self.relations.orphaned.len()
            + self.relations.dangling_targets.len()
            + self.dangling_project_docs.len()
            + self.orphaned_child_note_dirs.len()
            + self.unparseable_notes.len()
            + self.malformed_note_ids.len()
            + self.unreadable.len()
            + self.orphaned_records.len()
            + self.bad_collection_parents.len()
            + self.dangling_references.len()
            + self.legacy_locations.len()
    }
}

/// Dice's coefficient over character bigrams — a cheap, dependency-free string-similarity
/// measure good at catching typos and minor punctuation/subtitle differences between two
/// already-folded titles. 1.0 for identical strings, 0.0 for no shared bigrams; falls back to
/// exact-equality for strings too short to have any bigrams (single characters).
fn title_dice_similarity(a: &str, b: &str) -> f64 {
    let bigrams = |s: &str| -> HashSet<(char, char)> {
        let chars: Vec<char> = s.chars().collect();
        chars.windows(2).map(|w| (w[0], w[1])).collect()
    };
    let ba = bigrams(a);
    let bb = bigrams(b);
    if ba.is_empty() || bb.is_empty() {
        return if a == b { 1.0 } else { 0.0 };
    }
    let common = ba.intersection(&bb).count();
    (2.0 * common as f64) / (ba.len() + bb.len()) as f64
}

/// Fold `other`'s frontmatter into `into`, keeping `into`'s value wherever both have a
/// single-valued field and unioning the list-valued ones.
fn merge_frontmatter(into: &mut crate::note::NoteFrontmatter, other: crate::note::NoteFrontmatter) {
    for tag in other.tags {
        if !into.tags.contains(&tag) {
            into.tags.push(tag);
        }
    }
    for att in other.attachments {
        if !into.attachments.iter().any(|a| a.hash == att.hash) {
            into.attachments.push(att);
        }
    }
    for k in other.related {
        if !into.related.contains(&k) {
            into.related.push(k);
        }
    }
    into.relations.extend(other.relations);
    for t in other.tasks {
        if !into.tasks.contains(&t) {
            into.tasks.push(t);
        }
    }
    for (k, v) in other.custom_fields {
        into.custom_fields.entry(k).or_insert(v);
    }
    for (k, v) in other.record {
        into.record.entry(k).or_insert(v);
    }
    into.read_status = into.read_status.or(other.read_status);
    into.rating = into.rating.or(other.rating);
    into.progress = into.progress.or(other.progress);
    into.page_label_override = into.page_label_override.or(other.page_label_override);
    // Earliest "added" date wins (ISO strings sort chronologically); keep any read date.
    into.date_added = match (into.date_added.take(), other.date_added) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    into.date_read = into.date_read.take().or(other.date_read);
    if into.cite.short.is_none() {
        into.cite.short = other.cite.short;
    }
    if into.cite.preferred_style.is_none() {
        into.cite.preferred_style = other.cite.preferred_style;
    }
    if into.derived_from_book.is_none() {
        into.derived_from_book = other.derived_from_book;
        into.derived_from_role = other.derived_from_role;
    }
}

/// Drop repeated `(predicate, target, inverse)` edges, keeping first-occurrence order.
fn dedupe_relations(rels: &mut Vec<Relation>) {
    let mut seen = HashSet::new();
    rels.retain(|r| seen.insert((r.predicate, r.target.clone(), r.inverse)));
}

#[cfg(test)]
mod fuzzy_duplicate_tests {
    use super::title_dice_similarity;

    #[test]
    fn identical_titles_score_one() {
        assert_eq!(
            title_dice_similarity("the abolition of man", "the abolition of man"),
            1.0
        );
    }

    #[test]
    fn minor_typo_scores_high() {
        // "abolision" vs "abolition" — a single transposed/misspelled letter.
        let sim = title_dice_similarity("the abolision of man", "the abolition of man");
        assert!(sim >= 0.82, "expected >= 0.82, got {sim}");
    }

    #[test]
    fn unrelated_titles_score_low() {
        let sim = title_dice_similarity("the abolition of man", "war and peace");
        assert!(sim < 0.5, "expected < 0.5, got {sim}");
    }
}
