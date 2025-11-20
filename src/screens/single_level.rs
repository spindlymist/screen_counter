use std::{ffi::OsString, fs::File, io::{BufReader, Read, Seek, SeekFrom}, path::PathBuf};

use anyhow::Result;
use imgui::Ui;
use libks::map_bin::{parse_map_file, parse_map_gzipped};

use crate::{imgui_ext::ImguiExt, widgets::{error_display_with_headline, text_centered}};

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
        count: usize,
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
                Ok(count) => {
                    *state = State::Report {
                        file_name: source.file_name(),
                        count,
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
        State::Report { file_name, count } => {
            let text_height = ui.text_line_height() * 2.0 + unsafe { ui.style().item_spacing[1] };
            let avail_height = ui.content_region_avail()[1];
            let text_y = f32::max(0.0, (avail_height - text_height) / 2.0);
            ui.move_cursor_down(text_y);
            text_centered(ui, file_name);
            text_centered(ui, format!("{count} screens"));
            
        }
    }
}

fn count_screens(source: &Source) -> Result<usize> {
    match source {
        Source::MapBin(path) => {
            let screens = parse_map_file(path)?;
            Ok(screens.len())
        },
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
            Ok(screens.len())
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
