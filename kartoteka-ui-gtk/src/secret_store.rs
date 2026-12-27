//! Secrets in the system keyring (the Secret Service on Linux).
//!
//! The GitHub token is the one every Fond app shares (`fond_github::token`): a sign-in
//! in Sputnik or Zerkalo is a sign-in here. A token an older Kartoteka kept under its
//! own name is picked up on first use. The WebDAV password is Kartoteka's alone.
//!
//! Every call may block on D-Bus: never call these on the GTK main thread.

const SERVICE: &str = "io.github.calstfrancis.Kartoteka";

pub fn save_github_token(token: &str) -> Result<(), String> {
    fond_github::token::save(token).map_err(|e| e.to_string())
}

/// The token, if signed in and the keyring answers.
pub fn load_github_token() -> Option<String> {
    fond_github::token::load().ok().flatten()
}

/// Sign out of GitHub in every Fond app.
#[allow(dead_code)] // kept for a future "sign out" action
pub fn delete_github_token() {
    let _ = fond_github::token::sign_out();
}

const WEBDAV_USERNAME: &str = "webdav_password";

/// The WebDAV password's item, found by its `service` and `username` attributes: the
/// same ones keyring 3 saved it under, so a password kept by an older Kartoteka still reads.
fn webdav_entry() -> keyring_core::Result<keyring_core::Entry> {
    use keyring_core::api::CredentialStoreApi;
    zbus_secret_service_keyring_store::Store::new()?.build(SERVICE, WEBDAV_USERNAME, None)
}

pub fn save_webdav_password(password: &str) -> Result<(), String> {
    webdav_entry()
        .and_then(|e| e.set_password(password))
        .map_err(|e| e.to_string())
}

pub fn load_webdav_password() -> Option<String> {
    webdav_entry().ok()?.get_password().ok()
}
