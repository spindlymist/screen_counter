use std::{ffi::OsString, fs::File, io::{BufReader, Read, Seek, SeekFrom}, path::PathBuf};

use anyhow::Result;
use imgui_app::dear_imgui_rs::{TableColumnFlags, TableColumnSetup, TableColumnWidth, TableFlags, TableSizingPolicy, Ui};
use libks::map_bin::parse_map_gzipped;

use crate::{analysis::{LevelMetrics, detailed_count_file, detailed_count_screen_data}, widgets::{error_display_with_headline, text_centered}};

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

pub fn build_ui(state: &mut State, ui: &Ui, _ex: imgui_app::Extras) {
    // let _window = ui.child_window("Rage")
    //     .child_flags(ChildFlags::ALWAYS_AUTO_RESIZE)
    //     .begin();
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
            ui.table("##MetricsTable")
                .flags(TableFlags::BORDERS)
                .sizing_policy(TableSizingPolicy::FixedFit)
                .outer_size([-1.0, 0.0])
                .column("Category").done()
                .add_column(TableColumnSetup {
                    name: "Count",
                    flags: TableColumnFlags::empty(),
                    width: Some(TableColumnWidth::Stretch(0.0)),
                    indent: None,
                    user_id: None,
                })
                .add_column(TableColumnSetup {
                    name: "%",
                    flags: TableColumnFlags::empty(),
                    width: Some(TableColumnWidth::Stretch(0.0)),
                    indent: None,
                    user_id: None,
                })
            .build(|ui| {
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
            });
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
