//! GitHub sign-in and the backup repository, through fond-core's `fond-github`: the one
//! sign-in every Fond app shares. Signing in here signs Sputnik and Zerkalo in too, and
//! the other way round. The device flow runs on the Fond OAuth app, which is the one
//! registered for Kartoteka, so GitHub's approval page looks as it always has.
//!
//! Everything blocks: run it on a worker thread. Kartoteka pushes in-process via libgit2
//! with the token as HTTPS credentials (`fond_vault::Vault::push_github`).

use std::sync::atomic::AtomicBool;

/// The name GitHub sees in each request's user agent.
const APP: &str = "Kartoteka";

pub use fond_github::DeviceCode as DeviceCodeResponse;
pub use fond_github::Error as GithubAuthError;

/// Start the device flow: a code to show and a link to github.com/login/device.
pub fn request_device_code() -> Result<DeviceCodeResponse, GithubAuthError> {
    fond_github::request_device_code(APP)
}

/// Wait until the person approves (or denies, or the code expires), or `cancelled` is
/// set. Checks `cancelled` every second.
pub fn poll_for_access_token(
    device: &DeviceCodeResponse,
    cancelled: &AtomicBool,
) -> Result<String, GithubAuthError> {
    fond_github::poll_for_access_token(APP, device, cancelled)
}

/// The login name of the signed-in account.
pub fn fetch_username(token: &str) -> Result<String, GithubAuthError> {
    fond_github::fetch_identity(APP, token).map(|me| me.login)
}

/// Create a repository under the signed-in account and return its HTTPS clone URL.
pub fn create_repo(token: &str, name: &str, private: bool) -> Result<String, GithubAuthError> {
    fond_github::create_repo(APP, token, name, private)
}
