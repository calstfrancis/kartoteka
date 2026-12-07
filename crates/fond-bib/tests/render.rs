//! CSL rendering tests: bundled SBL and archived Chicago-notes styles, and the annotated
//! Typst output.

use std::fs;

use fond_bib::library::Library;
use fond_bib::render::{render_bibliography, resolve_style};
use fond_bib::BufWriteFormat;

const BERDYAEV: &str = "berdyaev1937destiny:\n  type: book\n  title: The Destiny of Man\n  author: Berdyaev, Nikolai\n  date: 1937\n  publisher:\n    name: Geoffrey Bles\n    location: London\n";
const CONE: &str = "cone1970black:\n  type: article\n  title: Black Theology and Black Power\n  author: Cone, James H.\n  date: 1970\n";

fn seed() -> (tempfile::TempDir, Library) {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::init(dir.path()).unwrap();
    fs::write(lib.entry_path("berdyaev1937destiny"), BERDYAEV).unwrap();
    fs::write(lib.entry_path("cone1970black"), CONE).unwrap();
    fs::write(
        lib.collection_path("theology"),
        "name: Theology\nkeys:\n- berdyaev1937destiny\n- cone1970black\n",
    )
    .unwrap();
    (dir, lib)
}

#[test]
fn resolves_bundled_and_archived_styles() {
    assert!(resolve_style("sbl").is_ok());
    assert!(resolve_style("chicago-notes").is_ok());
    assert!(resolve_style("chicago-author-date").is_ok());
    assert!(resolve_style("no-such-style-xyz").is_err());
}

#[test]
fn renders_sbl_reference_list() {
    let (_dir, lib) = seed();
    let style = resolve_style("sbl").unwrap();
    let rendered = lib
        .bibliography_for_collection("theology", &style, BufWriteFormat::Plain)
        .unwrap();

    assert_eq!(rendered.len(), 2);
    let all: String = rendered
        .iter()
        .map(|r| r.text.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(all.contains("Berdyaev"), "SBL output missing author: {all}");
    assert!(all.contains("Cone"), "SBL output missing author: {all}");
    assert!(
        all.contains("Destiny of Man"),
        "SBL output missing title: {all}"
    );
}

#[test]
fn renders_chicago_notes_reference_list() {
    let (_dir, lib) = seed();
    let style = resolve_style("chicago-notes").unwrap();
    let rendered = lib
        .bibliography_for_collection("theology", &style, BufWriteFormat::Plain)
        .unwrap();
    assert_eq!(rendered.len(), 2);
    let keys: Vec<&str> = rendered.iter().map(|r| r.key.as_str()).collect();
    assert!(keys.contains(&"berdyaev1937destiny"));
    assert!(keys.contains(&"cone1970black"));
}

#[test]
fn direct_render_over_entry_slice() {
    let (_dir, lib) = seed();
    let a = lib.load_entry("berdyaev1937destiny").unwrap().entry;
    let b = lib.load_entry("cone1970black").unwrap().entry;
    let style = resolve_style("chicago-notes").unwrap();
    let rendered = render_bibliography(&[&a, &b], &style, BufWriteFormat::Plain).unwrap();
    assert_eq!(rendered.len(), 2);
}

#[test]
fn annotated_typ_pairs_entries_with_notes_in_collection_order() {
    let (_dir, lib) = seed();
    fs::write(
        lib.note_path("berdyaev1937destiny"),
        "---\ntags: [existentialism]\n---\nBerdyaev's personalist reading of freedom.\n",
    )
    .unwrap();

    let style = resolve_style("sbl").unwrap();
    let typ = lib.annotated_bibliography_typ("theology", &style).unwrap();

    assert!(typ.starts_with("= Annotated Bibliography — Theology"));
    assert!(typ.contains("Berdyaev's personalist reading of freedom."));
    assert!(typ.contains("#block(inset: (left: 1em))["));
    // Collection order: Berdyaev block appears before Cone's rendered entry.
    let berd = typ.find("Berdyaev").unwrap();
    let cone = typ.find("Cone").unwrap();
    assert!(berd < cone, "annotated output not in collection order");
}

#[test]
fn every_featured_style_resolves_and_renders() {
    let (_dir, lib) = seed();
    let choices = fond_bib::style_choices();
    for name in [
        "sbl",
        "chicago-notes",
        "chicago-author-date",
        "turabian-fullnote-8",
        "turabian-author-date",
        "apa",
        "mla",
    ] {
        assert!(
            choices.iter().any(|c| c.name == name),
            "{name} missing from the picker"
        );
        let style = resolve_style(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        let out = lib
            .bibliography_for_all(&style, BufWriteFormat::Plain)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(out.len(), 2, "{name}");
    }
}

#[test]
fn style_choices_lead_with_the_featured_humanities_styles() {
    let choices = fond_bib::style_choices();
    assert_eq!(choices[0].name, "sbl");
    assert_eq!(choices[3].name, "turabian-fullnote-8");
    // The whole bundled catalogue follows, each name unique and resolvable.
    assert!(choices.len() > 50, "only {} styles", choices.len());
    let mut names: Vec<_> = choices.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(before, names.len(), "duplicate style names");
    for c in choices.iter().take(40) {
        assert!(
            resolve_style(&c.name).is_ok(),
            "{} does not resolve",
            c.name
        );
    }
}

#[test]
fn turabian_is_a_known_alias_and_unknown_names_get_suggestions() {
    assert!(resolve_style("turabian").is_ok());
    let err = resolve_style("turabin").unwrap_err().to_string();
    assert!(err.contains("styles"), "{err}");
    let err = resolve_style("harvard").unwrap_err().to_string();
    assert!(err.contains("did you mean"), "{err}");
    assert!(err.contains("harvard"), "{err}");
    assert!(!fond_bib::suggest_styles("turabian").is_empty());
    assert!(fond_bib::suggest_styles("").is_empty());
}

#[test]
fn the_whole_library_renders_without_any_collection() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::init(dir.path()).unwrap();
    fs::write(lib.entry_path("berdyaev1937destiny"), BERDYAEV).unwrap();
    fs::write(lib.entry_path("cone1970black"), CONE).unwrap();
    assert!(lib.collection_slugs().unwrap().is_empty());

    let style = resolve_style("sbl").unwrap();
    let rendered = lib
        .bibliography_for_all(&style, BufWriteFormat::Plain)
        .unwrap();
    assert_eq!(rendered.len(), 2);

    let typ = lib.annotated_bibliography_typ_for_all(&style).unwrap();
    assert!(typ.starts_with("= Annotated Bibliography — All entries"));
    assert!(typ.contains("Berdyaev") && typ.contains("Cone"));
}

#[test]
fn an_empty_library_renders_an_empty_list_not_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::init(dir.path()).unwrap();
    let style = resolve_style("apa").unwrap();
    let rendered = lib.bibliography_for_all(&style, BufWriteFormat::Plain);
    // Either shape is acceptable to callers as long as it does not panic; pin what happens so a
    // change is noticed.
    match rendered {
        Ok(items) => assert!(items.is_empty()),
        Err(e) => panic!("empty library should render an empty list: {e}"),
    }
}

