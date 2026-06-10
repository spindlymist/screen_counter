use imgui_app::ImguiExt;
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
