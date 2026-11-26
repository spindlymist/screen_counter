use std::{borrow::Cow, ffi::OsString, fs::File, io::{BufReader, Read, Seek, SeekFrom}, path::PathBuf};

use anyhow::Result;
use imgui_app::{Fonts, ImguiExt};
use imgui_app::dear_imgui_rs::{TableFlags, TableSizingPolicy, Ui};
use libks::{knytt_bin::KnyttBinHeader, map_bin::parse_map_gzipped};

use crate::{
    analysis::{AnalysisFlags, detailed_metrics_from_file, detailed_metrics_from_screen_data, normalize_screen_data, parse_ocos},
    metrics::{LevelMetrics, Metric},
    tooltips::*,
    widgets::{error_display_with_headline, text_centered, tooltip_wrapped},
};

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
        content_height: f32,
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
const TABLE_COLS: [(&'static str, Option<&'static str>); N_TABLE_COLS] = [
    ("Category", None),
    ("Total", None),
    ("%", None),
    ("Unique", Some(TOOLTIP_UNIQUE)),
    ("%", None),
    ("Duplicates", Some(TOOLTIP_DUPLICATES)),
    ("%", None),
];

const N_TABLE_ROWS: usize = 7;
const TABLE_ROWS: [Metric; N_TABLE_ROWS] = [
    Metric::Total,
    Metric::Empty,
    Metric::Nonempty,
    Metric::Interactive,
    Metric::Noninteractive,
    Metric::Collision,
    Metric::Collisionless,
];

