use std::{fs, path::{Path, PathBuf}};

use imgui::{Key, SelectableFlags, StyleColor, StyleVar, TableColumnFlags, TableColumnSetup, TableFlags, TableSortDirection, Ui};

use crate::{analysis::{LevelMetrics, detailed_count_file, quick_count_file}, widgets::error_display_with_headline};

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
    screen_count: Option<usize>,
    display_count: String,
    error: Option<anyhow::Error>,
}

pub fn build_ui(state: &mut State, ui: &Ui, ex: crate::support::Extras) {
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

pub fn build_browsing_ui(state: &mut BrowsingState, ui: &Ui, _ex: crate::support::Extras) {  
    let _rounding = ui.push_style_var(StyleVar::FrameRounding(2.0));
    let sidebar_width = ui.content_region_avail()[0] / 3.0 + unsafe { ui.style().item_spacing[0] };
    
    let list_group = ui.begin_group();
    
    // Filter input
    {
        let mut hint_color = ui.style_color(StyleColor::Text);
        hint_color[3] *= 0.25;
        let _hint_color_token = ui.push_style_color(StyleColor::TextDisabled, hint_color);
        
        ui.set_next_item_width(-sidebar_width);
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
    
    // Table
    {
        let flags = TableFlags::SORTABLE | TableFlags::BORDERS | TableFlags::SCROLL_Y | TableFlags::SIZING_FIXED_FIT;
        let outer_size = [-sidebar_width, 0.0];
        const N_COLS: usize = 2;
        
        if let Some(_table) = ui.begin_table_with_sizing("##LevelsTable", N_COLS, flags, outer_size, 0.0) {
            ui.table_setup_column_with(TableColumnSetup {
                name: "Level",
                flags: TableColumnFlags::WIDTH_STRETCH,
                init_width_or_weight: 0.0,
                user_id: ui.new_id_int(0),
            });
            ui.table_setup_column("Screen Count");
            ui.table_setup_scroll_freeze(N_COLS, 1);
            ui.table_headers_row();
            
            if let Some(specs) = ui.table_sort_specs_mut()
                && specs.should_sort()
                && let Some(spec) = specs.specs().iter().next()
            {
                let prev_selection = state.selected_index
                    .and_then(|ref i| state.levels.get(*i))
                    .map(|level| level.display_name.clone());
                
                // Sort levels
                match (spec.column_idx(), spec.sort_direction()) {
                    (1, Some(TableSortDirection::Descending)) =>
                        state.levels.sort_by(|a, b| {
                            b.screen_count.cmp(&a.screen_count)
                        }),
                    (1, _) =>
                        state.levels.sort_by(|a, b| {
                            a.screen_count.cmp(&b.screen_count)
                        }),
                    (_, Some(TableSortDirection::Descending)) =>
                        state.levels.sort_by(|a, b| {
                            b.search_name.cmp(&a.search_name)
                        }),
                    (_, _) =>
                        state.levels.sort_by(|a, b| {
                            a.search_name.cmp(&b.search_name)
                        }),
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
                    ui.set_scroll_here_y();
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
                
                ui.table_set_column_index(1);
                ui.text(&level.display_count);
            }
        }
    }
    
    list_group.end();
    ui.same_line();
    
    // Details
    {
        let _details_window = ui.child_window("##DetailsWindow").begin();        
        let button_size = [-1.0, 0.0];
        
        if ui.button_with_size("Count every level", button_size) {
            for level in &mut state.levels {
                count_screens(level);
            }
        }
        
        if ui.button_with_size("Count filtered only", button_size) {
            for i in &state.filtered_indices {
                let level = &mut state.levels[*i];
                count_screens(level);
            }
        }
        
        {
            let _disabled = ui.begin_disabled(state.selected_index.is_none());
            if ui.button_with_size("Count selected only", button_size)
                && let Some(level) = state.selected_index.as_ref().and_then(|i| state.levels.get_mut(*i))
            {
                count_screens(level);
            }
        }
        
        if let Some(metrics) = state.selected_index
            .and_then(|ref i| state.levels.get(*i))
            .and_then(|level| level.metrics.as_ref())
        {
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
        
        if let Some(err) = state.selected_index
            .and_then(|ref i| state.levels.get(*i))
            .and_then(|level| level.error.as_ref())
        {
            error_display_with_headline(ui, "An error occurred while counting the screens in this level:", err);
        }
    }
}

fn count_screens(level: &mut LevelListItem) {
    match detailed_count_file(&level.abs_path.join("Map.bin")) {
        Ok(metrics) => {
            level.screen_count = Some(metrics.n_screens);
            level.display_count = metrics.n_screens.to_string();
            level.metrics = Some(metrics);
        }
        Err(err) => {
            level.error = Some(err.into());
            level.display_count = "error".to_owned();
        }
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
            screen_count: None,
            display_count: String::new(),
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
