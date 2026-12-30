use crate::player::Player;
use crate::ui::{UiActions, button};
use macroquad::prelude::*;

/// Draws the `Menu` button (top-left) and returns the correct actions depending
/// on if it was clicked.
///
/// Returns `UiActions::GoMenu` when clicked ( handled by the main calling function to switch
/// to `Screen::MainMenu`), otherwise, it returns `UiActions::NoActions`
fn draw_go_menu_button(screen_w: f32, screen_h: f32) -> UiActions {
    let padding = 20.0;
    let font_size = 24.0;
    let text = "Menu";
    let dimensions = measure_text(text, None, font_size as u16, 1.0);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    // now the position ( top left of the screen )
    let pos = vec2(button_width / 2.0, button_height / 2.0);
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
    UiActions::NoAction
}
// TODO documentation
/// documentation to be done
fn draw_player_lumen_amount(screen_w: f32, screen_h: f32, player: &Player) {
    let padding = 20.0;
    let margin = 15.0;
    let font_size = 24.0;
    let text = format!("Banked Lumens: {}", player.banked_lumens);
    let dimensions = measure_text(&text, None, font_size as u16, 1.0);
    let dialog_width = dimensions.width + padding * 2.0;
    let dialog_height = dimensions.height + padding * 2.0;

    // now the position ( top right of the screen )
    let pos = vec2(screen_w - (dialog_width + margin), margin);
    // now the text
    let text_x = pos.x + padding;
    let text_y = pos.y + dialog_height / 2.0 + dimensions.offset_y / 2.0;
    draw_text(text, text_x, text_y, font_size, GOLD);
}
/// draw and handles the shop.
///
/// will handle the buttons buying
///
/// ## can return
/// - `NoAction` : no ui actions were done
/// - `GoMenu` : screen should be changed for the main menu
pub(crate) fn handles_shop(player: &mut Player) -> UiActions {
    clear_background(DARKGRAY);
    let screen_w = screen_width();
    let screen_h = screen_height();
    draw_buy_shield_lvl_1(screen_w, screen_h);
    draw_player_lumen_amount(screen_w, screen_h, player);

    // we return the menu button actions, since it's
    // the only one that gives an ui actions
    draw_go_menu_button(screen_w, screen_h)
}
// TODO do documentation
/// documentation to be done
///
/// ## returns
///
/// - true if the button is clicked
/// - false if the button is not clicked
fn draw_buy_shield_lvl_1(screen_w: f32, screen_h: f32) -> bool {
    // TODO
    // - buying price

    let font_size = 24.0;
    let text = "Shield Lvl 1";
    let padding = 20.0;
    let margin = 15.0;
    let dimensions = measure_text(text, None, font_size as u16, 1.0);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    let pos = vec2(
        screen_w - (screen_w - margin),
        screen_h - (button_height + margin),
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
