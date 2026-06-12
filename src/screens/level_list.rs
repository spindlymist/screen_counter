use std::{fs, path::{Path, PathBuf}};

use imgui_app::{ImguiExt, dear_imgui_rs::{Key, SelectableFlags, StyleColor, StyleVar, TableColumnFlags, TableColumnSetup, TableColumnWidth, TableFlags, TableSizingPolicy, Ui, table::SortDirection}};

use crate::{analysis::{LevelMetrics, Metric, detailed_count_file}, widgets::error_display_with_headline};

pub enum State {
    Enumerating {
        ks_path: PathBuf,
    },
    Error {
        error: anyhow::Error,
    },
    Browsing(BrowsingState),
}

pub struct BrowsingState {
    levels: Vec<LevelListItem>,
    filtered_indices: Vec<usize>,
    selected_index: Option<usize>,
    filter: String,
    exclude_duplicates: bool,
    invert: bool,
    show_percentages: bool,
}

impl State {
    pub fn new(ks_path: PathBuf) -> Self {
        Self::Enumerating {
            ks_path,
        }
    }
}

pub struct LevelListItem {
    abs_path: PathBuf,
    display_name: String,
    search_name: String,
    metrics: Option<LevelMetrics>,
    error: Option<anyhow::Error>,
}

impl LevelListItem {
    pub fn sort_rank(&self, metric: Metric, unique: bool) -> usize {
        self.metrics.as_ref()
            .map(|metrics| metrics.get(metric, unique))
            .unwrap_or(0)
    }
}

pub fn build_ui(state: &mut State, ui: &Ui, ex: imgui_app::Extras) {
    match state {
        State::Enumerating { ks_path } => {
            let worlds_dir = ks_path.join("Worlds");
            match list_levels(&worlds_dir) {
                Ok(levels) => {
                    let filtered_indices = Vec::from_iter(0..levels.len());
                    let selected_index = filtered_indices.first().cloned();
                    let browsing_state = BrowsingState {
                        levels,
                        filtered_indices,
                        selected_index,
                        filter: String::new(),
                        exclude_duplicates: false,
                        invert: false,
                        show_percentages: false,
                    };
                    *state = State::Browsing(browsing_state);
                }
                Err(err) => {
                    *state = State::Error {
                        error: err,
                    };
                }
            };
        }
        State::Error { error } => {
            error_display_with_headline(ui, "An error occurred while listing installed levels.", error);
        }
        State::Browsing(state) => {
            build_browsing_ui(state, ui, ex);
        }
    }
}

