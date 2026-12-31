use crate::player::Player;
use crate::ui::{UiActions, button};
use macroquad::prelude::*;

/// Draws the `Menu` button (top-left) and returns the correct actions depending
/// on if it was clicked.
///
/// Returns `UiActions::GoMenu` when clicked ( handled by the main calling function to switch
/// to `Screen::MainMenu`), otherwise, it returns `UiActions::NoActions`
fn draw_go_menu_button() -> UiActions {
    let padding = 20.0;
    let margin = 15.0;
    let font_size = 24.0;
    let text = "Menu";
    let dimensions = measure_text(text, None, font_size as u16, 1.0);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    // now the position ( top left of the screen )
    let pos = vec2(margin, margin);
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
fn draw_player_lumen_amount(screen_w: f32, player: &Player) {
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
    let shield_lvl_1_dimensions = draw_buy_shield_lvl_1(screen_w, screen_h);
    // the + 5.0 is to not have button too close to each other
    draw_buy_speed_lvl_1(screen_w, screen_h, shield_lvl_1_dimensions.1.0 + 5.0);
    draw_player_lumen_amount(screen_w, player);

    // we return the menu button actions, since it's
    // the only one that gives an ui actions
    draw_go_menu_button()
}
/// Draws the shield level 1 ( will be changed at some point to handle
/// all of the shield updates )
///
/// ## returns
///
/// - true if the button is clicked
/// - false if the button is not clicked
///
/// ( button_width, button_height )
fn draw_buy_shield_lvl_1(screen_w: f32, screen_h: f32) -> (bool, (f32, f32)) {
    // TODO
    // - buying price

    let font_size = 24.0;
    let text = "Shield Lvl 1\n40 coins";
    let padding = 20.0;
    let margin = 15.0;
    let dimensions = measure_multiline_text(text, None, font_size as u16, 1.0, None);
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
    let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0 - padding / 2.0;
    // drawing everything
    draw_rectangle(pos.x, pos.y, button_width, button_height, color);
    draw_multiline_text(text, text_x, text_y, font_size, None, SKYBLUE);

    (button_conditions.1, (button_width, button_height))
}
/// draw the buy speed upgrade
///
/// ## returns
///
/// `(was_clicked, (button_width, button_height))`
///
/// `was_clicked`: was the button clicked or not
fn draw_buy_speed_lvl_1(
    screen_w: f32,
    screen_h: f32,
    button_left_width: f32,
) -> (bool, (f32, f32)) {
    // TODO
    // handle the price

    let font_size = 24.0;
    let text = "Speed Lvl 1000\n2 coins";
    let padding = 20.0;
    let margin = 15.0;
    let dimensions = measure_multiline_text(text, None, font_size as u16, 1.0, None);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    let pos = vec2(
        screen_w - (screen_w - margin - button_left_width),
        screen_h - (button_height + margin),
    );
    let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
    // rectangle color
    let color = if button_conditions.0 { GRAY } else { BLACK };

    // text stuff
    let text_x = pos.x + padding;
    let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0 - padding / 2.0;
    // drawing everything
    draw_rectangle(pos.x, pos.y, button_width, button_height, color);
    draw_multiline_text(text, text_x, text_y, font_size, None, SKYBLUE);

    (button_conditions.1, (button_width, button_height))
}
