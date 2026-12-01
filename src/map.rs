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
/// function to create a map with a seed
///
/// ## note
/// for now, the seed is completely useless <br>
/// - todo implement the map_seed
pub fn make_the_beautiful_map(width: usize, height: usize, map_seed: u64) -> Vec<Vec<u8>> {
    //creating the map would be the first step
    //for now everything is wall ( 1 )
    let mut map = vec![vec![1u8; width]; height];
    //creating the rooms
    //size is 24 width by 18 height
    let rooms = [(2, 2, 8, 6)];
    //putting room in map
    for &(room_x, room_y, room_width, room_height) in &rooms {
        for y in room_y..room_y + room_height {
            for x in room_x..room_x + room_width {
                map[y][x] = 0;
            }
        }
    }
    //corridor, todo
    map
}
///function to know if a certain location is a wall or no
pub fn is_wall(pos_x: usize, pos_y: usize, map: &Vec<Vec<u8>>) -> bool {
    map[pos_x][pos_y] == 1
}
