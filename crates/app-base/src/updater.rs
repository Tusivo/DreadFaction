#![cfg_attr(
    not(any(windows, target_os = "linux", target_os = "macos")),
    allow(dead_code)
)]

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub const POLL_INTERVAL: Duration = Duration::from_secs(15);

const UPDATE_DIRECTORY: &str = "update";
#[cfg(windows)]
const EXE_NAME: &str = "DreadFaction.exe";
#[cfg(windows)]
const OLD_EXE_NAME: &str = "DreadFaction.old.exe";
#[cfg(not(windows))]
const EXE_NAME: &str = "teams";
#[cfg(not(windows))]
const OLD_EXE_NAME: &str = "teams.old";
const PDB_NAME: &str = "teams.pdb";
const VERSION_FILE_NAME: &str = "version.txt";
/// Argument of the elevated copy that puts a downloaded update into an installed app.
pub const APPLY_UPDATE_FLAG: &str = "--apply-update";
pub const RELAUNCH_ENV: &str = "DREADFACTION_RELAUNCH";
const CLEANUP_ATTEMPTS: u32 = 30;
const CLEANUP_INTERVAL: Duration = Duration::from_secs(1);
const QUIT_GRACE: Duration = Duration::from_secs(3);
const PREVIOUS_EXIT_TIMEOUT: Duration = Duration::from_secs(30);

pub fn running_version() -> &'static str {
    crate::version::build_version()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    UpToDate,
    Ready,
    Installing,
    Failed(String),
}

#[derive(Debug, Clone, Copy)]
pub struct IdleInputs {
    pub window_active: bool,
    pub composer_empty: bool,
    pub send_in_flight: bool,
    pub in_call: bool,
}

pub fn is_idle(inputs: IdleInputs) -> bool {
    !inputs.window_active && inputs.composer_empty && !inputs.send_in_flight && !inputs.in_call
}

