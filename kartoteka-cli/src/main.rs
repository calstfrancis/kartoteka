//! `kartoteka` — the headless command surface. Thin orchestration over the `fond-*`
//! crates; reusable logic lives in those crates, not here (`docs/ARCHITECTURE.md` §2).

use std::error::Error;
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use fond_bib::entry;
use fond_bib::{FsckReport, ImportReport, Library};
use fond_vault::{Identity, Vault};

type CliResult<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(
    name = "kartoteka",
    version,
    about = "Plain-file reference manager and PDF library"
)]
struct Cli {
    /// Path to the library root.
    #[arg(long, short = 'L', global = true, default_value = ".")]
    library: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new library (layout + git repo) at PATH (or --library).
    Init {
        /// Where to create the library; defaults to --library.
        path: Option<PathBuf>,
    },
    /// Add one or more entries from a Hayagriva YAML snippet (--file or stdin). Keys are
    /// generated automatically; the snippet's keys are treated as placeholders.
    Add {
        /// Read the snippet from this file instead of stdin.
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Delete an entry and everything derived from or pointing at it: its note,
    /// annotations, AI sidecar, relation edges on other records, collection membership,
    /// and any attachment blob no other entry still references.
    Delete {
        /// Citation key to delete.
        key: String,
        /// Skip the confirmation prompt.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// List entries.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Show a single entry (and its note, if any).
    Show {
        key: String,
        #[arg(long)]
        json: bool,
    },
    /// Import entries from a reference-manager export: BetterBibTeX/BibLaTeX `.bib`, RIS
    /// (`.ris`, from Zotero, Mendeley, EndNote or a publisher), or CSL-JSON (`.json`). The kind is
    /// chosen by file extension. Citation keys are preserved where the file has them (`.bib`,
    /// and CSL-JSON with Better BibTeX keys); RIS entries get new keys. Anything already in the
    /// library (same key, DOI or ISBN) is skipped. Prints a report of what did not map cleanly.
    Import {
        /// Path to the file to import.
        #[arg(long = "from-bibtex", visible_alias = "from")]
        from_bibtex: PathBuf,
        /// Overwrite entries whose key already exists (default: skip and report).
        #[arg(long)]
        overwrite: bool,
        /// Do not hash and copy referenced attachment files.
        #[arg(long)]
        no_attachments: bool,
        /// Resolve relative attachment paths against this directory.
        #[arg(long)]
        attachment_base: Option<PathBuf>,
        /// Augment with a Zotero zotero.sqlite: import collections and notes, matching
        /// items to entries by DOI then title+year.
        #[arg(long = "zotero-db")]
        zotero_db: Option<PathBuf>,
    },
    /// Acquire an entry from a DOI, arXiv id, ISBN, or a BibTeX file. A fresh citation key
    /// is generated. Network is used for --doi/--arxiv/--isbn.
    Acquire {
        /// DOI to look up (e.g. 10.1000/xyz or https://doi.org/10.1000/xyz).
        #[arg(long, conflicts_with_all = ["arxiv", "isbn", "bibtex_file"])]
        doi: Option<String>,
        /// arXiv id to look up (e.g. 2103.12345).
        #[arg(long, conflicts_with_all = ["isbn", "bibtex_file"])]
        arxiv: Option<String>,
        /// ISBN to look up (via OpenLibrary).
        #[arg(long, conflicts_with = "bibtex_file")]
        isbn: Option<String>,
        /// Add from a local BibTeX file instead (offline).
        #[arg(long)]
        bibtex_file: Option<PathBuf>,
    },
    /// Drop a PDF in and get a populated entry: identify it (--doi/--arxiv/--isbn, else
    /// sniff a DOI or metadata from the PDF), then attach the PDF to the resulting entry.
    /// Uses PDFium for sniffing and page count.
    AddPdf {
        /// Path to the PDF.
        path: PathBuf,
        #[arg(long, conflicts_with_all = ["arxiv", "isbn", "key"])]
        doi: Option<String>,
        #[arg(long, conflicts_with_all = ["isbn", "key"])]
        arxiv: Option<String>,
        #[arg(long, conflicts_with = "key")]
        isbn: Option<String>,
        /// Attach to an existing entry with this key instead of acquiring a new one.
        #[arg(long)]
        key: Option<String>,
    },
    /// Import an EPUB: read its embedded (OPF) metadata, enrich via an ISBN lookup when the
    /// EPUB carries one (falling back to the OPF fields offline), then attach the .epub to the
    /// resulting entry.
    AddEpub {
        /// Path to the .epub.
        path: PathBuf,
        /// Use this ISBN for the lookup instead of the one embedded in the EPUB.
        #[arg(long)]
        isbn: Option<String>,
        /// Attach to an existing entry with this key instead of creating one.
        #[arg(long)]
        key: Option<String>,
    },
    /// Render a collection as a formatted reference list.
    Bib {
        /// Collection slug (the collections/<slug>.yml basename).
        #[arg(required_unless_present = "all", conflicts_with = "all")]
        collection: Option<String>,
        /// Render every entry in the library instead of one collection.
        #[arg(long)]
        all: bool,
        /// Style name (see `kartoteka styles`): sbl, chicago-notes, turabian, apa, … or a CSL
        /// id.
        #[arg(long, default_value = "sbl")]
        style: String,
        /// Use a CSL style file instead of a built-in / archived style.
        #[arg(long)]
        style_file: Option<PathBuf>,
        /// Emit HTML instead of plain text.
        #[arg(long)]
        html: bool,
    },
    /// List the citation styles `--style` accepts, optionally only those matching FILTER.
    Styles {
        /// Only show styles whose name or title contains this text (e.g. `turabian`).
        filter: Option<String>,
    },
    /// Emit a Typst annotated bibliography: each rendered reference paired with its note.
    AnnotatedBib {
        /// Collection slug.
        #[arg(required_unless_present = "all", conflicts_with = "all")]
        collection: Option<String>,
        /// Use every entry in the library instead of one collection.
        #[arg(long)]
        all: bool,
        /// Style name or CSL id (see `kartoteka styles`).
        #[arg(long, default_value = "sbl")]
        style: String,
        /// Use a CSL style file instead of a built-in / archived style.
        #[arg(long)]
        style_file: Option<PathBuf>,
        /// Write the .typ to this file instead of stdout.
        #[arg(long, short)]
        output: Option<PathBuf>,
        /// Overwrite --output if it already exists.
        #[arg(long)]
        force: bool,
    },
    /// Regenerate library.yml and the search index fully from the files. If PDFium is
    /// available, present PDF attachments are indexed too.
    Reindex,
    /// Full-text search over metadata, notes, annotations, and PDF text. Field scoping:
    /// author: title: tag: type: year:  (e.g. `kartoteka search author:cone tag:christology`).
    /// Whole words only (`cone`, not `con`). Exits 1 when nothing matches, like grep.
    Search {
        #[arg(required = true)]
        query: Vec<String>,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Show the annotations recorded for an entry.
    Annots {
        key: String,
        #[arg(long, conflicts_with = "typst")]
        json: bool,
        /// Print them as Typst to paste into a document: each highlight a block quote cited
        /// `@key[p. N]` (the printed page number when the PDF has one), your comments after.
        #[arg(long)]
        typst: bool,
    },
    /// Extract the text layer from an entry's PDF attachment (needs PDFium; set
    /// PDFIUM_LIB_PATH if it is not on the system library path).
    PdfText { key: String },
    /// Import highlights/underlines/strikeouts embedded in an entry's PDF into its
    /// annotation sidecar (annots/<key>.json). Idempotent; needs PDFium.
    ImportAnnots { key: String },
    /// Export an entry's sidecar highlights into a copy of its PDF. Needs PDFium.
    ExportAnnots {
        key: String,
        /// Where to write the annotated PDF.
        #[arg(long, short)]
        output: PathBuf,
        /// Overwrite --output if it already exists.
        #[arg(long)]
        force: bool,
    },
    /// Rename stored attachments to a human-readable "Author Year - Title.ext" name built
    /// from citation info, for attachments filed under an old download name (before this
    /// naming existed, or before the entry was identified). An entry with no usable
    /// author/title yet is left alone. Defaults to every entry in the library.
    RenameAttachments {
        /// Rename only this entry's attachments instead of the whole library.
        key: Option<String>,
        /// Report what would be renamed without writing anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Change an entry's citation key, moving its note, child notes and sidecars and
    /// updating collections and relations. Typst documents that cite the old key are listed,
    /// not edited.
    RenameKey { old: String, new: String },
    /// Check the library for structural problems. Exits non-zero if any are found.
    Fsck,
    /// Show git working-tree status.
    Status,
    /// Stage every change in the library — new, modified and deleted files, honouring
    /// .gitignore — and commit.
    Commit {
        #[arg(short, long)]
        message: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Reject a citation key that could name a path outside the library (`../x`, `a/b`), since
/// keys are joined straight into file paths.
fn check_key(key: &str) -> CliResult<()> {
    if key.is_empty()
        || key.contains(['/', '\\', '\0'])
        || key.starts_with('.')
        || key.contains("..")
    {
        return Err(format!("'{key}' is not a valid citation key").into());
    }
    Ok(())
}

/// Refuse to silently overwrite an existing output file.
fn check_output(path: &std::path::Path, force: bool) -> CliResult<()> {
    if path.exists() && !force {
        return Err(format!(
            "{} already exists; pass --force to overwrite it",
            path.display()
        )
        .into());
    }
    Ok(())
}

fn run(cli: Cli) -> CliResult<ExitCode> {
    match cli.command {
        Command::Init { path } => {
            let target = path.unwrap_or_else(|| cli.library.clone());
            std::fs::create_dir_all(&target)?;
            Library::init(&target)?;
            Vault::init(&target)?;
            println!("Initialised library at {}", target.display());
            Ok(ExitCode::SUCCESS)
        }

        Command::Add { file } => {
            let input = match file {
                Some(path) => std::fs::read_to_string(&path)?,
                None => {
                    let mut buf = String::new();
                    std::io::stdin().read_to_string(&mut buf)?;
                    buf
                }
            };
            let library = Library::open(&cli.library)?;
            let keys = library.add_from_yaml(&input)?;
            for key in &keys {
                println!("added {key}");
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::Delete { key, yes } => {
            check_key(&key)?;
            let library = Library::open(&cli.library)?;
            if !library.existing_keys()?.contains(&key) {
                return Err(format!("no entry with key '{key}'").into());
            }
            if !yes {
                // No terminal to ask on (cron, a closed pipe, </dev/null): refuse rather than
                // treat EOF as "no" and exit 0, which made `delete foo && next-step` proceed
                // as though the entry were gone. An irreversible command needs an explicit --yes.
                if !std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                    return Err(
                        "refusing to delete without confirmation: stdin is not a terminal; pass --yes"
                            .into(),
                    );
                }
                print!("Delete '{key}' and its note, relations, and collection membership? [y/N] ");
                std::io::Write::flush(&mut std::io::stdout())?;
                let mut answer = String::new();
                std::io::stdin().read_line(&mut answer)?;
                if !matches!(answer.trim(), "y" | "Y" | "yes") {
                    eprintln!("Cancelled — nothing was deleted.");
                    return Ok(ExitCode::FAILURE);
                }
            }
            let report = library.delete_entry(&key)?;
            println!(
                "Deleted {key}: {} file(s) removed, {} record(s) unlinked, {} collection(s) updated, {} blob(s) freed",
                report.files_removed.len(),
                report.relations_cleared,
                report.collections_updated.len(),
                report.blobs_removed.len()
            );
            reindex_after_change(&cli.library, &library);
            Ok(ExitCode::SUCCESS)
        }

        Command::List { json } => {
            let library = Library::open(&cli.library)?;
            let keys = library.keys_sorted()?;
            if json {
                let mut items = Vec::new();
                for key in &keys {
                    let Ok(parsed) = library.load_entry(key) else {
                        eprintln!(
                            "warning: skipping unreadable entry '{key}' (run `kartoteka fsck`)"
                        );
                        continue;
                    };
                    items.push(serde_json::json!({
                        "key": key,
                        "title": entry::title_string(&parsed.entry),
                        "author": entry::family_name(&parsed.entry),
                        "year": entry::year(&parsed.entry),
                    }));
                }
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                for key in &keys {
                    let Ok(parsed) = library.load_entry(key) else {
                        eprintln!(
                            "warning: skipping unreadable entry '{key}' (run `kartoteka fsck`)"
                        );
                        continue;
                    };
                    let title = entry::title_string(&parsed.entry).unwrap_or_default();
                    let author = entry::family_name(&parsed.entry).unwrap_or_default();
                    let year = entry::year(&parsed.entry)
                        .map(|y| y.to_string())
                        .unwrap_or_default();
                    println!("{key}\t{author}\t{year}\t{title}");
                }
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::Show { key, json } => {
            check_key(&key)?;
            let library = Library::open(&cli.library)?;
            let raw = library.read_entry_raw(&key)?;
            let note = library.load_note(&key)?;
            if json {
                let value = serde_json::json!({
                    "key": key,
                    "yaml": raw,
                    "note": note.as_ref().map(|n| serde_json::json!({
                        "frontmatter": n.frontmatter,
                        "body": n.body,
                    })),
                });
                println!("{}", serde_json::to_string_pretty(&value)?);
            } else {
                print!("{raw}");
                if !raw.ends_with('\n') {
                    println!();
                }
                if let Some(note) = note {
                    println!("\n--- note ---");
                    print!("{}", note.to_text()?);
                }
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::Import {
            from_bibtex,
            overwrite,
            no_attachments,
            attachment_base,
            zotero_db,
        } => {
            let source = std::fs::read_to_string(&from_bibtex)?;
            let library = Library::open(&cli.library)?;
            let extension = from_bibtex
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase);
            if matches!(extension.as_deref(), Some("ris" | "json")) {
                if zotero_db.is_some() {
                    return Err(
                        "--zotero-db goes with a .bib import; RIS and CSL-JSON files \
                                carry no Zotero item ids to match collections against"
                            .into(),
                    );
                }
                let opts = fond_bib::ImportOptions {
                    overwrite,
                    ..Default::default()
                };
                let report = if extension.as_deref() == Some("ris") {
                    library.import_ris(&source, &opts)?
                } else {
                    library.import_csl_json(&source, &opts)?
                };
                print_import(&report);
                reindex_after_change(&cli.library, &library);
                return Ok(ExitCode::SUCCESS);
            }
            let opts = fond_bib::ImportOptions {
                overwrite,
                copy_attachments: !no_attachments,
                attachment_base: attachment_base
                    .or_else(|| from_bibtex.parent().map(|p| p.to_path_buf())),
                zotero_db,
            };
            let report = library.import_bibtex(&source, &opts)?;
            print_import(&report);
            Ok(ExitCode::SUCCESS)
        }

        Command::Acquire {
            doi,
            arxiv,
            isbn,
            bibtex_file,
        } => {
            let library = Library::open(&cli.library)?;
            let keys = acquire_entry(&library, doi, arxiv, isbn, bibtex_file)?;
            if keys.is_empty() {
                return Err("no entries found in the acquired record".into());
            }
            for key in &keys {
                println!("acquired {key}");
            }
            reindex_after_change(&cli.library, &library);
            Ok(ExitCode::SUCCESS)
        }

        Command::AddPdf {
            path,
            doi,
            arxiv,
            isbn,
            key,
        } => {
            let library = Library::open(&cli.library)?;

            // Resolve the entry the PDF belongs to.
            let created = key.is_none();
            let target_key = if let Some(k) = key {
                check_key(&k)?;
                if !library.entry_path(&k).exists() {
                    return Err(format!("no entry '{k}' to attach to").into());
                }
                k
            } else if doi.is_some() || arxiv.is_some() || isbn.is_some() {
                acquire_one(&library, doi, arxiv, isbn)?
            } else {
                identify_pdf(&library, &path)?
            };

            // Page count via PDFium if available; otherwise the record simply omits it.
            let pages = fond_doc::bind_pdfium().ok().and_then(|pdfium| {
                std::fs::read(&path)
                    .ok()
                    .and_then(|bytes| fond_doc::page_count(pdfium, &bytes).ok())
                    .map(|n| n as u32)
            });

            let att = match library.store_attachment(&target_key, &path, pages) {
                Ok(att) => att,
                Err(e) => {
                    // Don't leave the entry we just created sitting there attachment-less.
                    if created {
                        let _ = library.delete_entry(&target_key);
                    }
                    return Err(e.into());
                }
            };
            println!("attached {} to {target_key} ({})", att.filename, att.hash);
            reindex_after_change(&cli.library, &library);
            Ok(ExitCode::SUCCESS)
        }

        Command::AddEpub { path, isbn, key } => {
            let library = Library::open(&cli.library)?;

            let created = key.is_none();
            let target_key = if let Some(k) = key {
                check_key(&k)?;
                if !library.entry_path(&k).exists() {
                    return Err(format!("no entry '{k}' to attach to").into());
                }
                k
            } else {
                let yaml = identify_epub(&path, isbn.as_deref())?;
                let keys = library.add_from_yaml(&yaml)?;
                keys.into_iter()
                    .next()
                    .ok_or("the EPUB produced no entry")?
            };

            // EPUBs have no page count in our model; the record simply omits it.
            let att = match library.store_attachment(&target_key, &path, None) {
                Ok(att) => att,
                Err(e) => {
                    if created {
                        let _ = library.delete_entry(&target_key);
                    }
                    return Err(e.into());
                }
            };
            println!("attached {} to {target_key} ({})", att.filename, att.hash);
            reindex_after_change(&cli.library, &library);
            Ok(ExitCode::SUCCESS)
        }

        Command::Bib {
            collection,
            all,
            style,
            style_file,
            html,
        } => {
            let library = Library::open(&cli.library)?;
            let csl = load_style(&style, style_file.as_deref())?;
            let format = if html {
                fond_bib::BufWriteFormat::Html
            } else {
                fond_bib::BufWriteFormat::Plain
            };
            let rendered = match (&collection, all) {
                (Some(slug), false) => library.bibliography_for_collection(slug, &csl, format)?,
                _ => library.bibliography_for_all(&csl, format)?,
            };
            for item in &rendered {
                println!("{}\n", item.text);
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::Styles { filter } => {
            let choices = match filter.as_deref() {
                Some(f) => fond_bib::suggest_styles(f),
                None => fond_bib::style_choices(),
            };
            if choices.is_empty() {
                eprintln!("no style matches that");
                return Ok(ExitCode::from(1));
            }
            for c in &choices {
                println!("{:<42} {}", c.name, c.label);
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::AnnotatedBib {
            collection,
            all,
            style,
            style_file,
            output,
            force,
        } => {
            let library = Library::open(&cli.library)?;
            let csl = load_style(&style, style_file.as_deref())?;
            let typ = match (&collection, all) {
                (Some(slug), false) => library.annotated_bibliography_typ(slug, &csl)?,
                _ => library.annotated_bibliography_typ_for_all(&csl)?,
            };
            match output {
                Some(path) => {
                    check_output(&path, force)?;
                    std::fs::write(&path, typ)?;
                    println!("Wrote {}", path.display());
                }
                None => print!("{typ}"),
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::Reindex => {
            let library = Library::open(&cli.library)?;
            library.regenerate_library_yml()?;

            let pdfium_available = fond_doc::bind_pdfium().is_ok();
            let index_dir = cli.library.join(".kartoteka").join("index");
            rebuild_index(&library, &index_dir, true)?;
            let n = library.keys_sorted()?.len();
            let pdf_note = if pdfium_available {
                ""
            } else {
                " (PDFium unavailable — PDF text not indexed)"
            };
            println!("Regenerated library.yml and search index ({n} entries){pdf_note}");
            Ok(ExitCode::SUCCESS)
        }

        Command::Search { query, limit, json } => {
            let index_dir = cli.library.join(".kartoteka").join("index");
            if !index_dir.exists() {
                return Err("no search index yet — run `kartoteka reindex` first".into());
            }
            let index = fond_index::SearchIndex::open(&index_dir)?;
            let hits = index.search(&query.join(" "), limit)?;
            if json {
                let items: Vec<_> = hits
                    .iter()
                    .map(|h| {
                        serde_json::json!({
                            "kind": h.kind, "key": h.key, "score": h.score,
                            "title": h.title, "author": h.author, "year": h.year,
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else if hits.is_empty() {
                println!("no matches");
            } else {
                for h in &hits {
                    println!(
                        "{:.2}\t{}\t{}\t{}\t{}",
                        h.score, h.key, h.author, h.year, h.title
                    );
                }
            }
            // grep convention: a scripted `search && …` can tell "found" from "nothing".
            Ok(if hits.is_empty() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }

        Command::Annots { key, json, typst } => {
            check_key(&key)?;
            let library = Library::open(&cli.library)?;
            match library.load_annotations(&key)? {
                None => {
                    if json {
                        println!("null");
                    } else {
                        println!("no annotations for {key}");
                    }
                }
                Some(sidecar) => {
                    if json {
                        print!("{}", sidecar.to_json()?);
                    } else {
                        // Best-effort: resolve the PDF's own printed page numbers (native
                        // /PageLabels, or a manual page-label-override on the note) the same
                        // way the GUI reader does, so `p7` here matches what it shows.
                        // Silently falls back to the raw page number if the PDF blob isn't
                        // present or PDFium can't be loaded — this command works fine either
                        // way, unlike `pdf-text`/`import-annots`, which need the PDF itself.
                        let page_labels: Vec<Option<String>> = pdf_attachment(&library, &key)
                            .ok()
                            .and_then(|(blob, _hash)| {
                                let bytes = std::fs::read(&blob).ok()?;
                                let pdfium = fond_doc::bind_pdfium().ok()?;
                                let native =
                                    fond_doc::page_labels(pdfium, &bytes).unwrap_or_default();
                                if native.iter().any(|l| l.is_some()) {
                                    return Some(native);
                                }
                                let count = fond_doc::page_count(pdfium, &bytes).unwrap_or(0);
                                let override_value = library
                                    .load_note(&key)
                                    .ok()
                                    .flatten()
                                    .and_then(|n| n.frontmatter.page_label_override);
                                Some(override_value.map(|ov| ov.apply(count)).unwrap_or(native))
                            })
                            .unwrap_or_default();

                        if typst {
                            print!("{}", sidecar.to_typst(Some(&page_labels)));
                            return Ok(ExitCode::SUCCESS);
                        }

                        println!(
                            "{} annotation(s) for {key}{}",
                            sidecar.annotations.len(),
                            sidecar
                                .pdf_hash
                                .as_deref()
                                .map(|h| format!("  (pdf {h})"))
                                .unwrap_or_default()
                        );
                        for a in &sidecar.annotations {
                            let label = a.snippet.as_deref().or(a.note.as_deref()).unwrap_or("");
                            let location = match (a.page, a.chapter.as_deref()) {
                                (Some(p), _) => {
                                    let printed = page_labels
                                        .get((p as usize).saturating_sub(1))
                                        .and_then(|l| l.clone());
                                    format!("p{}", printed.unwrap_or_else(|| p.to_string()))
                                }
                                (None, Some(c)) => c.to_string(),
                                (None, None) => String::from("?"),
                            };
                            println!("  {location:<10} {:?}\t{}", a.kind, label);
                        }
                    }
                }
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::PdfText { key } => {
            check_key(&key)?;
            let library = Library::open(&cli.library)?;
            let attachments = library
                .load_note(&key)?
                .map(|n| n.frontmatter.attachments)
                .unwrap_or_default();
            let blob = attachments.iter().find_map(|att| {
                let hex = att
                    .hash
                    .split_once(':')
                    .map(|(_, h)| h)
                    .unwrap_or(&att.hash);
                let path = library.attachment_blob_path(hex);
                path.exists().then_some(path)
            });
            let Some(path) = blob else {
                return Err(format!("no present PDF attachment for '{key}'").into());
            };
            let pdfium = fond_doc::bind_pdfium()?;
            let text = fond_doc::extract_text_from_file(pdfium, &path)?;
            print!("{}", text.full_text());
            Ok(ExitCode::SUCCESS)
        }

        Command::ImportAnnots { key } => {
            check_key(&key)?;
            let library = Library::open(&cli.library)?;
            let (blob, hash) = pdf_attachment(&library, &key)?;
            let pdfium = fond_doc::bind_pdfium()?;
            let bytes = std::fs::read(&blob)?;
            let extracted = fond_doc::extract_annotations(pdfium, &bytes)?;

            let mut sidecar = library
                .load_annotations(&key)?
                .unwrap_or_else(|| fond_bib::AnnotationSidecar::new(&key));
            sidecar.pdf_hash = Some(hash);
            for a in &extracted {
                let kind = match a.kind {
                    fond_doc::PdfAnnotationKind::Highlight => fond_bib::AnnotationKind::Highlight,
                    fond_doc::PdfAnnotationKind::Underline => fond_bib::AnnotationKind::Underline,
                    fond_doc::PdfAnnotationKind::Strikeout => fond_bib::AnnotationKind::Strikeout,
                };
                let quads = a.quadpoints.iter().map(|q| q.map(|v| v as f64)).collect();
                sidecar.upsert(fond_bib::Annotation::imported(
                    kind,
                    a.page as u32,
                    quads,
                    a.snippet.clone(),
                    a.contents.clone(),
                ));
            }
            library.write_annotations(&sidecar)?;
            println!(
                "imported {} annotation(s) from PDF ({} total in sidecar)",
                extracted.len(),
                sidecar.annotations.len()
            );
            Ok(ExitCode::SUCCESS)
        }

        Command::ExportAnnots { key, output, force } => {
            check_key(&key)?;
            let library = Library::open(&cli.library)?;
            let (blob, _hash) = pdf_attachment(&library, &key)?;
            // Never write over the stored PDF blob itself (or anything else that exists,
            // without --force) — `-o` accepts any path.
            if let (Ok(a), Ok(b)) = (output.canonicalize(), blob.canonicalize()) {
                if a == b {
                    return Err("--output is the stored PDF itself; choose another path".into());
                }
            }
            check_output(&output, force)?;
            let sidecar = library
                .load_annotations(&key)?
                .ok_or_else(|| format!("no annotations recorded for '{key}'"))?;

            let to_embed: Vec<fond_doc::AnnotationToEmbed> = sidecar
                .annotations
                .iter()
                .filter(|a| {
                    a.kind == fond_bib::AnnotationKind::Highlight && !a.quadpoints.is_empty()
                })
                // `page` is only absent for an EPUB-anchored annotation, which never has
                // quadpoints either — the filter above already excludes those — but
                // `filter_map` makes that invariant explicit instead of assuming it.
                .filter_map(|a| {
                    Some(fond_doc::AnnotationToEmbed {
                        page: a.page? as u16,
                        quadpoints: a.quadpoints.iter().map(|q| q.map(|v| v as f32)).collect(),
                        contents: a.note.clone(),
                    })
                })
                .collect();
            if to_embed.is_empty() {
                return Err("no highlight annotations to export".into());
            }

            let pdfium = fond_doc::bind_pdfium()?;
            let bytes = std::fs::read(&blob)?;
            let annotated = fond_doc::embed_highlights(pdfium, &bytes, &to_embed)?;
            std::fs::write(&output, annotated)?;
            println!(
                "wrote {} highlight(s) to {}",
                to_embed.len(),
                output.display()
            );
            Ok(ExitCode::SUCCESS)
        }

        Command::RenameKey { old, new } => {
            let library = Library::open(&cli.library)?;
            check_key(&old)?;
            if !library.entry_path(&old).exists() {
                return Err(format!("no entry '{old}'").into());
            }
            let citing = library.documents_citing(&old).unwrap_or_default();
            library.rename_key(&old, &new)?;
            reindex_after_change(&cli.library, &library);
            println!("{old} -> {new}");
            for doc in citing {
                println!("still cites @{old}: {}", doc.display());
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::RenameAttachments { key, dry_run } => {
            let library = Library::open(&cli.library)?;
            let keys = match key {
                Some(k) => {
                    check_key(&k)?;
                    if !library.entry_path(&k).exists() {
                        return Err(format!("no entry '{k}'").into());
                    }
                    vec![k]
                }
                None => library.keys_sorted()?,
            };

            let mut total = 0usize;
            for key in &keys {
                let renamed = library.rename_attachments_to_citation_names(key, dry_run)?;
                for (old, new) in &renamed {
                    total += 1;
                    let verb = if dry_run { "would rename" } else { "renamed" };
                    println!("{key}: {verb} {old} -> {new}");
                }
            }
            if total == 0 {
                println!("nothing to rename");
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::Fsck => {
            let library = Library::open(&cli.library)?;
            let report = library.fsck()?;
            print_fsck(&report);
            if report.is_clean() {
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::FAILURE)
            }
        }

        Command::Status => {
            let vault = Vault::open(&cli.library)?;
            let status = vault.status()?;
            if status.is_clean() {
                println!("clean");
            } else {
                for p in &status.conflicted {
                    println!("conflicted  {p}");
                }
                for p in &status.staged {
                    println!("staged      {p}");
                }
                for p in &status.unstaged {
                    println!("unstaged    {p}");
                }
                for p in &status.untracked {
                    println!("untracked   {p}");
                }
            }
            Ok(ExitCode::SUCCESS)
        }

        Command::Commit { message } => {
            let vault = Vault::open(&cli.library)?;
            let identity = Identity::from_git_config()
                .map_err(|_| "no git identity: set user.name and user.email in your git config")?;
            vault.stage_all()?;
            let oid = vault.commit(&message, &identity)?;
            println!("committed {}", &oid[..oid.len().min(10)]);
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Find the first present PDF attachment blob for an entry; returns its path and hash.
fn pdf_attachment(library: &Library, key: &str) -> CliResult<(PathBuf, String)> {
    let attachments = library
        .load_note(key)?
        .map(|n| n.frontmatter.attachments)
        .unwrap_or_default();
    for att in &attachments {
        let hex = att
            .hash
            .split_once(':')
            .map(|(_, h)| h)
            .unwrap_or(&att.hash);
        let path = library.attachment_blob_path(hex);
        if path.exists() {
            return Ok((path, att.hash.clone()));
        }
    }
    Err(format!("no present PDF attachment for '{key}'").into())
}

fn acquire_entry(
    library: &Library,
    doi: Option<String>,
    arxiv: Option<String>,
    isbn: Option<String>,
    bibtex_file: Option<PathBuf>,
) -> CliResult<Vec<String>> {
    if let Some(doi) = doi {
        Ok(library.add_bibtex(&fond_bib::acquire::fetch_doi_bibtex(&doi)?)?)
    } else if let Some(arxiv) = arxiv {
        Ok(library.add_bibtex(&fond_bib::acquire::fetch_arxiv_bibtex(&arxiv)?)?)
    } else if let Some(isbn) = isbn {
        Ok(library.add_from_yaml(&fond_bib::acquire::fetch_isbn_yaml(&isbn)?)?)
    } else if let Some(path) = bibtex_file {
        Ok(library.add_bibtex(&std::fs::read_to_string(&path)?)?)
    } else {
        Err("provide --doi, --arxiv, --isbn, or --bibtex-file".into())
    }
}

fn acquire_one(
    library: &Library,
    doi: Option<String>,
    arxiv: Option<String>,
    isbn: Option<String>,
) -> CliResult<String> {
    acquire_entry(library, doi, arxiv, isbn, None)?
        .into_iter()
        .next()
        .ok_or_else(|| "acquisition produced no entry".into())
}

/// Identify a dropped PDF: sniff a DOI from its text (article), else an ISBN (book), else
/// build a minimal entry from its embedded metadata. Each network step is soft — a lookup
/// failure (offline, unregistered identifier, ...) falls through to the next signal rather
/// than failing the whole import, since embedded metadata is usually still enough to create
/// *something*. Returns the citation key of the created entry.
fn identify_pdf(library: &Library, path: &std::path::Path) -> CliResult<String> {
    let pdfium = fond_doc::bind_pdfium()
        .map_err(|e| format!("PDFium is needed to identify a PDF without an identifier: {e}"))?;
    let bytes = std::fs::read(path)?;

    let text = fond_doc::extract_text(pdfium, &bytes)
        .ok()
        .map(|t| t.full_text());
    let mut isbn_seen = None;

    if let Some(text) = &text {
        if let Some(doi) = fond_doc::find_doi(text) {
            eprintln!("sniffed DOI {doi}");
            match fond_bib::acquire::fetch_doi_bibtex(&doi) {
                Ok(bibtex) => {
                    if let Some(key) = library.add_bibtex(&bibtex)?.into_iter().next() {
                        return Ok(key);
                    }
                }
                Err(e) => eprintln!("DOI lookup failed ({e}); trying other signals"),
            }
        }
        if let Some(isbn) = fond_doc::find_isbn(text) {
            eprintln!("sniffed ISBN {isbn}");
            match fond_bib::acquire::fetch_isbn_yaml(&isbn) {
                Ok(yaml) => {
                    if let Some(key) = library.add_from_yaml(&yaml)?.into_iter().next() {
                        return Ok(key);
                    }
                }
                Err(e) => {
                    eprintln!("ISBN lookup failed ({e}); falling back to embedded metadata");
                    isbn_seen = Some(isbn);
                }
            }
        }
    }

    let meta = fond_doc::extract_metadata(pdfium, &bytes)?;
    if let Some(title) = meta.title {
        eprintln!("no DOI/ISBN lookup succeeded; building an entry from PDF metadata");
        let yaml = fond_bib::acquire::minimal_book_yaml(
            &title,
            meta.author.as_deref(),
            isbn_seen.as_deref(),
        )?;
        if let Some(key) = library.add_from_yaml(&yaml)?.into_iter().next() {
            return Ok(key);
        }
    }

    Err("could not identify the PDF; pass --doi, --arxiv, --isbn, or --key".into())
}

/// Build a Hayagriva YAML document for a dropped EPUB from its OPF metadata: if it (or the
/// `--isbn` override) carries an ISBN, enrich via OpenLibrary, falling back to the OPF fields
/// when the network lookup fails; otherwise use the OPF fields directly. Errors only when the
/// EPUB has no title to key an entry on.
fn identify_epub(path: &std::path::Path, isbn_override: Option<&str>) -> CliResult<String> {
    let meta = fond_doc::extract_epub_metadata(path)?;
    let isbn = isbn_override
        .map(str::to_string)
        .or_else(|| meta.isbn.clone());

    if let Some(isbn) = isbn.as_deref() {
        match fond_bib::acquire::fetch_isbn_yaml(isbn) {
            Ok(yaml) => {
                eprintln!("enriched from ISBN {isbn}");
                return Ok(yaml);
            }
            Err(e) => eprintln!("ISBN lookup failed ({e}); using the EPUB's own metadata"),
        }
    }

    let title = meta
        .title
        .as_deref()
        .ok_or("the EPUB has no title in its metadata; pass --isbn or --key")?;
    let creators: Vec<fond_bib::Creator> = meta
        .authors
        .iter()
        .map(|a| fond_bib::Creator::from_natural_text(fond_bib::CreatorRole::Author, a))
        .collect();
    fond_bib::acquire::book_yaml(
        title,
        &creators,
        meta.date.as_deref(),
        meta.publisher.as_deref(),
        meta.isbn.as_deref(),
    )
    .map_err(Into::into)
}

fn load_style(
    name: &str,
    style_file: Option<&std::path::Path>,
) -> CliResult<fond_bib::IndependentStyle> {
    match style_file {
        Some(path) => {
            let xml = std::fs::read_to_string(path)?;
            Ok(fond_bib::style_from_csl(&xml)?)
        }
        None => Ok(fond_bib::resolve_style(name)?),
    }
}

fn print_import(report: &ImportReport) {
    println!("Imported {} entries.", report.imported.len());
    // A short import is worth listing: the keys are what you cite, and for formats that carry
    // none (RIS) they were just made up. A long one would only bury the report.
    if report.imported.len() <= 20 {
        for key in &report.imported {
            println!("  {key}");
        }
    }

    let total_copied = report.attachments_copied.len();
    if total_copied > 0 {
        println!("Copied {total_copied} attachment(s) into attachments/.");
    }
    let total_tagged: usize = report.tags_written.iter().map(|(_, n)| n).sum();
    if total_tagged > 0 {
        println!(
            "Wrote {total_tagged} tag(s) across {} note(s).",
            report.tags_written.len()
        );
    }
    if !report.collections_created.is_empty() {
        println!(
            "Created {} collection(s) from Zotero.",
            report.collections_created.len()
        );
    }
    if report.notes_imported > 0 {
        println!(
            "Merged {} Zotero note(s) into entry notes.",
            report.notes_imported
        );
    }

    if report.is_clean() {
        println!("Everything mapped cleanly.");
        return;
    }

    println!("\n--- migration report ---");
    for key in &report.skipped_key_collisions {
        println!("skipped (exists)    {key}  (use --overwrite to replace)");
    }
    for (key, reason) in &report.skipped_unsafe_keys {
        println!("skipped (bad key)   {key}: {reason}");
    }
    for (key, path) in &report.attachments_missing {
        println!("attachment missing  {key}: {path}");
    }
    for (key, fields) in &report.unmapped_fields {
        println!("unmapped fields     {key}: {}", fields.join(", "));
    }
    for label in &report.zotero_unmatched {
        println!("zotero unmatched    {label}  (no entry matched by DOI or title+year)");
    }
    if report.standalone_notes_skipped > 0 {
        println!(
            "standalone notes    {} Zotero note(s) had no parent item to attach to",
            report.standalone_notes_skipped
        );
    }
    for warning in &report.parse_warnings {
        println!("warning             {warning}");
    }
}

fn print_fsck(report: &FsckReport) {
    if report.is_clean() {
        println!("clean — no problems found");
        return;
    }
    for (path, msg) in &report.unparseable_entries {
        println!("unparseable entry   {path}: {msg}");
    }
    for (file, inner) in &report.key_filename_mismatches {
        println!("key mismatch        entries/{file}.yml has inner key '{inner}'");
    }
    for (slug, key) in &report.dangling_collection_refs {
        println!("dangling reference  collection '{slug}' references missing key '{key}'");
    }
    for (key, hash) in &report.missing_attachments {
        println!("missing attachment  {key}: {hash}");
    }
    for name in &report.orphaned_attachments {
        println!("orphaned attachment attachments/{name}");
    }
    for (name, detail) in &report.hash_mismatched_attachments {
        println!("hash mismatch       attachments/{name}: {detail}");
    }
    for (path, msg) in &report.unparseable_annotations {
        println!("unparseable annots  {path}: {msg}");
    }
    for (file, inner) in &report.annotation_key_mismatches {
        println!("annot key mismatch  annots/{file}.json has inner key '{inner}'");
    }
    for (key, hash) in &report.annotation_pdf_unmatched {
        println!("annot pdf unmatched {key}: {hash} matches no recorded attachment");
    }
    for key in &report.orphaned_child_note_dirs {
        println!("orphaned notes dir  notes/{key}/ has no matching entry");
    }
    for (path, msg) in &report.unparseable_notes {
        println!("unparseable note    {path}: {msg}");
    }
    for path in &report.malformed_note_ids {
        println!("malformed note id   {path}");
    }
    for (path, msg) in &report.unparseable_nodes {
        println!("unparseable node    {path}: {msg}");
    }
    for slug in &report.malformed_node_slugs {
        println!("malformed node slug nodes/{slug}.md");
    }
    for (path, msg) in &report.unreadable {
        println!("unreadable          {path}: {msg}");
    }
    for path in &report.orphaned_records {
        println!("orphaned record     {path} has no matching entry");
    }
    for (slug, detail) in &report.bad_collection_parents {
        println!("collection parent   '{slug}': {detail}");
    }
    for key in &report.legacy_locations {
        println!("legacy location    {key}: place of publication is a top-level `location:` no citation style reads — open it and re-save its Location field");
    }
    for (key, target) in &report.dangling_references {
        println!("dangling reference  {key} refers to missing entry '{target}'");
    }
    for (slug, doc) in &report.dangling_project_docs {
        println!("dangling project    '{slug}' declares missing document {doc}");
    }
    if !(report.relations.missing.is_empty()
        && report.relations.orphaned.is_empty()
        && report.relations.dangling_targets.is_empty())
    {
        println!(
            "relations           {} missing inverse, {} orphaned inverse, {} dangling target(s) (repair: `kartoteka migrate`/fsck --fix)",
            report.relations.missing.len(),
            report.relations.orphaned.len(),
            report.relations.dangling_targets.len()
        );
    }
    println!("\n{} problem(s) found", report.problem_count());
}

/// Rebuild the search index with PDF and EPUB body text. Extracted text is cached by
/// attachment hash under `.kartoteka/textcache/`; with `extract_missing` false only the cache
/// is read (fast — used after every mutation), with it true anything not yet cached is
/// extracted (PDF text needs PDFium; without it PDFs are simply left out).
fn rebuild_index(
    library: &Library,
    index_dir: &std::path::Path,
    extract_missing: bool,
) -> Result<fond_index::SearchIndex, fond_index::IndexError> {
    let cache = library.root().join(".kartoteka").join("textcache");
    let pdfium = if extract_missing {
        fond_doc::bind_pdfium().ok()
    } else {
        None
    };
    let pdf_text = |key: &str| -> Option<String> {
        library
            .attachment_blobs(key)
            .into_iter()
            .find_map(|(hex, path)| {
                fond_doc::cached_text(&cache, &format!("pdf-{hex}"), extract_missing, || {
                    match pdfium.as_ref() {
                        None => fond_doc::Extraction::Unavailable,
                        Some(p) => match fond_doc::extract_text_from_file(p, &path) {
                            Ok(t) => fond_doc::Extraction::Text(t.full_text()),
                            Err(_) => fond_doc::Extraction::NoText,
                        },
                    }
                })
            })
    };
    let epub_text = |key: &str| -> Option<String> {
        library
            .attachment_blobs(key)
            .into_iter()
            .find_map(|(hex, path)| {
                fond_doc::cached_text(&cache, &format!("epub-{hex}"), extract_missing, || {
                    match fond_doc::extract_epub_text(&path) {
                        Ok(t) => fond_doc::Extraction::Text(t),
                        Err(_) => fond_doc::Extraction::NoText,
                    }
                })
            })
    };
    fond_index::SearchIndex::rebuild(library, index_dir, pdf_text, epub_text)
}

/// Regenerate `library.yml` and, if a search index already exists, rebuild it — used after a
/// mutation like `delete`. Best-effort: a reindex failure is reported but doesn't fail the
/// command (the authoritative files are already updated; `reindex` can be rerun). We never
/// *create* an index here, so CLI-only users who don't use search aren't forced into one.
fn reindex_after_change(library_root: &std::path::Path, library: &Library) {
    if let Err(e) = library.regenerate_library_yml() {
        eprintln!("warning: could not regenerate library.yml: {e}");
    }
    let index_dir = library_root.join(".kartoteka").join("index");
    if index_dir.join("meta.json").exists() {
        // Cache-only: keep the PDF/EPUB text `kartoteka reindex` already extracted instead of
        // wiping it, without paying to extract again here.
        if let Err(e) = rebuild_index(library, &index_dir, false) {
            eprintln!("warning: could not rebuild the search index: {e} (run `kartoteka reindex`)");
        }
    }
}
