#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bindings;
mod cleanup;
mod compat;
mod config;
mod crashreport;
mod hardware;
mod logshare;
mod pcsetup;
mod presets;
mod process;
mod runtimes;
mod saves;
mod settings;
mod shortcut;
mod updater;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use anyhow::{Context, Result, ensure};
use config::{Config, LaunchOptions, validate_path};
use serde::Serialize;
use settings::Values;
use tauri::{AppHandle, Manager, State, WindowEvent, async_runtime};

#[derive(Clone)]
struct Launcher {
    base: PathBuf,
    operations: Arc<Mutex<()>>,
    settings_io: Arc<Mutex<()>>,
    runner: process::Runner,
}

type Reply<T> = std::result::Result<T, String>;

fn reply<T>(result: Result<T>) -> Reply<T> {
    result.map_err(|error| format!("{error:#}"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Bootstrap {
    app_version: String,
    /// Sherex AMD: "amd" (Sherex AMD) or "rdna" (Sherex RDNA).
    app_edition: String,
    config: Config,
    config_path: PathBuf,
    default_launch: LaunchOptions,
    definitions: Vec<settings::Definition>,
    notice: Option<String>,
}

#[tauri::command]
fn bootstrap(state: State<'_, Launcher>) -> Bootstrap {
    let (config, notice) = match Config::load(&state.base) {
        Ok(config) => (config, None),
        Err(error) => (Config::initial(&state.base), Some(format!("{error:#}"))),
    };
    Bootstrap {
        app_version: updater::CURRENT_VERSION.to_owned(),
        app_edition: updater::EDITION.to_owned(),
        config,
        config_path: state.base.join("launcher-config.json"),
        default_launch: LaunchOptions::default(),
        definitions: settings::definitions(),
        notice,
    }
}

/// Sherex AMD: the graphics presets and the one for this PC (`presets`).
#[tauri::command]
fn graphics_presets() -> presets::Presets {
    presets::list()
}

/// Sherex AMD: whether the launcher's shortcut is on the desktop.
#[tauri::command]
async fn desktop_shortcut() -> bool {
    async_runtime::spawn_blocking(shortcut::exists).await.unwrap_or(false)
}

/// Sherex AMD: puts the launcher's shortcut on the desktop or takes it away (kept as chosen).
#[tauri::command]
async fn set_desktop_shortcut(state: State<'_, Launcher>, on: bool) -> Reply<bool> {
    let base = state.base.clone();
    async_runtime::spawn_blocking(move || reply(shortcut::set(&base, on)))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn hardware_info() -> hardware::Hardware {
    hardware::detect()
}

#[tauri::command]
fn check_path(key: String, path: PathBuf) -> Reply<()> {
    reply(validate_path(&key, &path))
}

#[tauri::command]
fn save_config(state: State<'_, Launcher>, config: Config) -> Reply<()> {
    let _lock = state.settings_io.lock().unwrap();
    reply(config.save(&state.base))
}

#[tauri::command]
fn load_settings(state: State<'_, Launcher>, data_dir: PathBuf) -> Reply<Values> {
    let _lock = state.settings_io.lock().unwrap();
    reply(config::data_dir(&data_dir).and_then(|dir| settings::load(&dir)))
}

#[tauri::command]
fn save_settings(state: State<'_, Launcher>, data_dir: PathBuf, changes: Values) -> Reply<Values> {
    let _lock = state.settings_io.lock().unwrap();
    reply(config::data_dir(&data_dir).and_then(|dir| settings::save(&dir, &changes)))
}

#[tauri::command]
fn load_bindings(
    state: State<'_, Launcher>,
    bindings_path: PathBuf,
    game_dir: PathBuf,
) -> Reply<bindings::BindingsPayload> {
    let _lock = state.settings_io.lock().unwrap();
    let target = bindings::resolve_path(&bindings_path, &game_dir, &state.base);
    reply(bindings::load(&target))
}

#[tauri::command]
fn save_bindings(
    state: State<'_, Launcher>,
    bindings_path: PathBuf,
    game_dir: PathBuf,
    bindings: bindings::Bindings,
) -> Reply<bindings::BindingsPayload> {
    let _lock = state.settings_io.lock().unwrap();
    let target = bindings::resolve_path(&bindings_path, &game_dir, &state.base);
    reply(bindings::save(&target, bindings))
}

#[tauri::command]
fn reset_bindings(
    state: State<'_, Launcher>,
    bindings_path: PathBuf,
    game_dir: PathBuf,
) -> Reply<bindings::BindingsPayload> {
    let _lock = state.settings_io.lock().unwrap();
    let target = bindings::resolve_path(&bindings_path, &game_dir, &state.base);
    reply(bindings::save(&target, bindings::Bindings::default()))
}

#[tauri::command]
fn start_process(
    app: AppHandle,
    state: State<'_, Launcher>,
    config: Config,
    kind: process::Kind,
    changes: Values,
    lang: Option<String>,
) -> Reply<()> {
    let _operation = state
        .operations
        .try_lock()
        .map_err(|_| "Runtime installation is in progress".to_owned())?;
    let _settings = state.settings_io.lock().unwrap();
    reply(state.runner.start(app, &state.base, config, kind, changes, lang.as_deref()))
}

/// Sherex AMD: "Limpeza total" (`cleanup`).
#[tauri::command]
async fn clean_all(state: State<'_, Launcher>, config: Config, keep_saves: bool) -> Reply<cleanup::Report> {
    if updater::KPORT {
        let _ = (&config, keep_saves);
        return Err("KPort: a limpeza total fica desligada (apagaria o cache de pipelines).".into());
    }
    if state.runner.busy() {
        return Err("Feche o jogo antes da limpeza.".into());
    }
    let operations = state.operations.clone();
    let base = state.base.clone();
    async_runtime::spawn_blocking(move || {
        let _operation = operations
            .try_lock()
            .map_err(|_| "Espere a instalação em andamento terminar.".to_owned())?;
        reply(cleanup::run(&config, &base, keep_saves))
    })
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn stop_process(state: State<'_, Launcher>) -> Reply<()> {
    reply(state.runner.stop())
}

#[tauri::command]
async fn runtime_status(larp_exe: PathBuf) -> Reply<Vec<runtimes::Status>> {
    async_runtime::spawn_blocking(move || {
        let root = process::runtime_dir(&larp_exe).ok();
        runtimes::list(root.as_deref())
    })
    .await
    .map_err(|error| error.to_string())
}

fn runtime_operation(
    state: &Launcher,
    exe: &Path,
    action: impl FnOnce(&Path) -> Result<()>,
) -> Result<Vec<runtimes::Status>> {
    let _operation = state
        .operations
        .try_lock()
        .map_err(|_| anyhow::anyhow!("An installation is already in progress"))?;
    ensure!(
        !state.runner.busy(),
        "Stop the current LARP operation before installing runtimes"
    );
    let root = process::runtime_dir(exe)?;
    action(&root)?;
    Ok(runtimes::list(Some(&root)))
}

#[tauri::command]
async fn install_runtimes(
    app: AppHandle,
    state: State<'_, Launcher>,
    larp_exe: PathBuf,
    id: Option<String>,
) -> Reply<Vec<runtimes::Status>> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        reply(runtime_operation(&state, &larp_exe, |root| {
            runtimes::install(&app, root, id.as_deref())
        }))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn import_runtime(
    app: AppHandle,
    state: State<'_, Launcher>,
    larp_exe: PathBuf,
    id: String,
    files: Vec<PathBuf>,
) -> Reply<Vec<runtimes::Status>> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        reply(runtime_operation(&state, &larp_exe, |root| {
            runtimes::import(&app, root, &id, &files)
        }))
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Sherex AMD: whether Play may skip preparing the shaders (they were prepared to the end for
/// this install, game and driver).
#[tauri::command]
async fn shaders_prepared(config: Config) -> Reply<bool> {
    async_runtime::spawn_blocking(move || Ok(process::shaders_prepared(&config)))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn check_update(state: State<'_, Launcher>, test: Option<bool>) -> Reply<updater::UpdateInfo> {
    let base = state.base.clone();
    async_runtime::spawn_blocking(move || reply(updater::check(&base, test.unwrap_or(false))))
        .await
        .map_err(|error| error.to_string())?
}

/// Sherex AMD: every release with a package (older and test ones, both editions), for the
/// version list.
#[tauri::command]
async fn list_releases() -> Reply<Vec<updater::ReleaseEntry>> {
    async_runtime::spawn_blocking(move || reply(updater::list_releases()))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn install_update(
    app: AppHandle,
    state: State<'_, Launcher>,
    larp_exe: PathBuf,
    tag: Option<String>,
    test: Option<bool>,
) -> Reply<updater::UpdateInfo> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        reply((|| {
            let _operation = state
                .operations
                .try_lock()
                .map_err(|_| anyhow::anyhow!("Another installation or update is already in progress"))?;
            ensure!(
                !state.runner.busy(),
                "Stop VODKA before installing an update"
            );
            updater::install_and_restart(&app, &state.base, &larp_exe, tag.as_deref(), test.unwrap_or(false))
        })())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Community links the launcher may open. Only these fixed URLs are accepted.
const COMMUNITY_LINKS: &[(&str, &str)] = &[
    ("fluxer", "https://fluxer.gg/KWtkSeP9"),
    // KPort: the credits at the bottom of the rail.
    ("vodka", "https://github.com/skuza-oss/vodka"),
    ("sherex", "https://github.com/lyrio4148-code/Sherex-AMD"),
    ("larpcity-releases", "https://github.com/larpcity/larp/releases"),
    ("nvidia-driver", "https://www.nvidia.com/en-us/geforce/drivers/"),
    // Sherex AMD: where the Sherex AMD updates are published (the updater downloads from here).
    ("sherex-releases", "https://github.com/lyrio4148-code/Sherex-AMD/releases"),
];

/// The folder `vodka.exe` runs from (its runtimes, the MFG ini), or the
/// launcher's own folder when vodka.exe is not chosen yet.
fn runtime_root(state: &Launcher, config: &Config) -> PathBuf {
    process::runtime_dir(&config.paths.larp_exe).unwrap_or_else(|_| state.base.clone())
}

#[tauri::command]
async fn pc_checks(state: State<'_, Launcher>, config: Config, console: String, texture: String) -> Reply<Vec<pcsetup::Check>> {
    let root = runtime_root(&state, &config);
    async_runtime::spawn_blocking(move || pcsetup::run_checks(&config, &root, &console, &texture))
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn pc_fix(state: State<'_, Launcher>, config: Config, id: String) -> Reply<String> {
    let root = runtime_root(&state, &config);
    let result = async_runtime::spawn_blocking(move || pcsetup::apply(&id, &config, &root))
        .await
        .map_err(|error| error.to_string())?;
    reply(result)
}

#[tauri::command]
async fn saves_scan(
    app: AppHandle,
    state: State<'_, Launcher>,
    data_dir: PathBuf,
    extra: Option<PathBuf>,
    whole_pc: bool,
) -> Reply<saves::Overview> {
    use tauri::Emitter;
    let base = state.base.clone();
    // Each save as it is found (`saves-found`), so the Save tab lists it at once.
    async_runtime::spawn_blocking(move || {
        saves::scan_with(&data_dir, &base, extra.as_deref(), whole_pc, &mut |source| {
            let _ = app.emit("saves-found", source);
        })
    })
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn saves_collect(state: State<'_, Launcher>, data_dir: PathBuf, extra: Option<PathBuf>) -> Reply<saves::Collected> {
    let base = state.base.clone();
    let result = async_runtime::spawn_blocking(move || saves::collect(&data_dir, &base, extra.as_deref(), true))
        .await
        .map_err(|error| error.to_string())?;
    reply(result)
}

#[tauri::command]
async fn saves_use(state: State<'_, Launcher>, source: PathBuf, data_dir: PathBuf) -> Reply<saves::Used> {
    if state.runner.busy() {
        return Err("game-running".into());
    }
    let base = state.base.clone();
    let result = async_runtime::spawn_blocking(move || saves::use_save(&source, &data_dir, &base))
        .await
        .map_err(|error| error.to_string())?;
    reply(result)
}

/// Opens a folder of saves (or the library, made if missing) in Explorer.
#[tauri::command]
fn open_folder(state: State<'_, Launcher>, path: PathBuf) -> Reply<()> {
    reply((|| {
        if path == state.base.join(saves::LIBRARY) {
            fs::create_dir_all(&path).context("Creating the save library")?;
        }
        ensure!(path.is_dir(), "{} does not exist", path.display());
        let explorer = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .context("The Windows folder could not be located")?
            .join("explorer.exe");
        process::command(explorer).arg(path).spawn().context("Opening the folder")?;
        Ok(())
    })())
}

#[tauri::command]
fn open_link(name: String) -> Reply<()> {
    reply((|| {
        let url = COMMUNITY_LINKS
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, url)| *url)
            .context("Unknown link")?;
        let explorer = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .context("The Windows folder could not be located")?
            .join("explorer.exe");
        process::command(explorer)
            .arg(url)
            .spawn()
            .context("Opening the link in your browser")?;
        Ok(())
    })())
}

#[tauri::command]
fn open_logs(state: State<'_, Launcher>) -> Reply<()> {
    reply((|| {
        let logs = state.base.join("logs");
        fs::create_dir_all(&logs).context("Creating the logs folder")?;
        let explorer = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .context("The Windows folder could not be located")?
            .join("explorer.exe");
        process::command(explorer)
            .arg(logs)
            .spawn()
            .context("Opening the logs folder")?;
        Ok(())
    })())
}

/// Sherex AMD: the latest crash report, and whether the last session ended in it (`crashreport`).
#[tauri::command]
fn last_crash(state: State<'_, Launcher>) -> Option<crashreport::Last> {
    crashreport::last(&state.base)
}

/// Sherex AMD: the latest crash report's zip, picked out in Explorer (the folder when there is none).
#[tauri::command]
fn open_crash_report(state: State<'_, Launcher>) -> Reply<()> {
    reply((|| {
        let dir = crashreport::folder(&state.base);
        fs::create_dir_all(&dir).context("Creating the crash reports folder")?;
        let explorer = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .context("The Windows folder could not be located")?
            .join("explorer.exe");
        let mut command = process::command(explorer);
        match crashreport::latest_file(&state.base) {
            Some(file) => select_in_explorer(&mut command, &file),
            None => {
                command.arg(&dir);
            }
        }
        command.spawn().context("Opening the crash reports folder")?;
        Ok(())
    })())
}

/// `explorer.exe /select,"<file>"`: the folder open with `file` picked out.
#[cfg(windows)]
fn select_in_explorer(command: &mut std::process::Command, file: &Path) {
    use std::os::windows::process::CommandExt;
    command.raw_arg(format!("/select,\"{}\"", file.display()));
}

#[cfg(not(windows))]
fn select_in_explorer(command: &mut std::process::Command, file: &Path) {
    command.arg(file);
}

/// The build's identity (`build.rs`), kept in the executable as
/// `VODKA-BUILD-ID:<id>;` for scripts/build-release.ps1 to check.
#[used]
static BUILD_ID: &str = concat!("VODKA-BUILD-ID:", env!("VODKA_BUILD_ID"), ";");

fn main() {
    std::hint::black_box(BUILD_ID);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            updater::cleanup_old_launcher();
            // Sherex AMD: a release extracted over an older one by hand leaves no old files behind.
            updater::prune_stale_files();
            // Sherex AMD: Sherex RDNA says its own name in the window's title.
            if updater::rdna_edition() {
                for window in app.webview_windows().values() {
                    if let Ok(title) = window.title() {
                        let _ = window.set_title(&title.replace("Sherex AMD", "Sherex RDNA"));
                    }
                }
            }
            let user_data = Path::new("F:/UserData");
            let portable = std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(Path::to_owned))
                .filter(|dir| dir.join("launcher-config.json").is_file());
            let base = if let Some(dir) = portable {
                dir
            } else if user_data.is_dir() {
                user_data.join("larp-launcher")
            } else {
                app.path().app_config_dir()?
            };
            // Sherex AMD: the launcher on the desktop the first time it opens (`shortcut`), off the
            // window's way.
            {
                let base = base.clone();
                std::thread::spawn(move || shortcut::at_start(&base));
            }
            let webview_data = base.join("webview");
            fs::create_dir_all(&webview_data)?;
            app.manage(Launcher {
                base,
                operations: Arc::default(),
                settings_io: Arc::default(),
                runner: process::Runner::default(),
            });
            let window = &app.config().app.windows[0];
            tauri::WebviewWindowBuilder::from_config(app, window)?
                .data_directory(webview_data)
                .build()?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::CloseRequested { .. }) {
                let _ = window.state::<Launcher>().runner.stop();
            }
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            hardware_info,
            check_path,
            save_config,
            load_settings,
            save_settings,
            load_bindings,
            save_bindings,
            reset_bindings,
            start_process,
            stop_process,
            runtime_status,
            install_runtimes,
            import_runtime,
            check_update,
            list_releases,
            shaders_prepared,
            install_update,
            open_logs,
            last_crash,
            open_crash_report,
            open_link,
            pc_checks,
            pc_fix,
            saves_scan,
            saves_collect,
            saves_use,
            open_folder,
            clean_all,
            graphics_presets,
            desktop_shortcut,
            set_desktop_shortcut,
        ])
        .run(tauri::generate_context!())
        .expect("LARP Launcher failed to start");
}
