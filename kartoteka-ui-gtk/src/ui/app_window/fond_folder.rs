//! The "Fond folder" window (Backup… → Fond folder): move the library into the shared Fond
//! folder (`Documents/fond-<name>/Kartoteka`), or switch back to the old library.
//!
//! Both directions leave every file where it was: moving in copies and checks the library
//! (`fond_home::move_in`), and moving back only points Kartoteka at the old folder again.
//! The window stays open, and can't be closed, while the copy runs, so nothing is changed in
//! the old library after it was copied.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{glib, Orientation};
use libadwaita as adw;
use libadwaita::prelude::*;

use super::{close_on_escape, open_library, toast, AppState, Widgets};
use crate::config::Config;
use crate::fond_home;
use crate::secret_store;
use crate::ui::worker;

/// A path as people see it: `~/Documents/…` for their own home.
fn shown(path: &Path) -> String {
    match std::env::var_os("HOME").map(PathBuf::from) {
        Some(home) => match path.strip_prefix(&home) {
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => path.display().to_string(),
        },
        None => path.display().to_string(),
    }
}

#[allow(deprecated)]
pub(super) fn show(
    state: &Rc<RefCell<AppState>>,
    widgets: &Rc<Widgets>,
    config: &Rc<RefCell<Config>>,
) {
    let root = state
        .borrow()
        .library
        .as_ref()
        .map(|l| l.root().to_path_buf());
    let Some(root) = root else {
        toast(widgets, "Open a library first");
        return;
    };
    let Some(profile) = fond_home::profile() else {
        toast(
            widgets,
            "Choose your Fond name in Porog first (menu, Your Fond)",
        );
        return;
    };
    let in_fond = fond_home::fond_folder_of(&root).is_some();

    let dialog = adw::Window::new();
    dialog.set_title(Some("Fond folder"));
    dialog.set_modal(true);
    dialog.set_transient_for(Some(&widgets.window));
    dialog.set_default_size(460, -1);
    close_on_escape(&dialog);

    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    view.add_top_bar(&header);

    let content = gtk4::Box::new(Orientation::Vertical, 12);
    content.set_margin_top(12);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);

    let repo = match &profile.repo {
        Some(url) => url
            .trim_end_matches(".git")
            .rsplit('/')
            .next()
            .unwrap_or(url)
            .to_string(),
        None => profile.repo_name(),
    };
    let text = if in_fond {
        format!(
            "Your library is in {}, backed up with your other Fond work to one private \
             repository, {repo}. PDF and EPUB files are kept there too, but not backed up to \
             GitHub.",
            shown(&root)
        )
    } else {
        format!(
            "Keep this library in {} with your other Fond work, backed up to one private \
             repository, {repo}, made at the first backup.\n\nKartoteka copies the library, \
             PDFs and EPUBs included, checks every file, and only then switches. The old \
             library and its backup stay as they are. PDF and EPUB files still aren't backed \
             up to GitHub.",
            shown(&profile.folder.join(fond_home::APP))
        )
    };
    let label = gtk4::Label::new(Some(&text));
    label.set_wrap(true);
    label.set_xalign(0.0);
    content.append(&label);

    let status = gtk4::Box::new(Orientation::Horizontal, 8);
    let spinner = gtk4::Spinner::new();
    let status_label = gtk4::Label::new(None);
    status_label.set_wrap(true);
    status_label.set_xalign(0.0);
    status.append(&spinner);
    status.append(&status_label);
    status.set_visible(false);
    content.append(&status);

    let old = fond_home::old_library();
    let button = if in_fond {
        let b = gtk4::Button::with_label("Use Old Library Again");
        b.set_sensitive(old.is_some());
        if let Some(old) = &old {
            b.set_tooltip_text(Some(&format!("Switch back to {}", shown(old))));
        }
        b
    } else {
        let b = gtk4::Button::with_label("Move Into Fond Folder");
        b.add_css_class("suggested-action");
        b
    };
    button.set_halign(gtk4::Align::End);
    content.append(&button);

    view.set_content(Some(&content));
    dialog.set_content(Some(&view));

    {
        let state = state.clone();
        let widgets = widgets.clone();
        let config = config.clone();
        let dialog = dialog.clone();
        let target = profile.folder.join(fond_home::APP);
        button.connect_clicked(move |button| {
            if in_fond {
                ask_move_back(&state, &widgets, &config, &dialog);
            } else {
                let busy = Busy {
                    dialog: dialog.clone(),
                    button: button.clone(),
                    spinner: spinner.clone(),
                    status: status.clone(),
                    status_label: status_label.clone(),
                };
                ask_move_in(
                    &state,
                    &widgets,
                    &config,
                    busy,
                    root.clone(),
                    target.clone(),
                );
            }
        });
    }

    dialog.present();
}

/// The window's own "working" state while the copy runs.
#[derive(Clone)]
struct Busy {
    dialog: adw::Window,
    button: gtk4::Button,
    spinner: gtk4::Spinner,
    status: gtk4::Box,
    status_label: gtk4::Label,
}

