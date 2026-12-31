use crate::player::Player;
use crate::ui::{UiActions, button};
use macroquad::prelude::*;
enum Upgrade {
    Shield,
    Power,
    Speed,
    Damage,
    CoinMultiplier,
}
impl Upgrade {
    /// Computes the name of the buttons with its level
    fn button_name(&self, level: u32) -> String {
        match self {
            Upgrade::Shield => format!("Shield Lvl {}", level),
            Upgrade::Power => format!("Power Lvl {}", level),
            Upgrade::Speed => format!("Speed Lvl {}", level),
            Upgrade::Damage => format!("Damage Lvl {}", level),
            Upgrade::CoinMultiplier => format!("Coin Multiplier {}", level),
        }
    }
}
struct BuyingButton {
    name: String,
    font_size: u16,
    padding: f32,
    margin: f32,
    pos: Vec2,
}
impl BuyingButton {
    fn new(kind: Upgrade) -> Self {
        BuyingButton {
            name: kind.button_name(),
        }
    }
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
    let shield_lvl_1 = draw_buy_shield_lvl_1(screen_w, screen_h);
    let speed_lvl_up = draw_buy_speed_lvl_1(screen_w, screen_h, shield_lvl_1.1.0);
    let power_lvl_1 = draw_power_lvl_1(screen_w, screen_h, shield_lvl_1.1.0 + speed_lvl_up.1.0);
    let dmg_lvl_1 = draw_damage_lvl_1(
        screen_w,
        screen_h,
        shield_lvl_1.1.0 + speed_lvl_up.1.0 + power_lvl_1.1.0,
    );
    if shield_lvl_1.0 && player.banked_lumens > 40.0 {
        player.level_up_shield();
    }
    if speed_lvl_up.0 && player.banked_lumens >= 20.0 {
        player.level_up_speed();
    }

    draw_player_lumen_amount(screen_w, player);

    // we return the menu button actions, since it's
    // the only one that gives an ui actions
    draw_go_menu_button()
}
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
/// Draws the shield level 1 ( will be changed at some point to handle
/// all of the shield updates )
///
/// ## returns
///
/// `(was_clicked, (button_width, button_height))`
///
/// `was_clicked`: was the button clicked or not
fn draw_buy_shield_lvl_1(screen_w: f32, screen_h: f32) -> (bool, (f32, f32)) {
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
///## params
/// `button_left_width`: the width of the button to the left of this one.
/// In this case, it should be the button to buy the shield upgrade.
///
/// It's needed to not have to manually put it close.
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
    let text = "Speed Lvl 1\n20 coins";
    let padding = 20.0;
    let margin = 15.0;
    let space_between_buttons = 5.0;
    let dimensions = measure_multiline_text(text, None, font_size as u16, 1.0, None);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    let pos = vec2(
        screen_w - (screen_w - margin - space_between_buttons - button_left_width),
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
/// Draws the button to buy the power level 1 upgrade
///
/// ## params
/// `left_offset` the cumulative width of the left, so the button doesn't
/// overlap on another button
///
/// ## returns
/// `(was_clicked, (button_width, button_height))`
///
/// `was_clicked`: was the button clicked or not
fn draw_power_lvl_1(screen_w: f32, screen_h: f32, left_offset: f32) -> (bool, (f32, f32)) {
    let font_size = 24.0;
    let text = "Power Lvl 1\n30 coins";
    let padding = 20.0;
    let margin = 15.0;
    // 2 buttons, 5.0 * 2 buttons
    let space_between_buttons = 10.0;
    let dimensions = measure_multiline_text(text, None, font_size as u16, 1.0, None);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    let pos = vec2(
        margin + left_offset + space_between_buttons,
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
/// Draws the button to buy the level 1 damage upgrade
///
/// ## params
/// `left_offset`: the cumulative width needed to correctly place the button on the screen
///
/// It's needed to not have to manually place it close.
/// ## returns
///
/// `(was_clicked, (button_width, button_height))`
///
/// `was_clicked`: was the button clicked or not
fn draw_damage_lvl_1(screen_w: f32, screen_h: f32, left_offset: f32) -> (bool, (f32, f32)) {
    let font_size = 24.0;
    let text = "Damage Lvl 1\n25 coins";
    let padding = 20.0;
    let margin = 15.0;
    // 3 buttons, 5.0 * 3 buttons
    let total_space_between_buttons = 15.0;
    let dimensions = measure_multiline_text(text, None, font_size as u16, 1.0, None);
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;

    let pos = vec2(
        margin + left_offset + total_space_between_buttons,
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
