use std::{ffi::OsString, fs::File, io::{BufReader, Read, Seek, SeekFrom}, path::PathBuf};

use anyhow::Result;
use imgui::{TableColumnFlags, TableColumnSetup, TableFlags, Ui};
use libks::map_bin::{parse_map_file, parse_map_gzipped};

use crate::{analysis::{LevelMetrics, detailed_count_file, detailed_count_screen_data}, imgui_ext::ImguiExt, widgets::{error_display_with_headline, text_centered}};

pub enum State {
    Processing {
        source: Source,
    },
    Error {
        file_name: String,
        error: anyhow::Error,
    },
    Report {
        file_name: String,
        metrics: LevelMetrics,
    },
}

#[derive(Debug, Clone)]
pub enum Source {
    MapBin(PathBuf),
    KnyttBin(PathBuf),
}

impl State {
    pub fn from_map_bin(path: PathBuf) -> Self {
        Self::Processing {
            source: Source::MapBin(path),
        }
    }
    
    pub fn from_knytt_bin(path: PathBuf) -> Self {
        Self::Processing {
            source: Source::KnyttBin(path),
        }
    }
}

pub fn build_ui(state: &mut State, ui: &Ui, _ex: crate::support::Extras) {
    let _window = ui.child_window("Rage")
        .always_auto_resize(true)
        .begin();
    match state {
        State::Processing { source } => {
            match count_screens(source) {
                Ok(metrics) => {
                    *state = State::Report {
                        file_name: source.file_name(),
                        metrics,
                    };
                }
                Err(err) => {
                    *state = State::Error {
                        file_name: source.file_name(),
                        error: err,
                    };
                }
            }
        }
        State::Error { file_name, error } => {
            ui.text(file_name);
            error_display_with_headline(ui, "An error occurred while processing the file:", error);
        }
        State::Report { file_name, metrics } => {
            text_centered(ui, file_name);
            const N_COLS: usize = 3;
            let outer_size = [-1.0, 0.0];
            let flags = TableFlags::SIZING_FIXED_FIT | TableFlags::BORDERS;
            if let Some(_table) = ui.begin_table_with_sizing("##MetricsTable", N_COLS, flags, outer_size, 0.0) {
                ui.table_setup_column("Category");
                ui.table_setup_column_with(TableColumnSetup {
                    name: "Count",
                    flags: TableColumnFlags::WIDTH_STRETCH,
                    init_width_or_weight: 0.0,
                    user_id: ui.new_id_int(0),
                });
                ui.table_setup_column_with(TableColumnSetup {
                    name: "%",
                    flags: TableColumnFlags::WIDTH_STRETCH,
                    init_width_or_weight: 0.0,
                    user_id: ui.new_id_int(0),
                });
                ui.table_headers_row();
                
                ui.table_next_column();
                ui.text("Total");
                ui.table_next_column();
                ui.text(metrics.n_screens.to_string());
                ui.table_next_column();
                ui.text("-");
                
                ui.table_next_column();
                ui.text("Unique");
                ui.table_next_column();
                ui.text(metrics.n_unique.to_string());
                ui.table_next_column();
                ui.text(format!("{:.1}%", (metrics.n_unique as f32 / metrics.n_screens as f32) * 100.0));
                
                ui.table_next_column();
                ui.text("Empty");
                ui.table_next_column();
                ui.text(metrics.n_empty.to_string());
                ui.table_next_column();
                ui.text(format!("{:.1}%", (metrics.n_empty as f32 / metrics.n_screens as f32) * 100.0));
                
                ui.table_next_column();
                ui.text("No gameplay");
                ui.table_next_column();
                ui.text(metrics.n_no_gameplay.to_string());
                ui.table_next_column();
                ui.text(format!("{:.1}%", (metrics.n_no_gameplay as f32 / metrics.n_screens as f32) * 100.0));
            }
        }
    }
}

fn count_screens(source: &Source) -> Result<LevelMetrics> {
    match source {
        Source::MapBin(path) => {
            let metrics = detailed_count_file(&path)?;
            Ok(metrics)
        }
        Source::KnyttBin(path) => {
            let headers = libks::knytt_bin::parse_headers(&path)?;
            let Some(header) = headers.iter()
                .rfind(|header| {
                    header.path.to_str()
                        .is_some_and(|path| path.eq_ignore_ascii_case("map.bin"))
                })
                else {
                    anyhow::bail!("Map.bin was missing from the .knytt.bin file.");
                };

            let contents = {
                let file = File::open(&path)?;
                let mut reader = BufReader::new(file);
                let mut buffer = Vec::<u8>::with_capacity(header.size);
                unsafe { buffer.set_len(header.size); }
                reader.seek(SeekFrom::Start(header.offset))?;
                reader.read_exact(&mut buffer)?;
                buffer
            };
            
            let (screens, _warnings) = parse_map_gzipped(contents.as_slice())?;
            let metrics = detailed_count_screen_data(&screens);
            Ok(metrics)
        }
    }
}

impl Source {
    fn file_name(&self) -> String {
        match self {
            Source::MapBin(path) => {
                path.parent()
                    .unwrap_or(path)
                    .file_name()
                    .unwrap_or(&OsString::new())
                    .to_string_lossy()
                    .into_owned()
            }
            Source::KnyttBin(path) => {
                path.file_name()
                    .unwrap_or(&OsString::new())
                    .to_string_lossy()
                    .into_owned()
            }
        }
    }
}
