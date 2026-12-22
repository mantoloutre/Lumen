use crate::ui::UiActions;
use macroquad::prelude::*;

/// function to draw the main menu
///
/// TODO make click on "button" possible
pub(crate) async fn draw() -> UiActions {
    let screen_w = screen_width();
    let screen_h = screen_height();
    // the background
    clear_background(DARKGRAY);

    // the player button
    let text = "start ( press m for now )";
    let font_size = 24.0;

    // we measure the text first ( cuz I want that if I change the text,
    // the button width will adapt )
    let dimensions = measure_text(text, None, font_size as u16, 1.0);

    // now making button
    let padding = 20.0;
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;
    // now we center the button
    let pos = vec2(
        (screen_w - button_width) / 2.0,
        (screen_h - button_height) / 2.0,
    );
    // and then we draw it
    draw_rectangle(pos.x, pos.y, button_width, button_height, BLACK);
    // now we draw the text
    let text_x = pos.x + padding;
    let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
    draw_text(text, text_x, text_y, font_size, RED);
    if is_key_pressed(KeyCode::M) {
        UiActions::StartGame
    } else {
        UiActions::None
    }
}
