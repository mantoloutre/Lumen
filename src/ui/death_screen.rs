use crate::game_state::GameState;
use macroquad::prelude::*;

/// function to draw the death_screen
pub(crate) fn render_death_screen(game_state: &mut GameState) {
    let screen_w = screen_width();
    let screen_h = screen_height();
    // the background
    clear_background(DARKGRAY);
    // the death text

    // again going to make it in the center of the screen
    {
        let text = "You blind now.. and dead..";
        let font_size = 20.0;
        let dimensions = measure_text(text, None, font_size as u16, 1.0);
        let padding = 15.0;
        let dialog_width = dimensions.width + padding * 2.0;
        let dialog_height = dimensions.height + padding * 2.0;

        // center it ( again )
        let pos = vec2(
            (screen_w - dialog_width) / 2.0,
            (screen_h - dialog_height) / 2.0,
        );

        // now we draw
        let text_x = pos.x + padding;
        let text_y = pos.y + dialog_height / 2.0 + dimensions.offset_y / 2.0;
        draw_text(text, text_x, text_y, font_size, RED);
    }
}
