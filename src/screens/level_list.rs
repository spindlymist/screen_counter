use std::{borrow::Cow, cmp::Ordering, fs, ops::{Deref, DerefMut}, path::{Path, PathBuf}};

use imgui_app::{Fonts, ImguiExt, dear_imgui_rs};
use dear_imgui_rs::{
    Key,
    MultiSelectIndexStorage,
    MultiSelectFlags,
    MultiSelectUserData,
    SelectableFlags,
    StyleColor,
    StyleVar,
    TableColumnFlags,
    TableColumnSetup,
    TableColumnUserData,
    TableColumnWidth,
    TableFlags,
    TableSizingPolicy,
    Ui,
    table::SortDirection
};

use crate::{
    analysis::{AnalysisFlags, detailed_metrics_from_file},
    metrics::{LevelMetrics, Metric},
    tooltips::*,
    widgets::{error_display_with_headline, text_centered, tooltip_wrapped},
};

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
    levels: LevelList,
    filter: String,
    invert_counts: bool,
    show_percentages: bool,
    lock_sort: bool,
    flags: AnalysisFlags,
    metric_col_widths: [f32; N_METRIC_COLS],
}

impl State {
    pub fn new(ks_path: PathBuf) -> Self {
        Self::Enumerating {
            ks_path,
        }
    }
}

#[repr(transparent)]
pub struct LevelList(Vec<LevelListItem>);

pub struct LevelListItem {
    is_visible: bool,
    is_selected: bool,
    abs_path: PathBuf,
    display_name: String,
    search_name: String,
    metrics: Option<LevelMetrics>,
    error: Option<anyhow::Error>,
}

