//! Release check for every install kind. Windows, and a Linux copy under `~/.local`,
//! ask, then download and swap. Every other release build opens the release page and
//! leaves the binary in place. Flatpak and a build without a release tag stay quiet.
//! Settings > General uses `updates.enabled`. The title bar button shows each step and takes
//! no focus: there is no dialog.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use app_base::release_feed::{self, AvailableUpdate};
use gpui_kit::*;

use crate::app_state::AppHandle;
use crate::i18n::{tr, tr_args};
use crate::updater;

const ENABLED_META_KEY: &str = "updates.enabled";
/// How often the title bar button redraws while downloading.
const PROGRESS_REDRAW: std::time::Duration = std::time::Duration::from_millis(250);

#[derive(Clone)]
enum Stage {
    Idle,
    Offer(AvailableUpdate),
    Downloading {
        update: AvailableUpdate,
        progress: Arc<AtomicU64>,
    },
    Ready,
    Notice(String),
}

struct AppUpdates {
    stage: Stage,
    /// The swap is running; a second click must not start another.
    installing: bool,
}

impl Global for AppUpdates {}

/// Counts the times a check the user asked for has a title bar button to point at. The shell
/// watches it, closes Settings and highlights the button.
pub struct Reveal(pub u64);

impl Global for Reveal {}

pub fn reveal(cx: &mut App) {
    let next = cx.try_global::<Reveal>().map_or(1, |reveal| reveal.0 + 1);
    cx.set_global(Reveal(next));
}

fn stage(cx: &App) -> Stage {
    cx.try_global::<AppUpdates>()
        .map(|updates| updates.stage.clone())
        .unwrap_or(Stage::Idle)
}

fn set_stage(stage: Stage, cx: &mut App) {
    if cx.has_global::<AppUpdates>() {
        cx.global_mut::<AppUpdates>().stage = stage;
    }
    cx.refresh_windows();
}

fn with_store<R>(cx: &App, read: impl FnOnce(&store::Store) -> R) -> Option<R> {
    cx.try_global::<AppHandle>()
        .map(|handle| read(&handle.0.read(cx).store))
}

/// The periodic check; on by default.
pub fn enabled(cx: &App) -> bool {
    with_store(cx, |store| {
        store.meta(ENABLED_META_KEY).ok().flatten().as_deref() != Some("0")
    })
    .unwrap_or(true)
}

pub fn set_enabled(enabled: bool, cx: &mut App) {
    with_store(cx, |store| {
        let _ = store.set_meta(ENABLED_META_KEY, if enabled { "1" } else { "0" });
    });
    cx.refresh_windows();
}

/// Flatpak updates through the package. A build without a release tag does not look.
pub fn checks_releases() -> bool {
    if app_base::updater::updates_disabled() {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        let flatpak = std::env::var_os("FLATPAK_ID");
        if flatpak.is_some_and(|id| !id.is_empty()) {
            return false;
        }
    }
    app_base::version::release_tag().is_some()
}

/// Linux under `~/.local` replaces itself after the user agrees. Windows does that
/// quietly from the shell poll, so this module does not download there.
fn installed_release() -> Option<&'static str> {
    #[cfg(target_os = "linux")]
    {
        crate::linux_install::updatable_release()
    }
    #[cfg(windows)]
    {
        app_base::version::release_tag()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

/// A newer release a previous run downloaded but did not install ("Later").
fn staged_update(running_tag: &str) -> Option<String> {
    let paths = updater::current_paths()?;
    if !updater::check(&paths) {
        return None;
    }
    let tag = std::fs::read_to_string(&paths.version_file).ok()?;
    let tag = tag.trim();
    if release_feed::is_newer(tag, running_tag) {
        return Some(tag.to_owned());
    }
    // Same or older than this build, e.g. after installing a release by hand.
    let _ = std::fs::remove_file(&paths.version_file);
    let _ = std::fs::remove_file(&paths.update_exe);
    None
}

fn args(name: &str, value: impl Into<String>) -> HashMap<String, String> {
    HashMap::from([(name.to_owned(), value.into())])
}

fn notice(text: String, cx: &mut App) {
    if let Some(handle) = cx.try_global::<AppHandle>() {
        handle
            .0
            .clone()
            .update(cx, |state, cx| state.raise_notice(text, None, cx));
    }
}

fn ensure_state(cx: &mut App) {
    if !cx.has_global::<AppUpdates>() {
        cx.set_global(AppUpdates {
            stage: Stage::Idle,
            installing: false,
        });
    }
}

/// Starts the periodic check.
pub fn start(cx: &mut App) {
    if !checks_releases() {
        return;
    }
    ensure_state(cx);
    if let Some(running_tag) = installed_release()
        && staged_update(running_tag).is_some()
    {
        set_stage(Stage::Ready, cx);
    }
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(release_feed::FIRST_CHECK_DELAY)
            .await;
        loop {
            let waiting = cx.update(|cx| matches!(stage(cx), Stage::Ready));
            if !waiting && cx.update(|cx| enabled(cx)) {
                cx.update(|cx| check(false, cx));
            }
            cx.background_executor()
                .timer(release_feed::CHECK_INTERVAL)
                .await;
        }
    })
    .detach();
}

