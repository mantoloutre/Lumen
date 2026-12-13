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
    // defining the corners of the aiming square
    let top_left_inside = vec2((center_x - half_size) - 2.0, (center_y - half_size) - 2.0);
    let top_right_inside = vec2((center_x + half_size) + 2.0, (center_y - half_size) - 2.0);
    let bottom_left_inside = vec2((center_x - half_size) - 2.0, (center_y + half_size) + 2.0);
    let bottom_right_inside = vec2((center_x + half_size) + 2.0, (center_y + half_size) + 2.0);
    // defining the outside of the line
    //drawing the lines
    let top_left_outside = vec2((center_x - half_size) - 5.0, (center_y - half_size) - 5.0);
    let top_right_outside = vec2((center_x + half_size) + 5.0, (center_y - half_size) - 5.0);
    let bottom_left_outside = vec2((center_x - half_size) - 5.0, (center_y + half_size) + 5.0);
    let bottom_right_outside = vec2((center_x + half_size) + 5.0, (center_y + half_size) + 5.0);
    draw_line(
        top_left_outside.x,
        top_left_outside.y,
        top_left_inside.x,
        top_left_inside.y,
        2.0,
        color,
    );
    draw_line(
        top_right_outside.x,
        top_right_outside.y,
        top_right_inside.x,
        top_right_inside.y,
        2.0,
        color,
    );
    draw_line(
        bottom_left_outside.x,
        bottom_left_outside.y,
        bottom_left_inside.x,
        bottom_left_inside.y,
        2.0,
        color,
    );
    draw_line(
        bottom_right_outside.x,
        bottom_right_outside.y,
        bottom_right_inside.x,
        bottom_right_inside.y,
        2.0,
        color,
    );
}