#[test]
fn whole_name_creator_survives_a_save_and_renders_in_full() {
    use fond_bib::creator::{parse_creators, Creator, CreatorRole};
    use fond_bib::entry::{apply_fields_to_yaml, parse_single, read_fields};
    use std::path::Path;

    let yaml = "s:\n  type: anthos\n  title: Hymn\n  date: 2024\n  parent:\n    type: anthology\n    title: 100 Great Catholic Poems\n";
    let entry = parse_single(yaml, Path::new("s.yml")).unwrap().entry;
    let current = read_fields(&entry);
    let mut edited = current.clone();
    edited.creators = vec![Creator::new_single_field(
        CreatorRole::Author,
        "Symeon the New Theologian",
    )];
    let out = apply_fields_to_yaml(yaml, &current, &edited).unwrap();
    let reparsed = parse_single(&out, Path::new("s.yml")).unwrap().entry;
    let creators = parse_creators(&reparsed);
    assert_eq!(creators.len(), 1);
    assert_eq!(creators[0].family, "Symeon the New Theologian");
    assert!(creators[0].single_field);

    let style = resolve_style("chicago-notes").unwrap();
    let r = render_bibliography(&[&reparsed], &style, BufWriteFormat::Plain).unwrap();
    assert!(
        r[0].text.starts_with("Symeon the New Theologian"),
        "{}",
        r[0].text
    );
}

#[test]
fn lecture_slides_cite_their_course_and_place() {
    use fond_bib::entry::{apply_fields_to_yaml, parse_single, read_fields};
    use fond_bib::item_kind::{by_id, retype};
    use std::path::Path;

    let yaml = "s:\n  type: misc\n  title: The Emancipation of the Serfs\n  author: Example, Jane\n  date: 2026-03-04\n";
    let current = read_fields(&parse_single(yaml, Path::new("s.yml")).unwrap().entry);
    let mut edited = current.clone();
    retype(&mut edited, by_id("slides").unwrap());
    edited.container = "HIST 210: The Russian Empire".into();
    edited.location = "Example University, Toronto".into();
    edited.url = "https://example.edu/hist210/week8.pptx".into();
    let out = apply_fields_to_yaml(yaml, &current, &edited).unwrap();
    let entry = parse_single(&out, Path::new("s.yml")).unwrap().entry;

    for (style, want) in [
        (
            "chicago-notes",
            "Example, Jane. “The Emancipation of the Serfs.” Lecture slides. HIST 210: The Russian Empire, Example University, Toronto, March 4, 2026. https://example.edu/hist210/week8.pptx.",
        ),
        (
            "apa",
            "Example, J. (2026, March 4). The Emancipation of the Serfs [Lecture slides]. HIST 210: The Russian Empire, Example University, Toronto. https://example.edu/hist210/week8.pptx",
        ),
    ] {
        let s = resolve_style(style).unwrap();
        let r = render_bibliography(&[&entry], &s, BufWriteFormat::Plain).unwrap();
        assert_eq!(r[0].text, want, "{style}");
    }

    // The week prints as part of the description, in every style (SBL too).
    let current = read_fields(&entry);
    let mut edited = current.clone();
    edited.genre = fond_bib::item_kind::genre_with_week("Lecture slides", "8");
    let out = apply_fields_to_yaml(&out, &current, &edited).unwrap();
    let entry = parse_single(&out, Path::new("s.yml")).unwrap().entry;
    for (style, want) in [
        ("chicago-notes", "Lecture slides, week 8. HIST 210"),
        ("apa", "[Lecture slides, week 8]. HIST 210"),
        ("mla", "Lecture slides, week 8."),
        ("sbl", "Lecture slides, week 8,"),
    ] {
        let s = resolve_style(style).unwrap();
        let r = render_bibliography(&[&entry], &s, BufWriteFormat::Plain).unwrap();
        assert!(r[0].text.contains(want), "{style}: {}", r[0].text);
    }
}