pub fn update_is_ready(running: &str, published: Option<&str>, update_exe_exists: bool) -> bool {
    update_exe_exists
        && published.is_some_and(|version| {
            let version = version.trim();
            !version.is_empty() && version != running
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdatePaths {
    pub exe: PathBuf,
    pub old_exe: PathBuf,
    pub update_exe: PathBuf,
    pub version_file: PathBuf,
    pub pdb: PathBuf,
    pub update_pdb: PathBuf,
    /// Installed where only an administrator may write, such as Program Files.
    pub needs_elevation: bool,
}

impl UpdatePaths {
    pub fn beside(exe: &Path) -> UpdatePaths {
        let directory = exe.parent().unwrap_or_else(|| Path::new("."));
        let update_directory = directory.join(UPDATE_DIRECTORY);
        UpdatePaths {
            exe: exe.to_owned(),
            old_exe: directory.join(OLD_EXE_NAME),
            update_exe: update_directory.join(EXE_NAME),
            version_file: update_directory.join(VERSION_FILE_NAME),
            pdb: directory.join(PDB_NAME),
            update_pdb: update_directory.join(PDB_NAME),
            needs_elevation: false,
        }
    }

    /// For an installed copy: the download goes to `staging`, which the user may write to, and
    /// an elevated copy of the app moves it into place.
    pub fn installed(exe: &Path, staging: &Path) -> UpdatePaths {
        UpdatePaths {
            update_exe: staging.join(EXE_NAME),
            version_file: staging.join(VERSION_FILE_NAME),
            update_pdb: staging.join(PDB_NAME),
            needs_elevation: true,
            ..UpdatePaths::beside(exe)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileOperation {
    RemoveIfExists(PathBuf),
    Rename { from: PathBuf, to: PathBuf },
    ReplaceIfPresent { from: PathBuf, to: PathBuf },
}

pub trait FileSystem {
    fn exists(&self, path: &Path) -> bool;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn remove_file(&self, path: &Path) -> io::Result<()>;
}

pub struct RealFileSystem;

impl FileSystem for RealFileSystem {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }
}

pub fn swap_plan(paths: &UpdatePaths) -> Vec<FileOperation> {
    vec![
        FileOperation::RemoveIfExists(paths.old_exe.clone()),
        FileOperation::Rename {
            from: paths.exe.clone(),
            to: paths.old_exe.clone(),
        },
        FileOperation::Rename {
            from: paths.update_exe.clone(),
            to: paths.exe.clone(),
        },
        FileOperation::ReplaceIfPresent {
            from: paths.update_pdb.clone(),
            to: paths.pdb.clone(),
        },
        FileOperation::RemoveIfExists(paths.version_file.clone()),
    ]
}

fn apply_operation(files: &dyn FileSystem, operation: &FileOperation) -> io::Result<()> {
    match operation {
        FileOperation::RemoveIfExists(path) => {
            if files.exists(path) {
                files.remove_file(path)?;
            }
            Ok(())
        }
        FileOperation::Rename { from, to } => files.rename(from, to),
        FileOperation::ReplaceIfPresent { from, to } => {
            if files.exists(from) {
                if files.exists(to) {
                    let _ = files.remove_file(to);
                }
                let _ = files.rename(from, to);
            }
            Ok(())
        }
    }
}

/// Runs the plan. On failure undoes the completed renames and returns the error.
pub fn apply_plan(
    files: &dyn FileSystem,
    plan: &[FileOperation],
) -> Result<Vec<FileOperation>, String> {
    let mut completed = Vec::new();
    for operation in plan {
        if let Err(error) = apply_operation(files, operation) {
            roll_back(files, &completed);
            return Err(format!("{operation:?}: {error}"));
        }
        completed.push(operation.clone());
    }
    Ok(completed)
}

pub fn roll_back(files: &dyn FileSystem, completed: &[FileOperation]) {
    for operation in completed.iter().rev() {
        if let FileOperation::Rename { from, to } = operation {
            let _ = files.rename(to, from);
        }
    }
}

const DISABLE_VARIABLE: &str = "DREADFACTION_DISABLE_UPDATES";

/// Set by IT to keep the installed version: no release checks, no downloads, no swaps.
pub fn updates_disabled() -> bool {
    std::env::var_os(DISABLE_VARIABLE).is_some_and(|value| !value.is_empty() && value != "0")
}

pub fn check(paths: &UpdatePaths) -> bool {
    if updates_disabled() {
        return false;
    }
    let published = std::fs::read_to_string(&paths.version_file).ok();
    update_is_ready(
        running_version(),
        published.as_deref(),
        paths.update_exe.exists(),
    )
}

/// Whether files can be created in `directory`.
fn is_writable(directory: &Path) -> bool {
    let probe = directory.join(format!(".write-test-{}", std::process::id()));
    let created = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if created {
        let _ = std::fs::remove_file(&probe);
    }
    created
}

pub fn current_paths() -> Option<UpdatePaths> {
    static WRITABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let exe = std::env::current_exe().ok()?;
    let writable = *WRITABLE.get_or_init(|| exe.parent().is_some_and(is_writable));
    if writable || !cfg!(windows) {
        return Some(UpdatePaths::beside(&exe));
    }
    let staging = store::account::project_dirs()?
        .data_local_dir()
        .join(UPDATE_DIRECTORY);
    Some(UpdatePaths::installed(&exe, &staging))
}

/// The user said no to Windows's permission prompt; the update stays ready.
pub const ELEVATION_DECLINED: &str = "permission was not given";

fn relaunch(exe: &Path) -> io::Result<()> {
    Command::new(exe)
        .args(crate::start_flags::current_restart_arguments(None))
        .env(RELAUNCH_ENV, std::process::id().to_string())
        .spawn()
        .map(|_| ())
}

pub fn install_and_relaunch(paths: &UpdatePaths) -> Result<(), String> {
    crate::release_signature::verify_file(&paths.update_exe)?;
    if paths.needs_elevation {
        platform::apply_elevated(&paths.exe, &paths.update_exe)?;
        // The download is installed; without its version file it is not offered again.
        let _ = std::fs::remove_file(&paths.version_file);
        return relaunch(&paths.exe).map_err(|error| format!("Start: {error}"));
    }
    let files = RealFileSystem;
    let completed = apply_plan(&files, &swap_plan(paths))?;
    relaunch(&paths.exe).map_err(|error| {
        roll_back(&files, &completed);
        format!("Start: {error}")
    })
}

/// What the elevated copy does. `downloaded` sits where any program of the user can change it, so
/// it is copied beside the installed app first and the signature is checked on that copy.
pub fn apply_downloaded(installed_exe: &Path, downloaded: &Path) -> Result<(), String> {
    if !crate::release_signature::required() {
        return Err("this build cannot check an update's signature".to_owned());
    }
    let paths = UpdatePaths::beside(installed_exe);
    let directory = paths
        .update_exe
        .parent()
        .ok_or_else(|| "no update directory".to_owned())?;
    let text = |error: io::Error| error.to_string();
    std::fs::create_dir_all(directory).map_err(text)?;
    std::fs::copy(downloaded, &paths.update_exe).map_err(text)?;
    std::fs::copy(
        crate::release_signature::signature_path(downloaded),
        crate::release_signature::signature_path(&paths.update_exe),
    )
    .map_err(text)?;
    crate::release_signature::verify_file(&paths.update_exe)?;
    apply_plan(&RealFileSystem, &swap_plan(&paths))?;
    Ok(())
}

pub fn previous_process_id(relaunch_value: &str) -> Option<u32> {
    relaunch_value.trim().parse().ok()
}

pub fn wait_for_previous_exit(relaunch_value: &str) {
    if let Some(process_id) = previous_process_id(relaunch_value) {
        platform::wait_for_exit(process_id, PREVIOUS_EXIT_TIMEOUT);
    }
}

pub fn exit_after_grace() {
    std::thread::spawn(|| {
        std::thread::sleep(QUIT_GRACE);
        exit_now();
    });
}

/// Skips DLL unload, which takes seconds with WebRTC and WebView2 loaded and keeps the database locked.
pub fn exit_now() -> ! {
    platform::terminate_current();
    std::process::exit(0)
}

#[cfg(windows)]
mod platform {
    use std::time::Duration;

    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, PROCESS_SYNCHRONIZE, TerminateProcess, WaitForSingleObject,
    };

    pub fn terminate_current() {
        let _ = unsafe { TerminateProcess(GetCurrentProcess(), 0) };
    }

    /// Runs `exe --apply-update downloaded` as administrator and waits for it.
    pub fn apply_elevated(
        exe: &std::path::Path,
        downloaded: &std::path::Path,
    ) -> Result<(), String> {
        use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE};
        use windows::Win32::UI::Shell::{
            SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
        };
        use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
        use windows::core::{HSTRING, w};

        let file = HSTRING::from(exe.as_os_str());
        // A path cannot hold a quote, so quoting it is enough.
        let parameters = HSTRING::from(format!(
            "{} \"{}\"",
            super::APPLY_UPDATE_FLAG,
            downloaded.display()
        ));
        let mut request = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: w!("runas"),
            lpFile: windows::core::PCWSTR(file.as_ptr()),
            lpParameters: windows::core::PCWSTR(parameters.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        unsafe { ShellExecuteExW(&mut request) }
            .map_err(|_| super::ELEVATION_DECLINED.to_owned())?;
        let mut code = 1;
        unsafe {
            WaitForSingleObject(request.hProcess, INFINITE);
            let read = GetExitCodeProcess(request.hProcess, &mut code);
            let _ = CloseHandle(request.hProcess);
            read.map_err(|error| error.to_string())?;
        }
        if code == 0 {
            Ok(())
        } else {
            Err("the update could not be installed".to_owned())
        }
    }

    pub fn wait_for_exit(process_id: u32, timeout: Duration) {
        let Ok(handle) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, process_id) }) else {
            return;
        };
        unsafe {
            WaitForSingleObject(handle, timeout.as_millis() as u32);
            let _ = CloseHandle(handle);
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use std::time::Duration;

    pub fn wait_for_exit(_process_id: u32, _timeout: Duration) {}

    pub fn apply_elevated(
        _exe: &std::path::Path,
        _downloaded: &std::path::Path,
    ) -> Result<(), String> {
        Err("not supported here".to_owned())
    }

    pub fn terminate_current() {}
}

/// Whether this build may replace itself from GitHub releases. On Linux only the copy
/// installed in `~/.local/share/dreadfaction` updates; a binary run from a
/// build folder or a package location is left alone. macOS ships a `.app` and does not
/// swap its Mach-O in place.
pub fn self_update_allowed() -> bool {
    #[cfg(target_os = "linux")]
    {
        return std::env::current_exe().is_ok_and(|executable| {
            crate::linux_desktop::Layout::current()
                .is_some_and(|layout| crate::linux_desktop::is_installed(&executable, &layout))
        });
    }
    #[cfg(windows)]
    {
        return true;
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

/// Reading the new exe once lets the virus scanner finish before the restart, which otherwise blocks process start for seconds.
pub fn prescan(update_exe: &Path) {
    if let Ok(mut file) = std::fs::File::open(update_exe) {
        let _ = io::copy(&mut file, &mut io::sink());
    }
}

pub fn clean_up_old_binary() {
    let Some(paths) = current_paths() else {
        return;
    };
    if !paths.old_exe.exists() {
        return;
    }
    std::thread::spawn(move || {
        for _ in 0..CLEANUP_ATTEMPTS {
            if std::fs::remove_file(&paths.old_exe).is_ok() || !paths.old_exe.exists() {
                return;
            }
            std::thread::sleep(CLEANUP_INTERVAL);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn idle() -> IdleInputs {
        IdleInputs {
            window_active: false,
            composer_empty: true,
            send_in_flight: false,
            in_call: false,
        }
    }

    #[test]
    fn idle_needs_all_conditions_and_no_call() {
        assert!(is_idle(idle()));
        assert!(!is_idle(IdleInputs {
            window_active: true,
            ..idle()
        }));
        assert!(!is_idle(IdleInputs {
            composer_empty: false,
            ..idle()
        }));
        assert!(!is_idle(IdleInputs {
            send_in_flight: true,
            ..idle()
        }));
        assert!(!is_idle(IdleInputs {
            in_call: true,
            ..idle()
        }));
    }

    #[test]
    fn update_needs_a_different_version_and_an_exe() {
        assert!(update_is_ready("a-1", Some("b-2\n"), true));
        assert!(!update_is_ready("a-1", Some("a-1\n"), true));
        assert!(!update_is_ready("a-1", Some("b-2"), false));
        assert!(!update_is_ready("a-1", None, true));
        assert!(!update_is_ready("a-1", Some("  \n"), true));
    }

    #[test]
    fn plan_lists_the_operations_in_order() {
        let paths = UpdatePaths::beside(&Path::new("/app").join(EXE_NAME));
        assert_eq!(paths.update_exe, Path::new("/app/update").join(EXE_NAME));
        let plan = swap_plan(&paths);
        assert_eq!(plan.len(), 5);
        assert_eq!(
            plan[1],
            FileOperation::Rename {
                from: paths.exe.clone(),
                to: paths.old_exe.clone()
            }
        );
        assert_eq!(
            plan[2],
            FileOperation::Rename {
                from: paths.update_exe.clone(),
                to: paths.exe.clone()
            }
        );
    }

    fn install(directory: &Path) -> UpdatePaths {
        let paths = UpdatePaths::beside(&directory.join(EXE_NAME));
        fs::create_dir_all(paths.update_exe.parent().unwrap()).unwrap();
        fs::write(&paths.exe, "old").unwrap();
        fs::write(&paths.update_exe, "new").unwrap();
        fs::write(&paths.version_file, "b-2").unwrap();
        paths
    }

    #[test]
    fn swap_replaces_the_exe_and_keeps_the_old_one() {
        let directory = tempfile::tempdir().unwrap();
        let paths = install(directory.path());
        apply_plan(&RealFileSystem, &swap_plan(&paths)).unwrap();
        assert_eq!(fs::read_to_string(&paths.exe).unwrap(), "new");
        assert_eq!(fs::read_to_string(&paths.old_exe).unwrap(), "old");
        assert!(!paths.update_exe.exists());
        assert!(!paths.version_file.exists());
    }

    #[test]
    fn swap_moves_the_symbols_along_and_works_without_them() {
        let directory = tempfile::tempdir().unwrap();
        let paths = install(directory.path());
        apply_plan(&RealFileSystem, &swap_plan(&paths)).unwrap();
        assert!(!paths.pdb.exists());
        let paths = install(directory.path());
        fs::write(&paths.pdb, "old symbols").unwrap();
        fs::write(&paths.update_pdb, "new symbols").unwrap();
        apply_plan(&RealFileSystem, &swap_plan(&paths)).unwrap();
        assert_eq!(fs::read_to_string(&paths.pdb).unwrap(), "new symbols");
        assert!(!paths.update_pdb.exists());
    }

    #[test]
    fn swap_replaces_a_leftover_old_exe() {
        let directory = tempfile::tempdir().unwrap();
        let paths = install(directory.path());
        fs::write(&paths.old_exe, "stale").unwrap();
        apply_plan(&RealFileSystem, &swap_plan(&paths)).unwrap();
        assert_eq!(fs::read_to_string(&paths.old_exe).unwrap(), "old");
    }

    struct FailingRename {
        fail_on: PathBuf,
    }

    impl FileSystem for FailingRename {
        fn exists(&self, path: &Path) -> bool {
            path.exists()
        }

        fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
            if from == self.fail_on {
                return Err(io::Error::other("locked"));
            }
            std::fs::rename(from, to)
        }

        fn remove_file(&self, path: &Path) -> io::Result<()> {
            std::fs::remove_file(path)
        }
    }

    #[test]
    fn failed_step_rolls_back_so_teams_exe_survives() {
        let directory = tempfile::tempdir().unwrap();
        let paths = install(directory.path());
        let files = FailingRename {
            fail_on: paths.update_exe.clone(),
        };
        let error = apply_plan(&files, &swap_plan(&paths)).unwrap_err();
        assert!(error.contains("locked"));
        assert_eq!(fs::read_to_string(&paths.exe).unwrap(), "old");
        assert!(!paths.old_exe.exists());
        assert_eq!(fs::read_to_string(&paths.update_exe).unwrap(), "new");
        assert!(paths.version_file.exists());
    }

    #[test]
    fn an_installed_copy_downloads_outside_its_folder() {
        let paths = UpdatePaths::installed(
            &Path::new("/program").join(EXE_NAME),
            Path::new("/user/update"),
        );
        assert!(paths.needs_elevation);
        assert_eq!(paths.update_exe, Path::new("/user/update").join(EXE_NAME));
        assert_eq!(paths.old_exe, Path::new("/program").join(OLD_EXE_NAME));
    }

    #[test]
    fn a_build_without_a_key_installs_nothing_as_administrator() {
        if crate::release_signature::required() {
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let paths = install(directory.path());
        assert!(apply_downloaded(&paths.exe, &paths.update_exe).is_err());
        assert_eq!(fs::read_to_string(&paths.exe).unwrap(), "old");
    }

    #[test]
    fn relaunch_value_carries_the_previous_process_id() {
        assert_eq!(previous_process_id("4242"), Some(4242));
        assert_eq!(previous_process_id(""), None);
    }

    #[test]
    fn running_version_is_set() {
        assert!(!running_version().is_empty());
    }
}
