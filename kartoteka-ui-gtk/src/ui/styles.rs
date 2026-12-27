//! Single home for Kartoteka's static, app-wide CSS.

/// The suite's shared interface layer, vendored from fond-style. Loaded before
/// GLOBAL_CSS so app rules can still override it. Do not edit the copy in
/// `style/` — change it in fond-style and run its `sync.sh`, or the next sync
/// silently reverts you.
const FOND_CSS: &str = include_str!("../../style/fond.css");

/// App-specific additions, layered after `FOND_CSS`. Tag chips aren't part of the shared
/// suite vocabulary (no other Fond app has a tagging UI), so this is the one rule Kartoteka
/// owns outright.
const GLOBAL_CSS: &str = "\
    .tag-chip { \
        background: alpha(@window_fg_color, 0.08); \
        border-radius: 999px; \
        padding: 1px 9px; \
        font-size: 0.85em; \
    } \
    columnview.fond-list row:nth-child(even) { \
        background: alpha(@window_fg_color, 0.05); \
    } \
    columnview.fond-list row:nth-child(even):selected { \
        background: @accent_bg_color; \
    } \
    gridview.bookshelf-grid { \
        padding: 8px; \
    } \
    .bookshelf-card { \
        padding: 6px; \
        border-radius: 8px; \
    } \
    gridview.bookshelf-grid > child:hover .bookshelf-card { \
        background: alpha(@window_fg_color, 0.05); \
    } \
    gridview.bookshelf-grid > child:selected .bookshelf-card { \
        background: @accent_bg_color; \
    } \
    .bookshelf-cover-slot { \
        background: alpha(@window_fg_color, 0.08); \
        border-radius: 4px; \
        box-shadow: 0 1px 3px alpha(black, 0.3); \
    } \
    .bookshelf-cover { \
        border-radius: 4px; \
    } \
    .bookshelf-placeholder-icon { \
        opacity: 0.35; \
    } \
    .bookshelf-badge { \
        border-radius: 999px; \
        padding: 1px 8px; \
        font-size: 0.75em; \
        font-weight: bold; \
        color: white; \
    } \
    .bookshelf-badge-reading { \
        background: @accent_bg_color; \
    } \
    .bookshelf-badge-read { \
        background: @success_color; \
    } \
    /* Collection sidebar row while a valid drag (an entry key, or another collection to \
       reparent) is hovering over it — the only cue that dropping here will do something, \
       since there was previously none at all. */ \
    .fond-drop-target { \
        background: @accent_bg_color; \
        color: @accent_fg_color; \
        border-radius: 6px; \
    } \
    /* The entry pane's grouped cards: a short heading over each card, and inside it one \
       cell per field, a caption on the left and a value on the right that edits in place. \
       An empty field's hint is set in italics so it doesn't read as a value or a caption. */ \
    .fond-group-heading { \
        margin-top: 18px; \
        margin-bottom: 6px; \
    } \
    .fond-byline { \
        margin-top: -2px; \
    } \
    .fond-field-card > .fond-field-cell { \
        padding: 6px 12px; \
        border-top: 1px solid alpha(@window_fg_color, 0.08); \
    } \
    .fond-field-card > .fond-field-cell:first-child { \
        border-top-style: none; \
    } \
    .fond-field-card > .fond-field-toggle { \
        padding: 2px 4px; \
    } \
    .fond-field-cell entry > text > placeholder { \
        font-style: italic; \
    } \
    .fond-field-cell entry.flat { \
        min-height: 26px; \
        padding-left: 0; \
        padding-right: 0; \
    } \
    .fond-field-cell dropdown > button { \
        background: none; \
        box-shadow: none; \
        min-height: 26px; \
        padding-left: 0; \
    } \
    .fond-field-cell dropdown > button label { \
        font-weight: normal; \
    } \
    .fond-field-cell dropdown > button:hover { \
        background: alpha(@window_fg_color, 0.06); \
    } \
    .fond-count-badge { \
        background: alpha(@window_fg_color, 0.12); \
        border-radius: 999px; \
        padding: 0 7px; \
        font-size: 0.8em; \
        font-weight: bold; \
    }";

/// Loads all static, app-wide CSS once, at startup.
pub fn load_global_css() {
    let css = gtk4::CssProvider::new();
    css.load_from_data(&format!("{FOND_CSS}\n{GLOBAL_CSS}"));
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &css,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
