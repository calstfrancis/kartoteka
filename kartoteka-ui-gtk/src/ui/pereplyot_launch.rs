//! Starting the standalone Pereplyot app from Kartoteka ("Read", "Review…").
//!
//! Each click used to run `flatpak info` on the GTK thread before `flatpak run` — a full
//! host round trip (flatpak-spawn → the session helper → the flatpak CLI loading its
//! installations) that froze Kartoteka's window — and then started Pereplyot with no
//! activation token, so on Wayland the compositor was free to leave Pereplyot's window
//! behind Kartoteka, or, when Pereplyot was already open, only flag it in the taskbar.
//!
//! Now the install check runs off the GTK thread and is remembered once it succeeds
//! ([`prewarm`] runs it at startup, so the first click doesn't pay for it either), the
//! launch itself runs off the GTK thread, and the launch carries an XDG activation token
//! (`XDG_ACTIVATION_TOKEN`, `DESKTOP_STARTUP_ID` on X11) so Pereplyot's window is raised and
//! focused — GTK forwards the token to an already-running Pereplyot too.
//!
//! The command line Pereplyot receives (`--vault=`, `--key=`, `--title=`, `--annotations`,
//! the file) is unchanged; it's a cross-app interface.

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use gtk4::prelude::*;
use gtk4::{gio, glib};

pub const APP_ID: &str = "io.github.calstfrancis.Pereplyot";

/// Set once Pereplyot has been seen installed. A "not installed" answer isn't remembered,
/// so installing Pereplyot while Kartoteka is open works on the next click.
static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Whether this process is running inside a flatpak sandbox — `flatpak-spawn --host` only
/// works, and is only needed, there; a non-flatpak install (`cargo run`, an AppImage) can
/// just exec `flatpak` directly.
fn in_flatpak_sandbox() -> bool {
    std::path::Path::new("/.flatpak-info").exists()
}

/// A `flatpak` invocation, routed through the host when sandboxed — the same
/// `flatpak-spawn --host` pattern Pereprava's `host_exec.py` uses for reaching host
/// commands from inside the sandbox. Callers append their own subcommand/args.
fn host_flatpak_command() -> Command {
    if in_flatpak_sandbox() {
        let mut cmd = Command::new("flatpak-spawn");
        cmd.arg("--host").arg("flatpak");
        cmd
    } else {
        Command::new("flatpak")
    }
}

/// Whether the Pereplyot flatpak is installed. Blocking (a host process), so never call it
/// on the GTK thread; free after the first `true`.
fn installed() -> bool {
    if INSTALLED.load(Ordering::Relaxed) {
        return true;
    }
    let found = host_flatpak_command()
        .args(["info", APP_ID])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if found {
        INSTALLED.store(true, Ordering::Relaxed);
    }
    found
}

/// Check for Pereplyot in the background, so the first "Read" click skips the check.
pub fn prewarm() {
    let _ = std::thread::Builder::new()
        .name("pereplyot-check".into())
        .spawn(|| {
            installed();
        });
}

/// `flatpak` arguments that run Pereplyot with `args`, handing it `token` so its window
/// comes to the front.
fn run_args(token: Option<&str>, args: &[String]) -> Vec<String> {
    let mut out = vec!["run".to_string()];
    if let Some(token) = token {
        out.push(format!("--env=XDG_ACTIVATION_TOKEN={token}"));
        out.push(format!("--env=DESKTOP_STARTUP_ID={token}"));
    }
    out.push(APP_ID.to_string());
    out.extend(args.iter().cloned());
    out
}

/// Start Pereplyot if it's installed. Blocking; returns whether it was started.
fn start(token: Option<&str>, args: &[String]) -> bool {
    if !installed() {
        return false;
    }
    match host_flatpak_command()
        .args(run_args(token, args))
        .stdin(Stdio::null())
        .spawn()
    {
        Ok(mut child) => {
            // Reap it whenever it ends (straight away when Pereplyot was already open,
            // when Pereplyot closes otherwise), so it never lingers as a zombie.
            let _ = std::thread::Builder::new()
                .name("pereplyot-wait".into())
                .spawn(move || {
                    let _ = child.wait();
                });
            true
        }
        Err(_) => false,
    }
}

/// An activation token for a launch from `widget`'s display (Wayland's xdg-activation, or
/// an X11 startup-notification id), if the display hands one out.
fn activation_token(context: &gio::AppLaunchContext) -> Option<String> {
    let info = gio::AppInfo::create_from_commandline(
        format!("flatpak run {APP_ID}"),
        Some("Pereplyot"),
        gio::AppInfoCreateFlags::SUPPORTS_STARTUP_NOTIFICATION,
    )
    .ok()?;
    context
        .startup_notify_id(Some(&info), &[])
        .map(|id| id.to_string())
}

/// Run Pereplyot with `args` without blocking the window. If Pereplyot isn't installed, or
/// won't start, `on_unavailable` runs on the GTK thread instead.
pub fn launch(
    widget: &impl IsA<gtk4::Widget>,
    args: Vec<String>,
    on_unavailable: impl FnOnce() + 'static,
) {
    let context: gio::AppLaunchContext = widget.display().app_launch_context().upcast();
    let token = activation_token(&context);
    glib::spawn_future_local(async move {
        let thread_token = token.clone();
        let started = gio::spawn_blocking(move || start(thread_token.as_deref(), &args))
            .await
            .unwrap_or(false);
        if !started {
            if let Some(token) = &token {
                context.launch_failed(token);
            }
            on_unavailable();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args() -> Vec<String> {
        vec![
            "--vault=/home/me/library".to_string(),
            "--key=smith2020".to_string(),
            "--title=A Title".to_string(),
            "/home/me/library/attachments/ab12".to_string(),
        ]
    }

    #[test]
    fn run_args_without_token_keep_pereplyot_command_line() {
        let mut expected = vec!["run".to_string(), APP_ID.to_string()];
        expected.extend(args());
        assert_eq!(run_args(None, &args()), expected);
    }

    #[test]
    fn run_args_pass_the_token_to_flatpak_run_not_to_pereplyot() {
        let out = run_args(Some("tok-123"), &args());
        let app = out.iter().position(|a| a == APP_ID).unwrap();
        assert_eq!(out[0], "run");
        assert!(out[..app].contains(&"--env=XDG_ACTIVATION_TOKEN=tok-123".to_string()));
        assert!(out[..app].contains(&"--env=DESKTOP_STARTUP_ID=tok-123".to_string()));
        assert_eq!(out[app + 1..], args()[..]);
    }
}
