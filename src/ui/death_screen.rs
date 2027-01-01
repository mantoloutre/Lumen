use crate::game_state::GameState;
use crate::ui::{UiActions, button};
use macroquad::prelude::*;

/// Draws the death screen and return an handles any UiActions related to the death screen.
///
/// ## can return
///
/// - `QuitLevel` : if the player leaves to the menu
/// - `NoAction` : if the player haven't done anything
pub(crate) fn render_death_screen(carried_lumens: f32) -> UiActions {
    let screen_w = screen_width();
    let screen_h = screen_height();
    // the background
    clear_background(DARKGRAY);
    // the death text
    // the number of lumens won ( taunting )
    {
        let text = format!(
            "You dead now... And blind...\nYou could have had that much lumen :3 -> {}",
            carried_lumens
        );
        let font_size = 24.0;
        let dimensions = measure_multiline_text(&text, None, font_size as u16, 1.0, None);
        let padding = 15.0;
        let dialog_width = dimensions.width + padding * 2.0;
        let dialog_height = dimensions.height + padding * 2.0;

        // center it
        let pos = vec2(
            (screen_w - dialog_width) / 2.0,
            (screen_h - dialog_height) / 2.0,
        );
        // now we draw
        let text_x = pos.x + padding;
        let text_y = pos.y + dialog_height / 2.0 + dimensions.offset_y / 2.0;
        draw_multiline_text(text, text_x, text_y, font_size, None, RED);
    }
    // the go back to menu button
    {
        let text = "Menu";
        let font_size = 24.0;
        let dimensions = measure_text(text, None, font_size as u16, 1.0);
        let padding = 15.0;
        let button_width = dimensions.width + padding * 2.0;
        let button_height = dimensions.height + padding * 2.0;

        // we put it under the center
        let pos = vec2(
            (screen_w - button_width) / 2.0,
            (screen_h - button_height) / 1.5,
        );
        let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
        // now we draw it
        let color = if button_conditions.0 { SKYBLUE } else { BLACK };
        let text_x = pos.x + padding;
        let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 1.5;
        draw_rectangle(pos.x, pos.y, button_width, button_height, color);
        draw_text(text, text_x, text_y, font_size, RED);
        if button_conditions.1 {
            // TODO make a death action idk?
            UiActions::QuitLevel
        } else {
            UiActions::NoAction
        }
    }
}
