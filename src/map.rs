use crate::{MAP_HEIGHT, MAP_WIDTH};
use macroquad::prelude::*;
pub fn cell_size() -> Vec2 {
    Vec2::new(
        screen_width() / MAP_WIDTH as f32,
        screen_height() / MAP_HEIGHT as f32,
    )
}
