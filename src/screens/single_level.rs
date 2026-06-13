use std::{ffi::OsString, fs::File, io::{BufReader, Read, Seek, SeekFrom}, path::PathBuf};

use anyhow::Result;
use imgui_app::{Fonts, ImguiExt};
use imgui_app::dear_imgui_rs::{TableFlags, TableSizingPolicy, Ui};
use libks::{knytt_bin::KnyttBinHeader, map_bin::parse_map_gzipped};

use crate::{analysis::{AnalysisFlags, LevelMetrics, Metric, detailed_metrics_from_file, detailed_metrics_from_screen_data, parse_ocos}, widgets::{error_display_with_headline, text_centered}};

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
        flags: AnalysisFlags,
        table_cells: Vec<String>,
        table_width: f32,
        col_widths: [f32; N_TABLE_COLS],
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

const N_TABLE_COLS: usize = 7;
const TABLE_COLS: [(&'static str, ColumnType); N_TABLE_COLS] = [
    ("Category", ColumnType::Label),
    ("Total", ColumnType::Count),
    ("%", ColumnType::Percent),
    ("Unique", ColumnType::Count),
    ("%", ColumnType::Percent),
    ("Duplicates", ColumnType::Count),
    ("%", ColumnType::Percent),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColumnType {
    Label,
    Count,
    Percent,
}

const N_TABLE_ROWS: usize = 7;
const TABLE_ROWS: [Metric; N_TABLE_ROWS] = [
    Metric::Total,
    Metric::Empty,
    Metric::Nonempty,
    Metric::Interactive,
    Metric::Noninteractive,
    Metric::Collision,
    Metric::Collisionless
];

pub fn build_ui(state: &mut State, ui: &Ui, ex: imgui_app::Extras) {
    match state {
        State::Processing { source } => {
            match count_screens(source) {
                Ok(metrics) => {
                    let flags = AnalysisFlags::IgnoreLiquids;
                    let table_cells = make_table_cells(&metrics, flags);
                    let (table_width, col_widths) = measure_table_cells(ui, &table_cells, &ex.fonts);
                    *state = State::Report {
                        file_name: source.file_name(),
                        metrics,
                        flags,
                        table_cells,
                        table_width,
                        col_widths,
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
            text_centered(ui, file_name);
            error_display_with_headline(ui, "An error occurred while processing the file:", error);
        }
        State::Report { file_name, metrics, flags, table_cells, table_width, col_widths } => {
            text_centered(ui, file_name);
            
            ui.align_next_item_center(*table_width);
            let _table_alignment_group = ui.begin_group();
            
            let mut table_builder = ui.table("##MetricsTable")
                .flags(TableFlags::BORDERS | TableFlags::NO_HOST_EXTEND_X)
                .sizing_policy(TableSizingPolicy::FixedFit);
            for (i, (label, _)) in TABLE_COLS.iter().enumerate() {
                table_builder = table_builder.column(*label)
                    .width(col_widths[i])
                    .done();
            }
            
            table_builder.build(|ui| {
                ui.table_next_row();
                for i in 0..ui.table_get_column_count() {
                    ui.table_set_column_index(i);
                    let name = ui.table_get_column_name(i);
                    let _id = ui.push_id(i);
                    match TABLE_COLS[i].1 {
                        ColumnType::Count | ColumnType::Percent => {
                            let [width, _] = ui.calc_text_size(name);
                            ui.align_next_item_right(width);
                        }
                        _ => {}
                    };
                    ui.table_header(name)
                }
                
                let mut i = 0;
                for _y in 0..TABLE_ROWS.len() {
                    for (_, col_type) in TABLE_COLS {
                        ui.table_next_column();
                        match col_type {
                            ColumnType::Count | ColumnType::Percent => {
                                let _font = ui.push_font(ex.fonts.mono);
                                ui.align_next_item_right(ui.calc_text_size(&table_cells[i])[0]);
                                ui.text(&table_cells[i]);
                            }   
                            _ => ui.text(&table_cells[i])
                        };
                        i += 1;
                    }
                }
            });
            
            let mut invalidate_flags = false;
            let mut ignore_liquids = flags.contains(AnalysisFlags::IgnoreLiquids);
            ui.checkbox("Ignore liquids", &mut ignore_liquids);
            if ui.is_item_edited() {
                flags.set(AnalysisFlags::IgnoreLiquids, ignore_liquids);
                invalidate_flags = true;
            }
            
            if invalidate_flags {
                *table_cells = make_table_cells(metrics, *flags);
                (*table_width, *col_widths) = measure_table_cells(ui, table_cells, &ex.fonts);
            }
        }
    }
}

fn count_screens(source: &Source) -> Result<LevelMetrics> {
    match source {
        Source::MapBin(path) => {
            let metrics = detailed_metrics_from_file(&path)?;
            Ok(metrics)
        }
        Source::KnyttBin(path) => {
            let headers = libks::knytt_bin::parse_headers(&path)?;
            let mut header_map_bin = None;
            let mut header_world_ini = None;
            
            for header in headers.into_iter().rev() {
                if header_map_bin.is_none()
                    && header.path.to_str().is_some_and(|path| path.eq_ignore_ascii_case("map.bin"))
                {
                    header_map_bin = Some(header);
                    if header_world_ini.is_some() { break; }
                }
                else if header_world_ini.is_none()
                    && header.path.to_str().is_some_and(|path| path.eq_ignore_ascii_case("world.ini"))
                {
                    header_world_ini = Some(header);
                    if header_map_bin.is_some() { break; }
                }
            }
            
            let Some(header_map_bin) = header_map_bin else {
                anyhow::bail!("Map.bin was missing from the .knytt.bin file.");
            };

            // Prepare for reading
            let (mut reader, mut buffer) = {
                let file = File::open(&path)?;
                let reader = BufReader::new(file);
                let size_map_bin = header_map_bin.size;
                let size_world_ini = header_world_ini.as_ref().map_or(0, |header| header.size);
                let buffer_capacity = usize::max(size_map_bin, size_world_ini);
                let buffer = Vec::<u8>::with_capacity(buffer_capacity);
                (reader, buffer)
            };
            
            read_from_knytt_bin(&mut reader, &mut buffer, &header_map_bin)?;
            let (screens, _) = parse_map_gzipped(buffer.as_slice())?;
            
            let ocos =
                if let Some(header_world_ini) = header_world_ini {
                    read_from_knytt_bin(&mut reader, &mut buffer, &header_world_ini)?;
                    let ini = libks::world_ini::load_ini_from_bytes(buffer);
                    parse_ocos(&ini)
                }
                else {
                    std::collections::HashMap::new()
                };
            
            let metrics = detailed_metrics_from_screen_data(&screens, &ocos);
            Ok(metrics)
        }
    }
}

fn read_from_knytt_bin<R: Read + Seek>(
    reader: &mut BufReader<R>,
    buffer: &mut Vec<u8>,
    header: &KnyttBinHeader
) -> std::io::Result<()> {
    buffer.resize(header.size, 0);
    reader.seek(SeekFrom::Start(header.offset))?;
    reader.read_exact(buffer)?;
    Ok(())
}

fn percent_to_string(percent: f32) -> String {
    if percent == 100.0 {
        String::from("100%")
    }
    else {
        format!("{percent:.1}%")
    }
}

fn make_table_cells(metrics: &LevelMetrics, flags: AnalysisFlags) -> Vec<String> {
    let mut cells = Vec::with_capacity(N_TABLE_ROWS * N_TABLE_COLS);
    let grand_total = metrics.grand_total() as f32;
    
    for metric in TABLE_ROWS {
        let total = metrics.count(metric, flags);
        let total_percent = metrics.percent(metric, flags);
        let unique = metrics.count(metric, flags | AnalysisFlags::Unique);
        let unique_percent = metrics.percent(metric, flags | AnalysisFlags::Unique);
        let duplicates = total - unique;
        let duplicates_percent = duplicates as f32 / grand_total * 100.0;
        
        cells.push(metric.to_string());
        cells.push(total.to_string());
        cells.push(percent_to_string(total_percent));
        cells.push(unique.to_string());
        cells.push(percent_to_string(unique_percent));
        cells.push(duplicates.to_string());
        cells.push(percent_to_string(duplicates_percent));
    }
    
    cells
}

fn measure_table_cells(ui: &Ui, cells: &[String], fonts: &Fonts) -> (f32, [f32; N_TABLE_COLS]) {
    let font = ui.push_font(fonts.mono);
    let mut col_width_by_type = [
        0.0,                             // ColumnType::Label
        ui.calc_text_size("9999999")[0], // ColumnType::Count
        ui.calc_text_size("99.9%")[0],   // ColumnType::Percent
    ];
    drop(font);
    
    // Initialize column widths with header row
    for x in 0..N_TABLE_COLS {
        let (col_name, col_type) = TABLE_COLS[x];
        let width_of_type = &mut col_width_by_type[col_type as usize];
        *width_of_type = f32::max(
            *width_of_type,
            ui.calc_text_size(col_name)[0]
        );
        if col_type == ColumnType::Label {
            for y in 0..N_TABLE_ROWS {
                let cell_text = &cells[x + y * N_TABLE_COLS];
                *width_of_type = f32::max(
                    *width_of_type,
                    ui.calc_text_size(cell_text)[0]
                );
            }
        }
    }
    
    let mut col_widths = [0.0f32; N_TABLE_COLS];
    let mut total_width_of_columns = 0.0f32;
    for x in 0..N_TABLE_COLS {
        let (_, col_type) = TABLE_COLS[x];
        col_widths[x] = col_width_by_type[col_type as usize];
        total_width_of_columns += col_widths[x];
    }
    let total_width_of_borders = (N_TABLE_COLS + 1) as f32 * unsafe { ui.style().frame_border_size() };
    let total_width_of_padding = N_TABLE_COLS as f32 * 2.0 * unsafe { ui.style().cell_padding()[0] };
    
    let table_width = total_width_of_columns + total_width_of_borders + total_width_of_padding;
    
    (table_width, col_widths)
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
