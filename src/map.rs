use crate::{MAP_HEIGHT, MAP_WIDTH};
use macroquad::prelude::*;
pub fn cell_size() -> Vec2 {
    Vec2::new(
        screen_width() / MAP_WIDTH as f32,
        screen_height() / MAP_HEIGHT as f32,
    )
}
pub fn input_looking_direction() -> Vec2 {
    let mut dir: Vec2 = Vec2::ZERO;
    let (mouse_pos_x, mouse_pos_y): (f32, f32) = mouse_position();
    Vec2::new(mouse_pos_x, mouse_pos_y)
}
