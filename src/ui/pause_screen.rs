use crate::ui::{UiActions, button};
use macroquad::prelude::*;

pub(crate) async fn draw() -> UiActions {
    //TODO
    let screen_w = screen_width();
    let screen_h = screen_height();
    // clearing the background
    clear_background(DARKGRAY);

    let text = "press p or click to resume";
    let font_size = 24.0;
    let dimensions = measure_text(text, None, font_size as u16, 1.0);
    let padding = 20.0;
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;
    // centering
    let pos = vec2(
        (screen_w - button_width) / 2.0,
        (screen_h - button_height) / 2.0,
    );
    let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
    if button_conditions.0 {
        draw_rectangle(pos.x, pos.y, button_width, button_height, SKYBLUE);
    } else {
        draw_rectangle(pos.x, pos.y, button_width, button_height, BLACK);
    }
    // now we draw the text
    let text_x = pos.x + padding;
    let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
    draw_text(text, text_x, text_y, font_size, RED);
    // TODO finish this unfinished function
    if button(Rect::new(pos.x, pos.y, button_width, button_height)).1 {
        return UiActions::ResumeLevel;
    }
    // TODO change this
    if is_key_pressed(KeyCode::P) {
        UiActions::ResumeLevel
    } else {
        UiActions::NoAction
    }
}
