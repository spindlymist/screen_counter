#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod widgets;
mod screens {
    pub mod level_list;
    pub mod single_level;
    pub mod startup;
}
mod analysis;
mod metrics;
mod bank_data;
mod convert;
mod tooltips;
mod prefs;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use imgui_app::{dear_imgui_rs, imgui_init, platform_init, renderer_init, run};
use dear_imgui_rs::{Condition, Key, StyleColor, WindowFlags};

use libks::editions::is_ks_dir;
use screens::*;
use prefs::{Preferences, load_preferences, save_preferences};
use widgets::{are_tooltips_enabled, set_tooltips_enabled, toggle_tooltips};

struct App {
    screen: Screen,
    prefs: Preferences
}

enum Screen {
    Startup(startup::State),
    LevelList(level_list::State),
    SingleLevel(single_level::State),
}

fn main() -> Result<()> {
    env_logger::init();
    
    let mut app = init_app();
    let window_size = match &app.screen {
        Screen::SingleLevel(_) => (680, 260),
        _ => (1024, 768),
    };
    let platform = platform_init("Screen Counter", window_size, false)?;
    let renderer = renderer_init(&platform.window, platform.window.size())?;
    let mut imgui = imgui_init(platform, renderer);
    
    // Global style config
    {
        let style = imgui.imgui.style_mut();
        style.set_window_padding([8.0, 8.0]);
        style.set_window_border_size(0.0);
        style.set_color(StyleColor::PopupBg, {
            let mut color = style.color(StyleColor::PopupBg);
            color[3] = 1.0;
            color
        });
    }
    
    set_tooltips_enabled(app.prefs.show_tooltips);
    
    run(imgui, |ui, ex| {
        let (width, height) = ex.window.size();
        
        if ui.is_key_pressed(Key::F1) {
            toggle_tooltips();
            app.prefs.show_tooltips = are_tooltips_enabled();
        }
        
        ui.window("Main")
            .position([0.0, 0.0], Condition::Always)
            .size([width as f32, height as f32], Condition::Always)
            .flags(WindowFlags::NO_TITLE_BAR | WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE)
        .build(|| {
            match &mut app.screen {
                Screen::Startup(state) => startup::build_ui(state, ui, ex),
                Screen::LevelList(state) => level_list::build_ui(state, ui, ex),
                Screen::SingleLevel(state) => single_level::build_ui(state, ui, ex),
            }
        });
        
        imgui_app::Task::None
    });
    
    let _ = save_preferences(&app.prefs);

    Ok(())
}

fn init_app() -> App {
    let arg = std::env::args().nth(1).map(interpret_path_arg);
    let screen = match arg {
        Some(Ok(PathArg::MapPath(map_path))) => {
            let state = single_level::State::from_map_bin(map_path);
            Screen::SingleLevel(state)
        }
        Some(Ok(PathArg::KnyttBinPath(knytt_bin_path))) => {
            let state = single_level::State::from_knytt_bin(knytt_bin_path);
            Screen::SingleLevel(state)
        }
        Some(Ok(PathArg::KsPath(ks_path))) => {
            let state = level_list::State::new(ks_path);
            Screen::LevelList(state)
        }
        Some(Ok(PathArg::Unrecognized)) => {
            let err = anyhow::anyhow!("The path argument you provided could not be recognized. The path argument must \
                be a .bin file, .knytt.bin file, level directory, or KS directory.");
            let state = startup::State::new(err);
            Screen::Startup(state)
        }
        Some(Err(err)) => {
            let state = startup::State::new(err);
            Screen::Startup(state)
        }
        None => match find_ks() {
            Ok(Some(ks_path)) => {
                let state = level_list::State::new(ks_path);
                Screen::LevelList(state)
            }
            Ok(None) => {
                let err = anyhow::anyhow!("To use this program, place it in your KS directory or one of its \
                    subdirectories, such as 3rd Party Tools. Alternatively, you can drag a .bin, .knytt.bin, level \
                    directory, or KS directory onto it.");
                let state = startup::State::new(err);
                Screen::Startup(state)
            }
            Err(err) => {
                let state = startup::State::new(err);
                Screen::Startup(state)
            }
        }
    };
    
    let prefs = load_preferences().unwrap_or_default();
    
    App {
        screen,
        prefs
    }
}

fn find_ks() -> Result<Option<PathBuf>> {
    let mut maybe_ks_dir = std::env::current_dir()
        .context("Failed to get current directory")?;
        
    while !is_ks_dir(&maybe_ks_dir) {
        if !maybe_ks_dir.pop() {
            // Reached root without finding KS
            return Ok(None);
        }
    }
    
    Ok(Some(maybe_ks_dir.to_owned()))
}

enum PathArg {
    KsPath(PathBuf),
    MapPath(PathBuf),
    KnyttBinPath(PathBuf),
    Unrecognized,
}

fn interpret_path_arg(arg: String) -> Result<PathArg> {
    let arg: &Path = arg.as_ref();
    let meta = std::fs::metadata(&arg)?;
    
    if meta.is_dir() {
        let map_path = arg.join("Map.bin");
        if std::fs::exists(&map_path)?
            && std::fs::metadata(&map_path)?.is_file()
        {
            return Ok(PathArg::MapPath(map_path));
        }
        else if is_ks_dir(arg) {
            return Ok(PathArg::KsPath(arg.to_owned()));
        }
    }
    else if meta.is_file() {
        let file_name = arg.file_name()
            .expect("A file should have a file name")
            .to_string_lossy()
            .to_ascii_lowercase();
        if file_name.ends_with(".knytt.bin") {
            return Ok(PathArg::KnyttBinPath(arg.to_owned()));
        }
        else if file_name.ends_with(".bin") {
            return Ok(PathArg::MapPath(arg.to_owned()));
        }
    }
    
    Ok(PathArg::Unrecognized)
}