/// Looks for a newer release. `manual` (Settings > Check now) also offers a version
/// declined with "Not now" in this run and reports "up to date" and errors.
pub fn check(manual: bool, cx: &mut App) {
    if !checks_releases() {
        return;
    }
    let Some(running_tag) = installed_release() else {
        check_notice(manual, cx);
        return;
    };
    ensure_state(cx);
    match stage(cx) {
        Stage::Downloading { .. } | Stage::Ready => {
            if manual {
                reveal(cx);
            }
            return;
        }
        Stage::Idle | Stage::Offer(_) | Stage::Notice(_) => {}
    }
    if manual {
        notice(tr("install.update_checking"), cx);
    }
    let find = release_feed::find_update(running_tag, cx);
    cx.spawn(async move |cx| {
        let found = find.await;
        cx.update(|cx| match found {
            Ok(Some(update)) => {
                if manual {
                    announce(&update.tag, cx);
                }
                offer(update, cx);
                if manual {
                    reveal(cx);
                }
            }
            Ok(None) if manual => notice(tr("install.up_to_date"), cx),
            Ok(None) => {}
            Err(error) if manual => {
                notice(tr_args("install.update_failed", &args("detail", error)), cx)
            }
            Err(error) => log::warn!("update check failed: {error}"),
        });
    })
    .detach();
}

/// Tells the user, after Check now, that the title bar button is there.
fn announce(tag: &str, cx: &mut App) {
    let mut text_args = args("version", tag);
    text_args.insert(
        "current".to_owned(),
        app_base::version::release_tag()
            .unwrap_or_default()
            .to_owned(),
    );
    notice(tr_args("install.update_available_body", &text_args), cx);
}

fn check_notice(manual: bool, cx: &mut App) {
    let Some(running_tag) = app_base::version::release_tag() else {
        return;
    };
    ensure_state(cx);
    if matches!(stage(cx), Stage::Notice(_)) {
        if manual {
            reveal(cx);
        }
        return;
    }
    if manual {
        notice(tr("install.update_checking"), cx);
    }
    let find = release_feed::find_release(running_tag, cx);
    cx.spawn(async move |cx| {
        let found = find.await;
        cx.update(|cx| match found {
            Ok(Some(update)) => {
                if manual {
                    announce(&update.tag, cx);
                }
                set_stage(Stage::Notice(update.tag), cx);
                if manual {
                    reveal(cx);
                }
            }
            Ok(None) if manual => notice(tr("install.up_to_date"), cx),
            Ok(None) => {}
            Err(error) if manual => {
                notice(tr_args("install.update_failed", &args("detail", error)), cx)
            }
            Err(error) => log::warn!("update check failed: {error}"),
        });
    })
    .detach();
}

fn offer(update: AvailableUpdate, cx: &mut App) {
    set_stage(Stage::Offer(update), cx);
}

