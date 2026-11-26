use imgui_app::dear_imgui_rs::Ui;

pub fn text_centered<S: AsRef<str>>(ui: &Ui, text: S) {
    let avail_width = ui.content_region_avail()[0];
    let text_width = ui.calc_text_size(text.as_ref())[0];
    let text_x = f32::max(0.0, (avail_width - text_width) / 2.0);
    let mut cursor_pos = ui.cursor_pos();
    cursor_pos[0] += text_x;
    ui.set_cursor_pos(cursor_pos);
    ui.text(text.as_ref());
}

pub fn error_display_with_headline(ui: &Ui, headline: &str, err: &anyhow::Error) {
    ui.text_wrapped(headline);
    
    ui.bullet();
    ui.text_wrapped(format!("{err}"));
    
    for cause in err.chain().skip(1) {
        ui.bullet();
        ui.text_wrapped(format!("caused by: {cause}"));
    }
}

static mut SHOW_TOOLTIPS: bool = false;

pub fn set_tooltips_enabled(enabled: bool) {
    unsafe { SHOW_TOOLTIPS = enabled; }
}

pub fn toggle_tooltips() {
    unsafe { SHOW_TOOLTIPS = !SHOW_TOOLTIPS; }
}

pub fn are_tooltips_enabled() -> bool {
    unsafe { SHOW_TOOLTIPS }
}

pub fn tooltip_wrapped(ui: &Ui, text: &str, mut max_width: f32) {
    use imgui_app::dear_imgui_rs::sys::{self, ImVec2_c};
    
    if unsafe { !SHOW_TOOLTIPS } {
        return;
    }
    
    if max_width <= 0.0 {
        max_width = ui.window_viewport().size()[0] * (2.0 / 3.0);
    }
    
    let [text_width_unwrapped, _] = ui.calc_text_size(text);
    let window_padding_width = 2.0 * unsafe { ui.style().window_padding()[0] };
    let expected_window_width = text_width_unwrapped + window_padding_width;
    
    if expected_window_width > max_width {
        let [text_width_wrapped, _] = ui.calc_text_size_with_opts(text, false, max_width);
        let window_width = text_width_wrapped + window_padding_width;
        unsafe {
            let window_size = ImVec2_c::from([window_width, 0.0]);
            imgui_app::dear_imgui_rs::sys::igSetNextWindowSize(window_size, sys::ImGuiCond_Always);
        }
        ui.tooltip(|| {
            ui.text_wrapped(text);
        });
    }
    else {
        ui.tooltip(|| {
            ui.text(text);
        });
    }
}
