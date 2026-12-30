use crate::player::Player;
use crate::ui::{UiActions, button};
use macroquad::prelude::*;

/// function to draw the shop menu
///
/// it will also handle its buttons
///
/// ## can return
///
/// - NoAction
/// - GoMenu
pub(crate) fn draw(player: &Player) -> UiActions {
    // useful variables
    let screen_w = screen_width();
    let screen_h = screen_height();
    let padding = 20.0;
    clear_background(DARKGRAY);
    // the back to menu button
    {
        let font_size = 24.0;
        let text = "Menu";
        let dimensions = measure_text(text, None, font_size as u16, 1.0);
        let button_width = dimensions.width + padding * 2.0;
        let button_height = dimensions.height + padding * 2.0;

        // now the position ( top left of the screen )
        let pos = vec2(
            ((screen_w / 2.0) - button_width) / 3.33,
            screen_h - (screen_h - (button_height / 2.0)),
        );
        let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
        let color = if button_conditions.0 { PURPLE } else { BLACK };
        // now we draw
        draw_rectangle(pos.x, pos.y, button_width, button_height, color);
        // now the text
        let text_x = pos.x + padding;
        let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
        draw_text(text, text_x, text_y, font_size, RED);
        if button_conditions.1 {
            return UiActions::GoMenu;
        }
    }
    // money hud
    {
        let font_size = 24.0;
        let text = player.banked_lumens.to_string();
        let dimensions = measure_text(&text, None, font_size as u16, 1.0);
        let dialog_width = dimensions.width + padding * 2.0;
        let dialog_height = dimensions.height + padding * 2.0;

        // now the position ( top right of the screen )
        let pos = vec2(
            ((screen_w) - dialog_width) / 1.2,
            screen_h - (screen_h - (dialog_height / 2.0)),
        );
        // now the text
        let text_x = pos.x + padding;
        let text_y = pos.y + dialog_height / 2.0 + dimensions.offset_y / 2.0;
        draw_text(text, text_x, text_y, font_size, GOLD);
    }
    draw_buy_shield_lvl_1(screen_w, screen_h);

    UiActions::NoAction
}
// TODO do documentation
/// documentation to be done
///
/// ## returns
///
/// - true if the button is clicked
/// - false if the button is not clicked
fn draw_buy_shield_lvl_1(screen_w: f32, screen_h: f32) -> bool {
    let font_size = 24.0;
    let text = "Shield Lvl 1";
    let padding = 20.0;
    let dimensions = measure_text(text, None, font_size as u16, 1.0);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    let pos = vec2(
        (screen_w - button_width) / 1.8,
        (screen_h - button_height) / 2.0,
    );
    let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
    // rectangle color
    let color = if button_conditions.0 { GRAY } else { BLACK };

    // text stuff
    let text_x = pos.x + padding;
    let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;

    // drawing everything
    draw_rectangle(pos.x, pos.y, button_width, button_height, color);
    draw_text(text, text_x, text_y, font_size, SKYBLUE);

    button_conditions.1
}
