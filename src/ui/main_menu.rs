use crate::ui::{UiActions, button};
use macroquad::prelude::*;

/// function to draw the main menu
///
/// ## can return
///
/// - StartGame
/// - GoShop
pub(crate) async fn draw() -> UiActions {
    let screen_w = screen_width();
    let screen_h = screen_height();
    // the background
    clear_background(DARKGRAY);
    // verifying the click for the start button
    let start_button_condition = draw_start_button(screen_w, screen_h).await;
    if !matches!(start_button_condition, UiActions::NoAction) {
        return start_button_condition;
    }
    // verifying the click for the shop button
    let shop_button_condition = draw_shop_button(screen_w, screen_h).await;
    if !matches!(shop_button_condition, UiActions::NoAction) {
        return shop_button_condition;
    }
    if is_key_pressed(KeyCode::M) {
        UiActions::StartGame
    } else {
        UiActions::NoAction
    }
}
/// function to draw the start button in the main menu
async fn draw_start_button(screen_w: f32, screen_h: f32) -> UiActions {
    let text = "start ( press m or click )";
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
    let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
    // the color for the button ( if it's hovered )
    let color = if button_conditions.0 { SKYBLUE } else { BLACK };
    // and then we draw it
    draw_rectangle(pos.x, pos.y, button_width, button_height, color);
    // now we draw the text
    let text_x = pos.x + padding;
    let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
    draw_text(text, text_x, text_y, font_size, RED);
    if button_conditions.1 {
        return UiActions::StartGame;
    }
    UiActions::NoAction
}
/// function to handle the button to go to the shop menu
async fn draw_shop_button(screen_w: f32, screen_h: f32) -> UiActions {
    let text = "Shop";
    let font_size = 24.0;
    let dimensions = measure_text(text, None, font_size as u16, 1.0);

    // now the button
    let padding = 20.0;
    let button_width = dimensions.width + padding * 2.0;
    let button_height = dimensions.height + padding * 2.0;
    // positioning it ( under the start button )
    let pos = vec2(
        (screen_w - button_width) / 2.0,
        (screen_h - button_height) / 1.5,
    );
    let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
    // the color for the button
    let color = if button_conditions.0 {
        DARKPURPLE
    } else {
        BLACK
    };
    // now we draw it
    draw_rectangle(pos.x, pos.y, button_width, button_height, color);
    // now for the text
    let text_x = pos.x + padding;
    let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
    draw_text(text, text_x, text_y, font_size, RED);
    if button_conditions.1 {
        return UiActions::GoShop;
    }
    UiActions::NoAction
}
