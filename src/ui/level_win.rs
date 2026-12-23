use crate::ui::{UiActions, button};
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
    let padding = 20.0;

    // the dimensions of each
    let button_quit_dimensions = measure_text(text_quit, None, font_size as u16, 1.0);
    let button_next_dimensions = measure_text(text_next, None, font_size as u16, 1.0);
    // width and height of each button
    // the button background
    let button_quit_pos = vec2(screen_left_w / 2.0, screen_h / 2.0);
    let button_next_pos = vec2(screen_w / 1.5, screen_h / 2.0);
    draw_rectangle(button_quit_pos.x, button_quit_pos.y, 20.0, 20.0, RED);
    // the extract button
    {
        let text = "Extract";
        let dimensions = measure_text(text, None, font_size as u16, 1.0);
        let button_width = dimensions.width + padding * 2.0;
        let button_height = dimensions.height + padding * 2.0;

        // now the position ( on the left of the screen )
        let pos = vec2(
            ((screen_w / 2.0) - button_width) / 2.0,
            ((screen_h / 2.0) - button_height) / 2.0,
        );
        let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
        let color = if button_conditions.0 { GREEN } else { BLACK };
        // now we draw
        draw_rectangle(pos.x, pos.y, button_width, button_height, color);
        // now we draw the text
        let text_x = pos.x + padding;
        let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
        draw_text(text, text_x, text_y, font_size, RED);
        if button_conditions.1 {
            return UiActions::QuitLevel;
        }
    }
    // next level button
    {
        let text = "Continue";
        let dimensions = measure_text(text, None, font_size as u16, 1.0);
        let button_width = dimensions.width + padding * 2.0;
        let button_height = dimensions.height + padding * 2.0;

        // now the position ( on the right of the screen )
        let pos = vec2(
            (screen_w - button_width) / 2.0,
            (screen_h - button_height) / 2.0,
        );
        let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
        let color = if button_conditions.0 { PURPLE } else { BLACK };
        // now we draw
        draw_rectangle(pos.x, pos.y, button_width, button_height, color);
        // now we draw the text
        let text_x = pos.x + padding;
        let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
        draw_text(text, text_x, text_y, font_size, RED);
        if button_conditions.1 {
            return UiActions::NextLevel;
        }
    }
    // if no actions then we return none
    UiActions::None
}