pub fn build_ui(state: &mut State, ui: &Ui, ex: imgui_app::Extras) {
    const TITLE_FONT_SIZE: f32 = 24.0;
    
    match state {
        State::Processing { source } => {
            match count_screens(source) {
                Ok(metrics) => {
                    let flags = AnalysisFlags::IgnoreLiquids;
                    let (table_width, table_height, col_widths) = measure_table(ui, &ex.fonts);
                    let item_spacing_y = unsafe { ui.style().item_spacing()[1] };
                    let content_height =
                        TITLE_FONT_SIZE
                        + item_spacing_y
                        + table_height
                        + item_spacing_y
                        + ui.frame_height();
                    *state = State::Report {
                        file_name: source.file_name(),
                        metrics,
                        flags,
                        content_height,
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
        State::Report { file_name, metrics, flags, content_height, table_width, col_widths } => {
            let avail_height = ui.content_region_avail_height();
            if *content_height < avail_height {
                let new_cursor_y = (ui.cursor_pos_y() + (avail_height - *content_height) / 2.0).round();
                ui.set_cursor_pos_y(new_cursor_y);
            }
            
            {
                let _font = ui.push_font_with_size(None, TITLE_FONT_SIZE);
                text_centered(ui, file_name);
            }
            
            ui.align_next_item_center(*table_width);
            let _table_alignment_group = ui.begin_group();
            
            let mut table_builder = ui.table("##MetricsTable")
                .flags(TableFlags::BORDERS | TableFlags::NO_HOST_EXTEND_X)
                .sizing_policy(TableSizingPolicy::FixedFit);
            for i in 0..N_TABLE_COLS {
                let name = table_col_label(i);
                table_builder = table_builder.column(name)
                    .width(col_widths[i])
                    .done();
            }
            
            table_builder.build(|ui| {
                // Headers row
                ui.table_next_row();
                for i in 0..ui.table_get_column_count() {
                    let (_, tooltip) = TABLE_COLS[i];
                    
                    ui.table_set_column_index(i);
                    let name = ui.table_get_column_name(i);
                    let _id = ui.push_id(i);
                    
                    // Alignment
                    if i > 0 {
                        let [width, _] = ui.calc_text_size(name);
                        ui.align_next_item_right(width);
                    }
                    
                    ui.table_header(name);
                    if let Some(tooltip) = tooltip && ui.is_item_hovered() {
                        tooltip_wrapped(ui, tooltip, 0.0);
                    }
                }
                
                // Data rows
                let grand_total = metrics.grand_total() as f32;
                for (i, &metric) in TABLE_ROWS.iter().enumerate() {
                    let total = metrics.count(metric, *flags);
                    let total_percent = metrics.percent(metric, *flags);
                    let unique = metrics.count(metric, *flags | AnalysisFlags::Unique);
                    let unique_percent = metrics.percent(metric, *flags | AnalysisFlags::Unique);
                    let duplicates = total - unique;
                    let duplicates_percent = duplicates as f32 / grand_total * 100.0;
                    
                    ui.table_next_column();
                    ui.text(table_row_label(i));
                    if let Some(tooltip) = metric.tooltip() && ui.is_item_hovered() {
                        tooltip_wrapped(ui, tooltip, 0.0);
                    }
                    
                    let _font = ui.push_font(ex.fonts.mono);
                    for cell in [
                        total.to_string(),
                        percent_to_string(total_percent),
                        unique.to_string(),
                        percent_to_string(unique_percent),
                        duplicates.to_string(),
                        percent_to_string(duplicates_percent),
                    ] {
                        ui.table_next_column();
                        ui.align_next_item_right(ui.calc_text_size(&cell)[0]);
                        ui.text(cell);
                    }
                }
            });
            
            let mut ignore_liquids = flags.contains(AnalysisFlags::IgnoreLiquids);
            ui.checkbox("Ignore liquids", &mut ignore_liquids);
            if ui.is_item_hovered() {
                tooltip_wrapped(ui, TOOLTIP_IGNORE_LIQUIDS, 0.0);
            }
            if ui.is_item_edited() {
                flags.set(AnalysisFlags::IgnoreLiquids, ignore_liquids);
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
            let (mut screens, _) = parse_map_gzipped(buffer.as_slice())?;
            normalize_screen_data(&mut screens);
            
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

fn table_col_label(index: usize) -> Cow<'static, str> {
    let (name, tooltip) = &TABLE_COLS[index];
    match tooltip {
        Some(_) => Cow::from(format!("{name} {TOOLTIP_SYMBOL}")),
        None => Cow::from(*name)
    }
}

fn table_row_label(index: usize) -> Cow<'static, str> {
    let metric = TABLE_ROWS[index];
    match metric.tooltip() {
        Some(_) => Cow::from(format!("{} {TOOLTIP_SYMBOL}", metric.display())),
        None => Cow::from(metric.display())
    }
}

fn measure_table(ui: &Ui, fonts: &Fonts) -> (f32, f32, [f32; N_TABLE_COLS]) {
    // Measure Category column
    let mut max_width_category = ui.calc_text_size(TABLE_COLS[0].0)[0];
    for i in 0..N_TABLE_ROWS {
        let label = table_row_label(i);
        let label_width = ui.calc_text_size(&label)[0];
        max_width_category = max_width_category.max(label_width);
    }
    
    // Measure count columns
    let mut max_width_count = {
        let _mono = ui.push_font(fonts.mono);
        ui.calc_text_size("9999999")[0]
    };
    for i in [1, 3, 5] {
        let label = table_col_label(i);
        let label_width = ui.calc_text_size(&label)[0];
        max_width_count = max_width_count.max(label_width);
    }
    
    // Measure percent columns
    let mut max_width_percent = {
        let _mono = ui.push_font(fonts.mono);
        ui.calc_text_size("99.9%")[0]
    };
    for i in [2, 4, 6] {
        let label = table_col_label(i);
        let label_width = ui.calc_text_size(&label)[0];
        max_width_percent = max_width_percent.max(label_width);
    }
    
    let col_widths = [
        max_width_category, // Category
        max_width_count,    // Total
        max_width_percent,  // %
        max_width_count,    // Unique
        max_width_percent,  // %
        max_width_count,    // Duplicates
        max_width_percent,  // %
    ];
    
    let total_width_of_columns: f32 = col_widths.iter().map(|f| *f).sum();
    let total_width_of_borders = (N_TABLE_COLS + 1) as f32 * unsafe { ui.style().frame_border_size() };
    let total_width_of_padding = N_TABLE_COLS as f32 * 2.0 * unsafe { ui.style().cell_padding()[0] };
    let table_width = total_width_of_columns + total_width_of_borders + total_width_of_padding;
    
    let table_row_height = ui.text_line_height() + unsafe { 2.0 * ui.style().cell_padding()[1] };
    let table_height = (N_TABLE_ROWS + 1) as f32 * table_row_height + 2.0;
    
    (table_width, table_height, col_widths)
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