impl Busy {
    fn start(&self, text: &str) {
        self.dialog.set_deletable(false);
        self.button.set_sensitive(false);
        self.status_label.set_text(text);
        self.spinner.start();
        self.status.set_visible(true);
    }
}

#[allow(deprecated)]
fn ask_move_in(
    state: &Rc<RefCell<AppState>>,
    widgets: &Rc<Widgets>,
    config: &Rc<RefCell<Config>>,
    busy: Busy,
    root: PathBuf,
    target: PathBuf,
) {
    let ask = adw::MessageDialog::new(
        Some(&busy.dialog),
        Some("Move the library into your Fond folder?"),
        Some(&format!(
            "Kartoteka copies {} into {}, checks every file, and works from there. The old \
             library is not changed or deleted.",
            shown(&root),
            shown(&target)
        )),
    );
    ask.add_response("cancel", "Cancel");
    ask.add_response("move", "Move");
    ask.set_response_appearance("move", adw::ResponseAppearance::Suggested);
    ask.set_default_response(Some("move"));
    ask.set_close_response("cancel");

    let state = state.clone();
    let widgets = widgets.clone();
    let config = config.clone();
    ask.connect_response(None, move |ask, response| {
        ask.close();
        if response != "move" {
            return;
        }
        busy.start("Copying and checking the library…");
        let old = root.clone();
        let (sender, receiver) = worker::channel::<Result<fond_home::MovedIn, String>>();
        std::thread::spawn(move || {
            // The keyring read stays off the main thread (secret-service can hang).
            let token = secret_store::load_github_token();
            let _ = sender.send(fond_home::move_in(&old, token.as_deref()));
        });
        let state = state.clone();
        let widgets = widgets.clone();
        let config = config.clone();
        let busy = busy.clone();
        receiver.attach(move |result| {
            busy.dialog.set_deletable(true);
            busy.dialog.close();
            match result {
                Ok(moved) => {
                    config.borrow_mut().library_path = Some(moved.dir.clone());
                    config.borrow().save();
                    open_library(&state, &widgets, moved.dir.clone());
                    toast(&widgets, &moved_text(&moved));
                }
                Err(e) => toast(&widgets, &format!("The library wasn't moved: {e}")),
            }
            glib::ControlFlow::Break
        });
    });
    ask.present();
}

fn moved_text(moved: &fond_home::MovedIn) -> String {
    let mut text = match &moved.picked_up {
        None => format!(
            "Moved the library into {} ({} files)",
            shown(&moved.dir),
            moved.files
        ),
        Some(p) => {
            let kept = p.kept.len() + p.kept_newer.len();
            let mut t = format!(
                "Picked up the library already in {}, with {} {} changed in the old library since",
                shown(&moved.dir),
                moved.files,
                if moved.files == 1 { "file" } else { "files" }
            );
            if kept > 0 {
                t.push_str(&format!(
                    ". {kept} {} that only the Fond copy had or changed {} kept",
                    if kept == 1 { "file" } else { "files" },
                    if kept == 1 { "was" } else { "were" }
                ));
            }
            t
        }
    };
    if let Some(why) = &moved.old_backup_skipped {
        text.push_str(&format!(
            ". The old library's last backup didn't run: {why}"
        ));
    }
    if let Some(why) = &moved.fond_backup_skipped {
        text.push_str(&format!(". It isn't backed up yet: {why}"));
    }
    text
}

#[allow(deprecated)]
fn ask_move_back(
    state: &Rc<RefCell<AppState>>,
    widgets: &Rc<Widgets>,
    config: &Rc<RefCell<Config>>,
    dialog: &adw::Window,
) {
    let old = fond_home::old_library();
    let ask = adw::MessageDialog::new(
        Some(dialog),
        Some("Use the old library again?"),
        Some(&format!(
            "Kartoteka switches back to {}. Changes made in the Fond folder since the move \
             stay there and aren't copied back. Nothing is deleted.",
            old.as_deref().map(shown).unwrap_or_default()
        )),
    );
    ask.add_response("cancel", "Cancel");
    ask.add_response("back", "Use Old Library");
    ask.set_default_response(Some("cancel"));
    ask.set_close_response("cancel");

    let state = state.clone();
    let widgets = widgets.clone();
    let config = config.clone();
    let dialog = dialog.clone();
    ask.connect_response(None, move |ask, response| {
        ask.close();
        if response != "back" {
            return;
        }
        dialog.close();
        match fond_home::move_back() {
            Ok(old) => {
                config.borrow_mut().library_path = Some(old.clone());
                config.borrow().save();
                open_library(&state, &widgets, old.clone());
                toast(&widgets, &format!("Back to the library in {}", shown(&old)));
            }
            Err(e) => toast(&widgets, &format!("Couldn't switch back: {e}")),
        }
    });
    ask.present();
}