pub fn build_ui(state: &mut State, ui: &Ui, ex: imgui_app::Extras) {
    match state {
        State::Enumerating { ks_path } => {
            let worlds_dir = ks_path.join("Worlds");
            match list_levels(&worlds_dir) {
                Ok(mut levels) => {
                    if let Some(level) = levels.first_mut() {
                        level.is_selected = true;
                    }
                    let col_widths = measure_columns(ui, &ex.fonts);
                    let browsing_state = BrowsingState {
                        levels,
                        filter: String::new(),
                        invert_counts: false,
                        show_percentages: false,
                        lock_sort: true,
                        flags: AnalysisFlags::IgnoreLiquids,
                        metric_col_widths: col_widths,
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

const TABLE_METRIC_COLS: [Metric; 4] = [
    Metric::Total,
    Metric::Nonempty,
    Metric::Interactive,
    Metric::Collision,
];
const N_METRIC_COLS: usize = TABLE_METRIC_COLS.len();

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
            filter_levels(&mut state.levels, &state.filter.to_lowercase());
        }
    }
    
    if ui.button("Count selected") {
        for level in &mut state.levels {
            if level.is_selected {
                count_screens(level);
            }
        }
    }
    
    ui.same_line();
    if ui.button("Count all") {
        for level in &mut state.levels {
            if level.is_visible {
                count_screens(level);
            }
        }
    }
    
    let mut invalidate_sort = false;

    ui.same_line();
    ui.checkbox("Show percentages", &mut state.show_percentages);
    if ui.is_item_edited() {
        invalidate_sort = true;
    }
    
    ui.same_line();
    ui.checkbox("Lock sort", &mut state.lock_sort);
    if ui.is_item_edited() {
        invalidate_sort = true;
    }
    if ui.is_item_hovered() {
        tooltip_wrapped(ui, TOOLTIP_LOCK_SORT, 0.0);
    }
    
    ui.same_line();
    ui.checkbox("Invert counts", &mut state.invert_counts);
    if ui.is_item_edited() {
        invalidate_sort = true;
    }
    
    ui.same_line();
    let mut exclude_duplicates = state.flags.contains(AnalysisFlags::Unique);
    ui.checkbox("Exclude exact duplicates", &mut exclude_duplicates);
    if ui.is_item_edited() {
        state.flags.set(AnalysisFlags::Unique, exclude_duplicates);
        invalidate_sort = true;
    }
    if ui.is_item_hovered() {
        tooltip_wrapped(ui, TOOLTIP_EXCLUDE_DUPLICATES, 0.0);
    }
    
    ui.same_line();
    let mut ignore_liquids = state.flags.contains(AnalysisFlags::IgnoreLiquids);
    ui.checkbox("Ignore liquids", &mut ignore_liquids);
    if ui.is_item_edited() {
        state.flags.set(AnalysisFlags::IgnoreLiquids, ignore_liquids);
        invalidate_sort = true;
    }
    if ui.is_item_hovered() {
        tooltip_wrapped(ui, TOOLTIP_IGNORE_LIQUIDS, 0.0);
    }
    
    if state.lock_sort {
        invalidate_sort = false;
    }
    
    // Keyboard controls
    let mut scroll_to: Option<usize> = None;
    if ui.is_key_pressed(Key::DownArrow)
        && let Some(first_selected) = state.levels.get_first_selected_index()
        && let Some(new_selected) = state.levels.get_unfiltered_index_after(first_selected)
    {
        state.levels.set_selected_index(new_selected);
        scroll_to = Some(new_selected);
    }
    else if ui.is_key_pressed(Key::UpArrow)
        && let Some(first_selected) = state.levels.get_first_selected_index()
        && let Some(new_selected) = state.levels.get_unfiltered_index_before(first_selected)
    {
        state.levels.set_selected_index(new_selected);
        scroll_to = Some(new_selected);
    }
    else if ui.is_key_pressed(Key::Home)
        && let Some(new_selected) = state.levels.get_unfiltered_index_first()
    {
        state.levels.set_selected_index(new_selected);
        scroll_to = Some(new_selected);
    }
    else if ui.is_key_pressed(Key::End)
        && let Some(new_selected) = state.levels.get_unfiltered_index_last()
    {
        state.levels.set_selected_index(new_selected);
        scroll_to = Some(new_selected);
    }
    
    let mut metric_cols = TABLE_METRIC_COLS.clone();
    if state.invert_counts {
        for metric in &mut metric_cols {
            metric.invert();
        }
    }
    
    // Table
    const N_TABLE_COLS: usize = 2;
    let table_height = ui.get_content_region_avail()[1] - unsafe {
        ui.style().item_spacing()[1] + ui.text_line_height()
    };
    let mut table_builder = ui.table("##LevelsTable")
        .flags(TableFlags::SORTABLE | TableFlags::BORDERS | TableFlags::SCROLL_Y)
        .sizing_policy(TableSizingPolicy::FixedFit)
        .outer_size([-1.0, table_height])
        .add_column(TableColumnSetup {
            name: "Level",
            flags: TableColumnFlags::NONE,
            width: Some(TableColumnWidth::Stretch(0.0)),
            indent: None,
            user_data: TableColumnUserData::default()
        });
    
    for (i, column) in metric_cols.iter().enumerate() {
        let name = match column.tooltip() {
            Some(_) => Cow::from(format!("{} {TOOLTIP_SYMBOL}", column.display())),
            _ => Cow::from(column.display()),
        };
        table_builder = table_builder.column(name)
            .width(state.metric_col_widths[i])
            .done();
    }
    
    table_builder.build(|ui| {
        ui.table_setup_scroll_freeze(N_TABLE_COLS, 1);
        
        ui.table_next_row();
        for i in 0..ui.table_get_column_count() {
            ui.table_set_column_index(i);
            let name = ui.table_get_column_name(i);
            let _id = ui.push_id(i);
            if i > 0 {
                ui.table_header(name);
                if let Some(tooltip) = metric_cols[i - 1].tooltip() && ui.is_item_hovered() {
                    tooltip_wrapped(ui, tooltip, 0.0);
                }
            }
            else {
                ui.table_header(name)
            }
        }
        
        if let Some(mut specs) = ui.table_get_sort_specs()
            && (specs.is_dirty() || invalidate_sort)
            && let Some(spec) = specs.iter().next()
        {
            // Sort levels
            match (spec.column_index.get(), spec.sort_direction) {
                (i @ 1.., sort_order) => {
                    let metric = metric_cols[i - 1];
                    let descending = sort_order == SortDirection::Descending;
                    state.levels.sort_by(|a, b| {
                        compare_level_list_items(a, b, metric, state.flags, state.show_percentages, descending)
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
            specs.clear_dirty(ui);
        }
        
        ui.with_multi_select(
            MultiSelectFlags::CLEAR_ON_ESCAPE,
            None,
            state.levels.len(),
            |multi_select| {
                multi_select.apply_begin_requests_indexed(&mut state.levels);
                
                for (i, level) in state.levels.iter().enumerate() {
                    if !level.is_visible {
                        continue;
                    }
                    
                    ui.table_next_row();
                    ui.table_next_column();
                    multi_select.set_next_item_selection_user_data(i as MultiSelectUserData);
                    
                    if scroll_to == Some(i) {
                        ui.set_scroll_here_y(0.5);
                        ui.set_keyboard_focus_here();
                    }
                    
                    ui.selectable_config(&level.display_name)
                        .selected(level.is_selected)
                        .flags(SelectableFlags::SPAN_ALL_COLUMNS)
                        .build();
                    
                    if !ui.is_item_visible() {
                        continue;
                    }
                    
                    let Some(metrics) = &level.metrics else { continue };
                    let _font = ui.push_font(ex.fonts.mono);
                    for metric in metric_cols {
                        ui.table_next_column();
                        let cell_text =
                            if state.show_percentages {
                                let percent = metrics.percent(metric, state.flags);
                                percent_to_string(percent)
                            }
                            else {
                                let count = metrics.count(metric, state.flags);
                                count.to_string()
                            };
                        let [width, _] = ui.calc_text_size(&cell_text);
                        ui.align_next_item_right(width);
                        ui.text(cell_text);
                    }
                }
            }).apply_requests_indexed(&mut state.levels);
    });
    
    text_centered(ui, "F1: Toggle tooltips");
}

fn count_screens(level: &mut LevelListItem) {
    match detailed_metrics_from_file(&level.abs_path.join("Map.bin")) {
        Ok(metrics) => level.metrics = Some(metrics),
        Err(err) => level.error = Some(err.into())
    }
}

fn list_levels(worlds_dir: &Path) -> anyhow::Result<LevelList> {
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
            is_visible: true,
            is_selected: false,
            abs_path: std::path::absolute(level_path)?,
            search_name: level_name.to_lowercase(),
            display_name: level_name,
            metrics: None,
            error: None,
        };
        levels.push(level);
    }
    
    Ok(LevelList(levels))
}

fn filter_levels(levels: &mut [LevelListItem], filter: &str) {
    for level in levels {
        level.is_visible = level.search_name.contains(filter);
        if !level.is_visible {
            level.is_selected = false;
        }
    }
}

fn percent_to_string(percent: f32) -> String {
    if percent == 100.0 {
        String::from("100%")
    }
    else {
        format!("{percent:.1}%")
    }
}

fn compare_level_list_items(
    a: &LevelListItem,
    b: &LevelListItem,
    metric: Metric,
    flags: AnalysisFlags,
    by_percentage: bool,
    descending: bool,
) -> Ordering {
    match (&a.metrics, &b.metrics) {
        (Some(metrics_a), Some(metrics_b)) => {
            let ordering =
                if by_percentage {
                    metrics_a.percent(metric, flags)
                        .total_cmp(&metrics_b.percent(metric, flags))
                }
                else {
                    metrics_a.count(metric, flags)
                        .cmp(&metrics_b.count(metric, flags))
                };
            if descending { ordering.reverse() } else { ordering }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal
    }
}

fn calc_sort_arrow_width(ui: &Ui) -> f32 {
    f32::floor(
        ui.current_font_size() * 0.65
        + unsafe { ui.style().frame_padding()[0] }
    )
}

fn measure_columns(ui: &Ui, fonts: &Fonts) -> [f32; N_METRIC_COLS] {
    let arrow_width = calc_sort_arrow_width(ui);
    let max_count_width = {
        let _font = ui.push_font(fonts.mono);
        ui.calc_text_size("9999999")[0]
    };
    let mut col_widths = [0f32; N_METRIC_COLS];
    
    for (i, metric) in TABLE_METRIC_COLS.iter().enumerate() {
        let label_normal = match metric.tooltip() {
            Some(_) => Cow::from(format!("{metric} {TOOLTIP_SYMBOL}")),
            None => Cow::from(metric.display()),
        };
        let width_normal = ui.calc_text_size(&label_normal)[0];
        
        let metric_inverted = metric.inverted();
        let label_inverted = match metric.tooltip() {
            Some(_) => Cow::from(format!("{metric_inverted} {TOOLTIP_SYMBOL}")),
            None => Cow::from(metric_inverted.display()),
        };
        let width_inverted = ui.calc_text_size(&label_inverted)[0];
        
        col_widths[i] = max_count_width.max(width_normal).max(width_inverted) + arrow_width;
    }
    
    col_widths
}

impl LevelList {
    pub fn get_first_selected_index(&self) -> Option<usize> {
        self.0.iter().position(|level| level.is_selected)
    }
    
    pub fn get_unfiltered_index_first(&self) -> Option<usize> {
        self.0.iter().position(|level| level.is_visible)
    }
    
    pub fn get_unfiltered_index_last(&self) -> Option<usize> {
        self.0.iter().rposition(|level| level.is_visible)
    }
    
    pub fn get_unfiltered_index_before(&self, index: usize) -> Option<usize> {
        self.0[..index].iter().rposition(|level| level.is_visible)
    }
    
    pub fn get_unfiltered_index_after(&self, index: usize) -> Option<usize> {
        self.0[index + 1..].iter()
            .position(|level| level.is_visible)
            .map(|i| index + 1 + i)
    }
    
    pub fn set_selected_index(&mut self, index: usize) {
        for level in &mut self.0 {
            level.is_selected = false;
        }
        self.0[index].is_selected = true;
    }
}

impl<'a> IntoIterator for &'a LevelList {
    type Item = &'a LevelListItem;
    type IntoIter = std::slice::Iter<'a, LevelListItem>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a mut LevelList {
    type Item = &'a mut LevelListItem;
    type IntoIter = std::slice::IterMut<'a, LevelListItem>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

impl Deref for LevelList {
    type Target = Vec<LevelListItem>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for LevelList {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl MultiSelectIndexStorage for LevelList {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn is_selected(&self, index: usize) -> bool {
        self.0[index].is_selected
    }

    fn set_selected(&mut self, index: usize, selected: bool) {
        self.0[index].is_selected = selected;
    }
}