fn download(update: AvailableUpdate, cx: &mut App) {
    let Some(paths) = updater::current_paths() else {
        return;
    };
    let progress = Arc::new(AtomicU64::new(0));
    set_stage(
        Stage::Downloading {
            update: update.clone(),
            progress: progress.clone(),
        },
        cx,
    );
    let retry = update.clone();
    let task = release_feed::download_update(update, paths, progress, cx);
    cx.spawn(async move |cx| {
        let redraw = cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(PROGRESS_REDRAW).await;
                cx.update(|cx| cx.refresh_windows());
            }
        });
        let result = task.await;
        drop(redraw);
        cx.update(|cx| {
            match result {
                Ok(()) => set_stage(Stage::Ready, cx),
                Err(error) => {
                    log::warn!("update download failed: {error}");
                    // Back to the button, so one click tries again.
                    set_stage(Stage::Offer(retry), cx);
                    notice(tr_args("install.update_failed", &args("detail", error)), cx);
                }
            }
        });
    })
    .detach();
}

fn set_installing(installing: bool, cx: &mut App) {
    if cx.has_global::<AppUpdates>() {
        cx.global_mut::<AppUpdates>().installing = installing;
    }
}

/// Swaps in the downloaded release. Off the UI thread: an installed copy waits for Windows's
/// permission prompt.
fn restart(cx: &mut App) {
    let Some(paths) = updater::current_paths() else {
        return;
    };
    if cx.has_global::<AppUpdates>() && cx.global::<AppUpdates>().installing {
        return;
    }
    set_installing(true, cx);
    cx.spawn(async move |cx| {
        let result = cx
            .background_spawn(async move { updater::install_and_relaunch(&paths) })
            .await;
        cx.update(|cx| {
            set_installing(false, cx);
            match result {
                Ok(()) => cx.quit(),
                // The button stays on "Restart to update".
                Err(error) if error == updater::ELEVATION_DECLINED => {}
                Err(error) => notice(tr_args("install.update_failed", &args("detail", error)), cx),
            }
        });
    })
    .detach();
}

/// What the title bar button says and whether it is busy, for the current step.
pub struct Button {
    pub label: String,
    pub busy: bool,
}

fn button_for(stage: &Stage, installing: bool) -> Option<Button> {
    let (label, busy) = match stage {
        Stage::Idle => return None,
        Stage::Offer(_) => (tr("install.update_now"), false),
        Stage::Downloading { update, progress } => (
            tr_args(
                "shell.update_downloading",
                &args("percent", percent(progress, update.asset.size).to_string()),
            ),
            true,
        ),
        Stage::Ready => (tr("shell.restart_to_update"), installing),
        Stage::Notice(_) => (tr("install.update_available_title"), false),
    };
    Some(Button { label, busy })
}

/// The title bar button for a release that is not yet in place, if there is one.
pub fn button(cx: &App) -> Option<Button> {
    let installing = cx
        .try_global::<AppUpdates>()
        .is_some_and(|updates| updates.installing);
    button_for(&stage(cx), installing)
}

/// A click on the title bar button: download, restart or open the release page.
pub fn press(cx: &mut App) {
    match stage(cx) {
        Stage::Offer(update) => download(update, cx),
        Stage::Ready => restart(cx),
        Stage::Notice(tag) => {
            app_base::open_link::open_url(cx, &release_feed::release_page_url(&tag))
        }
        Stage::Downloading { .. } | Stage::Idle => {}
    }
}

fn percent(progress: &AtomicU64, size: u64) -> u64 {
    (progress.load(Ordering::Relaxed) * 100)
        .checked_div(size)
        .unwrap_or(0)
        .min(100)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{Stage, button_for, percent};

    #[test]
    fn the_button_follows_the_step() {
        assert!(button_for(&Stage::Idle, false).is_none());
        let ready = button_for(&Stage::Ready, false).unwrap();
        assert!(!ready.busy);
        assert!(button_for(&Stage::Ready, true).unwrap().busy);
        let notice = button_for(&Stage::Notice("v1".into()), false).unwrap();
        assert_ne!(notice.label, ready.label);
    }

    #[test]
    fn percent_is_clamped_and_safe_without_a_size() {
        let progress = AtomicU64::new(50);
        assert_eq!(percent(&progress, 200), 25);
        assert_eq!(percent(&progress, 0), 0);
        progress.store(500, Ordering::Relaxed);
        assert_eq!(percent(&progress, 200), 100);
    }
}
