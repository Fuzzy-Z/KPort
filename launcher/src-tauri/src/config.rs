use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::settings::{self, DEFAULT, SETTINGS};

pub const GAME_EXE: &str = "game_scarlett_master.exe";
pub const THEME_TOKENS: &[&str] = &[
    "bg",
    "bg-elevated",
    "surface",
    "surface-hover",
    "border",
    "border-strong",
    "fg",
    "fg-muted",
    "fg-subtle",
    "accent",
    "accent-fg",
    "ok",
    "warn",
    "danger",
];

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Paths {
    pub game_dir: PathBuf,
    pub larp_exe: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub bindings: PathBuf,
    pub shader_replace: PathBuf,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LaunchOptions {
    pub console: String,
    pub resolution: String,
    pub skip_intro: bool,
    pub stream_budget: Option<u64>,
    pub card_budget: Option<u64>,
    pub ultimate_edition: bool,
    pub vice_city_pack: bool,
    pub dlss_preset: String,
    pub dlss_int8: String,
    pub rt: String,
    pub mip_bias: Option<f32>,
    pub subrender_workers: u8,
    pub lazy_pipelines: bool,
    pub perf_overlay: bool,
    pub ultrawide: bool,
    pub allow_tearing: bool,
    pub vsync: bool,
    pub weather_fix: bool,
    pub ds_triggers: bool,
    pub ds_trigger_strength: String,
    pub ds_lightbar: String,
    pub ds_haptics: bool,
    pub dstorage_cache_gb: Option<u64>,
    pub use_mfg_unlocker: bool,
    pub mfg_unlocker: PathBuf,
    /// Sherex AMD: mouse and keyboard play the game (`LARP_MNK`). Off leaves the player's slot to
    /// the controller (an XInput pad was only read in the F10 menu with it on).
    pub keyboard_mouse: bool,
    /// Sherex AMD: VODKA 0.5.0's true async compute queue (`LARP_ASYNC_COMPUTE`), off on AMD.
    pub async_compute: bool,
    /// Sherex AMD: VODKA 0.5.0's deferred list translation on our threads (`LARP_DEFER_LISTS`).
    pub defer_lists: bool,
    /// Sherex AMD: frames that trace held back on entering the world (`LARP_RT_HOLD_FRAMES`).
    pub rt_hold_frames: Option<u64>,
    /// Sherex AMD: install a newer Sherex AMD release from GitHub by itself (on start, and every
    /// few hours while the launcher is open; after the game closes when it is running). Off: the
    /// launcher only says that one is there.
    pub auto_update: bool,
    /// Sherex AMD: send each session's log (no user name in it) and a summary of the PC to the
    /// Sherex developer, where `sherex-compat.json` names a place for them (`logshare`).
    pub share_logs: bool,
    /// Sherex AMD: AMD Anti-Lag 2 in the engine (`LARP_ANTILAG`), on by default.
    pub anti_lag: bool,
    /// Sherex AMD: the launcher's own defaults this config has been brought to (missing in an
    /// older one: 0). 1: the stream budget is the engine's automatic one, no longer 2500 MB.
    #[serde(default)]
    pub sherex_defaults: u32,
    /// Sherex AMD: "stable" (the main releases) or "test" (test releases too: GitHub pre-releases).
    pub update_channel: String,
    /// Sherex AMD: exclusive fullscreen (`LARP_DISPLAY_MODE=exclusive`): the screen is set to the
    /// game's resolution, which the driver's Radeon Super Resolution needs to scale it. Off: the
    /// borderless window, which RSR does not see.
    pub exclusive_fullscreen: bool,
    /// Sherex AMD: ray tracing off in the whole game (`LARP_RT=off`, rays against one instance
    /// 10 000 km out: no BVH builds of the title's, no structure memory on the card), and the F10
    /// ray-traced options at their lowest. Hidden in 1.15.28 (an RX 6600 hung at the first frames
    /// that traced, with an empty top level); offered again in 1.16.28 as experimental, with the
    /// far instance (6 minutes without a hang on an RX 6600).
    pub rt_off: bool,
    /// Sherex AMD: the alias pool's resources share more memory on the card
    /// (`LARP_ALIAS_OVERLAP_LIMIT=0`: 512 instead of ~1,330 MB on an 8 GB card), which can bring
    /// back bright coloured sparkles on glass, cars and water edges when the picture changes.
    /// Off by default (since 1.11.28; 1.10.28 had it on for cards under 10 GB).
    pub vram_saver: bool,
    /// Sherex AMD: on a card under 10 GB, the alias pool's common-byte overlap limit stays on
    /// (`LARP_ALIAS_OVERLAP_LIMIT` unset: ~1,330 MB instead of 512 on an 8 GB card): no bright
    /// coloured sparkles or green patches on water, glass and cars. Off by default; on 8 GB the
    /// streamed textures go a level or two lower to fit. `vram_saver` wins.
    pub water_fix: bool,
    /// Sherex AMD: how a picture of another aspect than the monitor's fills it: "stretch" (the whole
    /// monitor, `LARP_BORDERLESS_STRETCH=1`; exclusive fullscreen asks the screen to stretch),
    /// "crop" (borderless: enlarged keeping its aspect, the sides past the monitor cut,
    /// `LARP_BORDERLESS_CROP=1`) or "bars" (its aspect, black bars around). "stretch" by default
    /// (since 1.14.28).
    pub fill_screen: String,
    /// Sherex AMD 1.16.28: the on-screen button prompts (`LARP_PROMPTS`): "auto" (the last device
    /// used: PlayStation symbols for a DualShock 4 or DualSense read by the engine, Xbox for an
    /// XInput pad, key caps for the keyboard), "playstation" (always: a DualShock through
    /// DS4Windows or Steam shows as an Xbox pad), "xbox" or "keys".
    pub prompts: String,
    /// Sherex AMD 1.16.28: the Kerosene mod menu (MIT, ACDevkit), shipped in the package's
    /// `kerosene` folder and put beside vodka.exe while this is on (`process::sync_kerosene`):
    /// `xinput1_4.dll` and `mods\`. Off by default; turned off, only what the launcher put there
    /// goes (a Kerosene installed by hand stays).
    pub kerosene: bool,
}

/// Sherex AMD: see [`LaunchOptions::sherex_defaults`].
pub const SHEREX_DEFAULTS: u32 = 2;

impl Default for LaunchOptions {
    fn default() -> Self {
        Self {
            console: "series-s".into(),
            resolution: DEFAULT.into(),
            skip_intro: true,
            // Sherex AMD: the engine's own (a third of the card's memory under 10 GB, none above),
            // as VODKA has it: 2500 MB held 12 and 16 GB cards to an 8 GB card's streaming.
            stream_budget: None,
            card_budget: None,
            ultimate_edition: false,
            vice_city_pack: false,
            dlss_preset: DEFAULT.into(),
            dlss_int8: "off".into(),
            rt: "hardware".into(),
            mip_bias: None,
            // KPort 1.1.0: 6, as JOGAR-KPort.cmd (19/12 A/B: 2 hitches a minute against 14-18).
            subrender_workers: 6,
            // KPort 1.1.0: on, as JOGAR-KPort.cmd (hitches 100-150/min down to 1-19/min, 19/12).
            lazy_pipelines: true,
            perf_overlay: false,
            ultrawide: false,
            allow_tearing: true,
            vsync: false,
            weather_fix: false,
            ds_triggers: true,
            ds_trigger_strength: "strong".into(),
            ds_lightbar: "dynamic".into(),
            ds_haptics: true,
            // KPort: 4 GB, as JOGAR-KPort*.cmd (the engine's own is 256 GB).
            dstorage_cache_gb: Some(4),
            use_mfg_unlocker: false,
            mfg_unlocker: PathBuf::new(),
            keyboard_mouse: false,
            // KPort: on, as JOGAR-KPort-async.cmd (fewer stutters on the RX 7600).
            async_compute: true,
            defer_lists: true,
            rt_hold_frames: Some(300),
            auto_update: true,
            share_logs: true,
            anti_lag: true,
            sherex_defaults: SHEREX_DEFAULTS,
            update_channel: "stable".into(),
            exclusive_fullscreen: false,
            rt_off: false,
            vram_saver: false,
            water_fix: false,
            fill_screen: "stretch".into(),
            prompts: "auto".into(),
            kerosene: false,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Theme {
    pub preset: String,
    pub colors: settings::Values,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            preset: "ember".into(),
            colors: Default::default(),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Config {
    pub paths: Paths,
    pub launch: LaunchOptions,
    pub theme: Theme,
}

/// Sherex AMD: brings a config saved by an older launcher to today's defaults, once. Every config
/// holds every option, so 2500 MB, the old default, is taken for the default and goes back to the
/// engine's automatic budget; any other value was chosen and stays. Whether anything changed.
fn migrate_sherex_defaults(launch: &mut LaunchOptions) -> bool {
    if launch.sherex_defaults >= SHEREX_DEFAULTS {
        return false;
    }
    if launch.sherex_defaults < 1 && launch.stream_budget == Some(2500) {
        launch.stream_budget = None;
    }
    // KPort 1.1.0 (2): the old defaults, 8 recording threads and pipelines all at start, go to
    // JOGAR-KPort.cmd's; other values were chosen and stay.
    if launch.sherex_defaults < 2 {
        if launch.subrender_workers == 8 {
            launch.subrender_workers = 6;
        }
        launch.lazy_pipelines = true;
    }
    launch.sherex_defaults = SHEREX_DEFAULTS;
    true
}

impl Config {
    pub fn initial(base: &Path) -> Self {
        let from_env = |key| {
            env::var_os(key)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let cwd = env::current_dir().ok();
        let launcher = env::current_exe().ok();
        let beside = launcher.as_deref().and_then(Path::parent);
        let game_dir = from_env("LARP_GAME_DIR")
            .or_else(|| {
                [cwd.as_deref(), beside, beside.and_then(Path::parent)]
                    .into_iter()
                    .flatten()
                    .find(|dir| dir.join(GAME_EXE).is_file())
                    .map(Path::to_owned)
            })
            .unwrap_or_default();
        let larp_exe = [beside, cwd.as_deref(), Some(game_dir.as_path())]
            .into_iter()
            .flatten()
            .filter(|dir| !dir.as_os_str().is_empty())
            .flat_map(|dir| {
                [
                    dir.join("vodka.exe"),
                    dir.join("bin").join("vodka.exe"),
                    dir.join("larp.exe"),
                    dir.join("bin").join("larp.exe"),
                ]
            })
            .find(|file| file.is_file())
            .unwrap_or_default();
        let bindings = from_env("LARP_MNK_BINDINGS").unwrap_or_else(|| {
            let file = game_dir.join("bindings.ini");
            if file.is_absolute() && file.is_file() {
                file
            } else {
                PathBuf::new()
            }
        });
        // KPort: saves and settings in %LOCALAPPDATA%\sherex-kport070 (as JOGAR-KPort*.cmd), the
        // shader and pipeline cache shared with Sherex in %LOCALAPPDATA%\sherex-amd.
        // Sherex AMD: saves, settings and caches in %LOCALAPPDATA%\sherex-amd, as the Sherex
        // launcher scripts keep them (so the F10 settings and compiled pipelines carry over).
        let sherex = env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("sherex-amd"));
        let kport = env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("sherex-kport070"));
        let data_dir = from_env("LARP_DATA_DIR").unwrap_or_else(|| {
            kport.as_ref().map_or_else(|| base.join("data"), |d| d.join("data"))
        });
        let cache_dir = from_env("LARP_CACHE_DIR").unwrap_or_else(|| {
            sherex.as_ref().map_or_else(|| base.join("cache"), |d| d.join("cache"))
        });
        Self {
            paths: Paths {
                game_dir,
                larp_exe,
                data_dir,
                bindings,
                cache_dir,
                shader_replace: from_env("LARP_SHADER_REPLACE").unwrap_or_default(),
            },
            ..Self::default()
        }
    }

    pub fn load(base: &Path) -> Result<Self> {
        let path = base.join("launcher-config.json");
        match fs::read(&path) {
            Ok(bytes) => {
                let mut config: Self = serde_json::from_slice(&bytes)
                    .with_context(|| format!("Reading {}", path.display()))?;
                let beside = env::current_exe()
                    .ok()
                    .and_then(|exe| exe.parent().map(Path::to_owned));
                let mut dirty = migrate_core_exe(&mut config.paths, beside.as_deref());
                let clamped = config.launch.subrender_workers.clamp(5, 8);
                if clamped != config.launch.subrender_workers {
                    config.launch.subrender_workers = clamped;
                    dirty = true;
                }
                if config.launch.rt != "hardware" {
                    config.launch.rt = "hardware".into();
                    dirty = true;
                }
                dirty |= migrate_sherex_defaults(&mut config.launch);
                if dirty {
                    let _ = config.save(base);
                }
                Ok(config)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::initial(base)),
            Err(error) => Err(error).with_context(|| format!("Opening {}", path.display())),
        }
    }

    pub fn save(&self, base: &Path) -> Result<()> {
        self.validate()?;
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        settings::atomic_write(&base.join("launcher-config.json"), &bytes)
    }

    pub fn validate(&self) -> Result<()> {
        let options = &self.launch;
        ensure!(
            matches!(options.console.as_str(), "series-x" | "series-s"),
            "Choose a console"
        );
        ensure!(
            options.resolution == DEFAULT
                || SETTINGS.iter().any(|def| {
                    def.key == "resolution"
                        && def
                            .choices
                            .iter()
                            .any(|choice| choice.text == options.resolution)
                }),
            "Choose a supported resolution"
        );
        ensure!(
            matches!(
                options.dlss_preset.as_str(),
                "default" | "M" | "L" | "K" | "J" | "E" | "D" | "C" | "B" | "A"
            ),
            "Choose a supported DLSS preset"
        );
        ensure!(
            matches!(
                options.dlss_int8.as_str(),
                "off"
                    | "auto-precision"
                    | "auto-performance"
                    | "m-int8"
                    | "m-perf"
                    | "l-int8"
                    | "l-perf"
            ),
            "Choose a supported DLSS INT8 mode"
        );
        ensure!(
            matches!(options.rt.as_str(), "hardware" | "off"),
            "Choose a ray tracing mode"
        );
        ensure!(
            options.mip_bias.is_none_or(f32::is_finite),
            "Mip bias must be a finite number"
        );
        ensure!(
            (5..=8).contains(&options.subrender_workers),
            "Subrender workers must be between 5 and 8"
        );
        for (label, value) in [
            ("Stream budget", options.stream_budget),
            ("Card budget", options.card_budget),
        ] {
            ensure!(
                value.is_none_or(|amount| (1..=(u64::MAX >> 20)).contains(&amount)),
                "{label} must be a positive number of MB"
            );
        }
        ensure!(
            options
                .dstorage_cache_gb
                .is_none_or(|amount| amount <= (u64::MAX >> 30)),
            "DirectStorage cache cap is too large"
        );
        ensure!(
            matches!(
                self.theme.preset.as_str(),
                "ember" | "obsidian" | "paper" | "zinc" | "chalk"
            ),
            "Unknown theme"
        );
        for (key, value) in &self.theme.colors {
            let digits = value.strip_prefix('#').unwrap_or("");
            ensure!(
                THEME_TOKENS.contains(&key.as_str())
                    && digits.len() == 6
                    && digits.bytes().all(|digit| digit.is_ascii_hexdigit()),
                "Invalid theme color {key}"
            );
        }
        Ok(())
    }
}

pub fn absolute(path: &Path) -> Result<PathBuf> {
    ensure!(path.is_absolute(), "Choose an absolute path");
    // Keep the user-facing Windows path syntax for arguments and environment variables.
    Ok(path.to_owned())
}

fn is_in_source_tree(path: &Path) -> bool {
    path.ancestors().any(|dir| dir.join(".larp-root").is_file())
}

pub fn writable_dir(path: &Path) -> Result<PathBuf> {
    let path = absolute(path)?;
    let parent = path
        .ancestors()
        .find(|dir| dir.exists())
        .context("This drive does not exist")?;
    let resolved = parent.canonicalize()?;
    ensure!(resolved.is_dir(), "{} is a file", parent.display());
    ensure!(
        !is_in_source_tree(&resolved),
        "Choose a folder outside the LARP source tree"
    );
    Ok(path)
}

pub fn data_dir(path: &Path) -> Result<PathBuf> {
    let dir = writable_dir(path)?;
    writable_dir(&dir.join("7952987A"))?;
    Ok(dir)
}

pub fn is_launcher_exe(path: &Path) -> bool {
    let by_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| {
            n.eq_ignore_ascii_case("vodka-launcher.exe")
                || n.eq_ignore_ascii_case("larp-launcher.exe")
                || n.eq_ignore_ascii_case("sherex-launcher.exe")
                || n.eq_ignore_ascii_case("KPort.exe")
        });
    if by_name {
        return true;
    }
    if let (Ok(given), Ok(current)) = (path.canonicalize(), std::env::current_exe().and_then(|p| p.canonicalize())) {
        return given == current;
    }
    false
}

pub fn validate_path(key: &str, path: &Path) -> Result<()> {
    match key {
        "gameDir" => {
            ensure!(
                absolute(path)?.join(GAME_EXE).is_file(),
                "Select the folder containing {GAME_EXE}"
            );
        }
        "larpExe" => {
            ensure!(
                absolute(path)?.is_file()
                    && path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe")),
                "Select the VODKA executable (vodka.exe)"
            );
            ensure!(
                !is_launcher_exe(path),
                "That is the launcher itself (vodka-launcher.exe). Select vodka.exe instead."
            );
        }
        "dataDir" => {
            data_dir(path)?;
        }
        "cacheDir" => {
            writable_dir(path)?;
        }
        "shaderReplace" => {
            ensure!(
                path.as_os_str().is_empty() || absolute(path)?.is_dir(),
                "Select a shader replacement folder"
            );
        }
        "bindings" | "mfgUnlocker" => {
            let ext = if key == "bindings" { "ini" } else { "dll" };
            ensure!(
                path.as_os_str().is_empty()
                    || (absolute(path)?.is_file()
                        && path
                            .extension()
                            .is_some_and(|given| given.eq_ignore_ascii_case(ext))),
                "Select an existing .{ext} file"
            );
        }
        _ => anyhow::bail!("Unknown path field"),
    }
    Ok(())
}

pub fn migrate_core_exe(paths: &mut Paths, beside: Option<&Path>) -> bool {
    // Sherex AMD: a shader folder that no longer exists (the install was moved) is forgotten, so
    // the one beside vodka.exe is used.
    let mut changed = false;
    if !paths.shader_replace.as_os_str().is_empty() && !paths.shader_replace.is_dir() {
        paths.shader_replace = PathBuf::new();
        changed = true;
    }
    migrate_core_exe_path(paths, beside) || changed
}

fn migrate_core_exe_path(paths: &mut Paths, beside: Option<&Path>) -> bool {
    let is_legacy_name = paths
        .larp_exe
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("larp.exe"));
    if is_legacy_name
        && let Some(parent) = paths.larp_exe.parent()
    {
        let sibling = parent.join("vodka.exe");
        if sibling.is_file() {
            paths.larp_exe = sibling;
            return true;
        }
    }
    if (paths.larp_exe.as_os_str().is_empty() || !paths.larp_exe.is_file())
        && let Some(dir) = beside
    {
        let beside_vodka = dir.join("vodka.exe");
        if beside_vodka.is_file() {
            paths.larp_exe = beside_vodka;
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_default_stream_budget_goes_back_to_automatic_once() {
        // A config of an older launcher: every option saved, no `sherexDefaults`.
        let mut old: Config = serde_json::from_str(r#"{"launch": {"streamBudget": 2500}}"#).unwrap();
        assert_eq!(old.launch.sherex_defaults, 0);
        assert!(migrate_sherex_defaults(&mut old.launch));
        assert_eq!(old.launch.stream_budget, None);
        // Chosen again later, 2500 stays.
        old.launch.stream_budget = Some(2500);
        assert!(!migrate_sherex_defaults(&mut old.launch));
        assert_eq!(old.launch.stream_budget, Some(2500));
        // Another value was chosen: it stays.
        let mut chosen: Config = serde_json::from_str(r#"{"launch": {"streamBudget": 3000}}"#).unwrap();
        migrate_sherex_defaults(&mut chosen.launch);
        assert_eq!(chosen.launch.stream_budget, Some(3000));
        // A new install: automatic, nothing to bring over, Anti-Lag 2 on.
        let mut new = LaunchOptions::default();
        assert_eq!(new.stream_budget, None);
        assert!(new.anti_lag);
        assert!(!migrate_sherex_defaults(&mut new));
    }

    #[test]
    fn a_kport_1_0_config_moves_to_the_cmd_threads_and_lazy_pipelines() {
        let mut old: Config = serde_json::from_str(
            r#"{"launch": {"sherexDefaults": 1, "subrenderWorkers": 8, "lazyPipelines": false}}"#,
        )
        .unwrap();
        assert!(migrate_sherex_defaults(&mut old.launch));
        assert_eq!(old.launch.subrender_workers, 6);
        assert!(old.launch.lazy_pipelines);
        let mut chosen: Config =
            serde_json::from_str(r#"{"launch": {"sherexDefaults": 1, "subrenderWorkers": 4}}"#).unwrap();
        migrate_sherex_defaults(&mut chosen.launch);
        assert_eq!(chosen.launch.subrender_workers, 4);
    }

    #[test]
    fn dlss_int8_defaults_to_off_and_validates_modes() {
        let mut config: Config =
            serde_json::from_str(r#"{"launch": {"dlssPreset": "K"}}"#).unwrap();
        assert_eq!(config.launch.dlss_int8, "off");
        for mode in [
            "off",
            "auto-precision",
            "auto-performance",
            "m-int8",
            "m-perf",
            "l-int8",
            "l-perf",
        ] {
            config.launch.dlss_int8 = mode.into();
            config.validate().unwrap();
        }
        config.launch.dlss_int8 = "unsupported".into();
        assert_eq!(
            config.validate().unwrap_err().to_string(),
            "Choose a supported DLSS INT8 mode"
        );
    }

    #[test]
    fn a_saved_rt_off_stays_and_the_new_options_have_defaults() {
        // Sherex AMD 1.16.28: ray tracing off is offered again (experimental).
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("launcher-config.json"),
            r#"{"launch": {"rtOff": true}}"#,
        )
        .unwrap();
        let loaded = Config::load(dir.path()).unwrap();
        assert!(loaded.launch.rt_off);
        assert_eq!(loaded.launch.prompts, "auto");
        assert!(!loaded.launch.kerosene);
    }

    #[test]
    fn migrates_legacy_rt_off_to_hardware() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("launcher-config.json"),
            r#"{"launch": {"rt": "off"}}"#,
        )
        .unwrap();
        let loaded = Config::load(dir.path()).unwrap();
        assert_eq!(loaded.launch.rt, "hardware");
    }

    #[test]
    fn migrates_legacy_larp_exe_to_vodka_exe() {
        let dir = tempfile::tempdir().unwrap();
        let legacy = dir.path().join("larp.exe");
        let vodka = dir.path().join("vodka.exe");
        fs::write(&legacy, b"old").unwrap();
        fs::write(&vodka, b"new").unwrap();
        let mut paths = Paths {
            larp_exe: legacy,
            ..Paths::default()
        };
        assert!(migrate_core_exe(&mut paths, None));
        assert_eq!(paths.larp_exe, vodka);
    }

    #[test]
    fn config_round_trips_paths_launch_and_palette() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config::initial(dir.path());
        config.launch.resolution = "2560x1440".into();
        config.launch.card_budget = Some(6144);
        config.theme.preset = "paper".into();
        config
            .theme
            .colors
            .insert("accent".into(), "#333333".into());
        config.save(dir.path()).unwrap();
        assert_eq!(Config::load(dir.path()).unwrap(), config);
        config
            .theme
            .colors
            .insert("accent".into(), "#xyzxyz".into());
        assert!(config.save(dir.path()).is_err());
        assert_eq!(
            Config::load(dir.path()).unwrap().theme.colors["accent"],
            "#333333"
        );
    }
}