pub fn build_browsing_ui(state: &mut BrowsingState, ui: &Ui, ex: imgui_app::Extras) {  
    let _rounding = ui.push_style_var(StyleVar::FrameRounding(2.0));
    
    // Filter input
    {
        let mut hint_color = ui.style_color(StyleColor::Text);
        hint_color[3] *= 0.25;
        let _hint_color_token = ui.push_style_color(StyleColor::TextDisabled, hint_color);
        
        ui.set_next_item_width(-1.0);
        if ui.input_text("##Level filter", &mut state.filter)
            .hint("Filter levels")
            .build()
        {
            state.filtered_indices = filter_levels(&state.levels, &state.filter.to_lowercase());
            if let Some(ref i) = state.selected_index
                && !state.filtered_indices.contains(i)
            {
                state.selected_index.take();
            }
            
            if state.selected_index.is_none() {
                state.selected_index = state.filtered_indices.first().cloned();
            }
        }
    }
    
    {
        let _disabled = ui.begin_disabled_with_cond(state.selected_index.is_none());
        if ui.button("Count selected")
            && let Some(level) = state.selected_index.as_ref().and_then(|i| state.levels.get_mut(*i))
        {
            count_screens(level);
        }
    }
    
    ui.same_line();
    if ui.button("Count filtered") {
        for i in &state.filtered_indices {
            let level = &mut state.levels[*i];
            count_screens(level);
        }
    }
    
    let mut invalidate_sort = false;

    ui.same_line();
    ui.checkbox("Show percentages", &mut state.show_percentages);
    
    ui.same_line();
    if ui.checkbox("Exclude exact duplicates", &mut state.exclude_duplicates) {
        invalidate_sort = true;
    }
    if ui.is_item_hovered() {
        ui.tooltip_text("Egu");
    }
    
    ui.same_line();
    ui.checkbox("Ignore water", &mut true);
    if ui.is_item_hovered() {
        ui.tooltip_text("Egu");
    }
    
    ui.same_line();
    if ui.checkbox("Invert counts", &mut state.invert) {
        invalidate_sort = true;
    }
    
    // Keyboard controls
    let mut scroll_to_selected = false;
    if ui.is_key_pressed(Key::DownArrow)
        && let Some(item_index) = state.selected_index.as_mut()
        && let Some(list_index) = state.filtered_indices.iter()
            .position(|i| i == item_index)
        && let Some(new_index) = state.filtered_indices.get(list_index + 1)
    {
        *item_index = *new_index;
        scroll_to_selected = true;
    }
    else if ui.is_key_pressed(Key::UpArrow)
        && let Some(item_index) = state.selected_index.as_mut()
        && let Some(list_index) = state.filtered_indices.iter()
            .position(|i| i == item_index)
        && list_index > 0
        && let Some(new_index) = state.filtered_indices.get(list_index - 1)
    {
        *item_index = *new_index;
        scroll_to_selected = true;
    }
    else if ui.is_key_pressed(Key::Home)
        && let Some(item_index) = state.selected_index.as_mut()
        && let Some(new_index) = state.filtered_indices.first()
    {
        *item_index = *new_index;
        scroll_to_selected = true;
    }
    else if ui.is_key_pressed(Key::End)
        && let Some(item_index) = state.selected_index.as_mut()
        && let Some(new_index) = state.filtered_indices.last()
    {
        *item_index = *new_index;
        scroll_to_selected = true;
    }
    
    let mut metric_columns = [
        Metric::Total,
        Metric::Nonempty,
        Metric::Interactive,
        Metric::Collision,
    ];
    if state.invert {
        for metric in &mut metric_columns {
            metric.invert();
        }
    }
    
    // Table
    {
        const N_COLS: usize = 2;
        let mut table_builder = ui.table("##LevelsTable")
            .flags(TableFlags::SORTABLE | TableFlags::BORDERS | TableFlags::SCROLL_Y)
            .sizing_policy(TableSizingPolicy::FixedFit)
            .outer_size([-1.0, 0.0])
            .add_column(TableColumnSetup {
                name: "Level",
                flags: TableColumnFlags::NONE,
                width: Some(TableColumnWidth::Stretch(0.0)),
                indent: None,
                user_id: None,
            });
        
        for column in &metric_columns {
            table_builder = table_builder.column(column.display()).done();
        }
        
        table_builder.build(|ui| {
            ui.table_setup_scroll_freeze(N_COLS, 1);
            
            ui.table_next_row();
            for i in 0..ui.table_get_column_count() {
                ui.table_set_column_index(i);
                let name = ui.table_get_column_name(i);
                let _id = ui.push_id(i);
                ui.table_header(name)
            }
            
            if let Some(specs) = ui.table_get_sort_specs()
                && (specs.is_dirty() || invalidate_sort)
                && let Some(spec) = specs.iter().next()
            {
                let prev_selection = state.selected_index
                    .and_then(|ref i| state.levels.get(*i))
                    .map(|level| level.display_name.clone());
                
                // Sort levels
                match (spec.column_index.get(), spec.sort_direction) {
                    (i @ 1.., SortDirection::Descending) => {
                        let metric = metric_columns[i - 1];
                        state.levels.sort_by(|a, b| {
                            b.sort_rank(metric, state.exclude_duplicates)
                                .cmp(&a.sort_rank(metric, state.exclude_duplicates))
                        });
                    }
                    (i @ 1.., _) => {
                        let metric = metric_columns[i - 1];
                        state.levels.sort_by(|a, b| {
                            a.sort_rank(metric, state.exclude_duplicates)
                                .cmp(&b.sort_rank(metric, state.exclude_duplicates))
                        });
                    }
                    (_, SortDirection::Descending) => {
                        state.levels.sort_by(|a, b| {
                            b.search_name.cmp(&a.search_name)
                        });
                    }
                    (_, _) => {
                        state.levels.sort_by(|a, b| {
                            a.search_name.cmp(&b.search_name)
                        });
                    }
                };
                
                // Restore previous selection, if any
                if let Some(display_name) = prev_selection {
                    state.selected_index = state.levels.iter()
                        .position(|level| level.display_name == display_name);
                }
                
                // Reapply filter
                state.filtered_indices = filter_levels(&state.levels, &state.filter.to_lowercase());
            }
            
            for i in &state.filtered_indices {
                let level = &state.levels[*i];
                let is_selected = state.selected_index == Some(*i);
                
                if is_selected && scroll_to_selected {
                    ui.set_scroll_here_y(0.5);
                }
                
                ui.table_next_row();
                ui.table_set_column_index(0);
                if ui.selectable_config(&level.display_name)
                    .selected(is_selected)
                    .flags(SelectableFlags::SPAN_ALL_COLUMNS)
                    .build()
                {
                    state.selected_index.replace(*i);
                }
                
                if !ui.is_item_visible() {
                    continue;
                }
                
                let Some(metrics) = &level.metrics else { continue };
                let _font = ui.push_font(ex.fonts.mono);
                for metric in metric_columns {
                    ui.table_next_column();
                    let value = metrics.get(metric, state.exclude_duplicates);
                    let value_display =
                        if state.show_percentages {
                            let percent = value as f64 / metrics.total.n_total as f64 * 100.0;
                            percent_to_string(percent)
                        }
                        else {
                            value.to_string()
                        };
                    let [width, _] = ui.calc_text_size(&value_display);
                    ui.align_next_item_right(width);
                    ui.text(value_display);
                }
            }
        });
    }
}

fn count_screens(level: &mut LevelListItem) {
    let config = crate::analysis::Config {
        harmful_liquids_are_interactive: false,
    };
    match detailed_count_file(&level.abs_path.join("Map.bin"), config) {
        Ok(metrics) => level.metrics = Some(metrics),
        Err(err) => level.error = Some(err.into())
    }
}

fn list_levels(worlds_dir: &Path) -> anyhow::Result<Vec<LevelListItem>> {
    let mut levels = Vec::new();
    
    for entry in fs::read_dir(worlds_dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        
        let level_path = entry.path();
        let level_name = entry.file_name().to_string_lossy().into_owned();
        
        let map_path = level_path.join("Map.bin");
        let ini_path = level_path.join("World.ini");
        if !fs::exists(&map_path)? || !fs::exists(&ini_path)? {
            continue;
        }
        
        let level = LevelListItem {
            abs_path: std::path::absolute(level_path)?,
            search_name: level_name.to_lowercase(),
            display_name: level_name,
            metrics: None,
            error: None,
        };
        levels.push(level);
    }
    
    Ok(levels)
}

fn filter_levels(levels: &[LevelListItem], filter: &str) -> Vec<usize> {
    levels.iter()
        .enumerate()
        .filter(|(_, level)| level.search_name.contains(filter))
        .map(|(i, _)| i)
        .collect()
}

fn percent_to_string(percent: f64) -> String {
    if percent == 100.0 {
        String::from("100%")
    }
    else {
        format!("{percent:.1}%")
    }
}
