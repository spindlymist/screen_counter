use imgui_app::imgui;
use imgui::Ui;

use crate::widgets::error_display_with_headline;

pub struct State {
    error: anyhow::Error,
}

impl State {
    pub fn new(error: anyhow::Error) -> Self {
        Self {
            error
        }
    }
}

pub fn build_ui(state: &mut State, ui: &Ui, _ex: imgui_app::Extras) {
    error_display_with_headline(ui, "An error occurred during startup:", &state.error);
}
