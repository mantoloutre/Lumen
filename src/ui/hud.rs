use macroquad::prelude::*;
const AIMING_SQUARE_SIZE: f32 = 4.0;
/// function to draw the aiming square for the player
pub(crate) fn draw_aiming_square() {
    // this is to draw the aiming dot
    let pos_x = (screen_width() - AIMING_SQUARE_SIZE) / 2.0;
    let pos_y = (screen_height() - AIMING_SQUARE_SIZE) / 2.0;
    draw_rectangle(pos_x, pos_y, AIMING_SQUARE_SIZE, AIMING_SQUARE_SIZE, BLUE);
}
/// function to draw a hit marker
///
/// the "touched" is to know the color of the drawing
pub(crate) fn draw_hit_markers(hit_marker_timer: f32, touched: bool) {
    //verifying if we need to draw it
    if hit_marker_timer == 0.0 {
        return;
    }
    let mut color = RED;
    if touched {
        color = GREEN
    }
    // the center variables
    let center_x = screen_width() / 2.0;
    let center_y = screen_height() / 2.0;
    let half_size = AIMING_SQUARE_SIZE / 2.0;
    // defining the vec containing all insides corners
    let inside_corners = [
        // top left inside corner
        vec2((center_x - half_size) - 2.0, (center_y - half_size) - 2.0),
        // top right inside corner
        vec2((center_x + half_size) + 2.0, (center_y - half_size) - 2.0),
        // bottom left inside corner
        vec2((center_x - half_size) - 2.0, (center_y + half_size) + 2.0),
        // bottom right inside corner
        vec2((center_x + half_size) + 2.0, (center_y + half_size) + 2.0),
    ];
    // defining the vec containing all outsides corners
    let outside_corners = [
        // top left outside corner
        vec2((center_x - half_size) - 5.0, (center_y - half_size) - 5.0),
        // top right outside corner
        vec2((center_x + half_size) + 5.0, (center_y - half_size) - 5.0),
        // bottom left outside corner
        vec2((center_x - half_size) - 5.0, (center_y + half_size) + 5.0),
        // bottom right outside corner
        vec2((center_x + half_size) + 5.0, (center_y + half_size) + 5.0),
    ];
    //drawing the lines
    for i in 0..inside_corners.len() {
        draw_line(
            outside_corners[i].x,
            outside_corners[i].y,
            inside_corners[i].x,
            inside_corners[i].y,
            2.0,
            color,
        );
    }
}
/// make the shield health appear on screen
///
/// Should be top left of hud
pub(crate) fn draw_lamp_shield_health(shield_value: u32) {
    let text = format!("Shield: {}", shield_value);
    draw_text(text, 20.0, 30.0, 24.0, GOLD);
}
pub(crate) fn draw_lamp_power_amount(power_value: u32) {
    let text = format!("Lamp's power: {}", power_value);
    let dimensions = measure_text(&text, None, 24.0 as u16, 1.0);
    draw_text(
        text,
        20.0,
        30.0 + dimensions.height + dimensions.offset_y,
        24.0,
        GREEN,
    );
}
