use crate::ui::UiActions;
use macroquad::prelude::*;

pub(crate) fn draw() -> UiActions {
    // useful variables
    let screen_w = screen_width();
    let screen_h = screen_height();
    let screen_left_w = screen_w / 2.0;
    // the background
    clear_background(DARKGRAY);

    // the text & font size
    let text_quit = "Extract";
    let text_next = "Continue";
    let font_size = 24.0;

    // the button background
    let button_quit_pos = vec2(screen_left_w / 2.0, screen_h / 2.0);
    let button_next_pos = vec2(screen_w / 1.5, screen_h / 2.0);
    draw_rectangle(button_quit_pos.x, button_quit_pos.y, 20.0, 20.0, RED);
    UiActions::None
}
