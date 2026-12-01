use crate::{MAP_HEIGHT, MAP_WIDTH};
use macroquad::prelude::*;

pub struct GameMap {
    ///the vec containing all tiles
    pub(crate) tiles: Vec<Vec<u8>>,
    ///the cell number
    width: usize,
    height: usize,
    seed: u64,
}
impl GameMap {
    pub fn new(width: usize, height: usize, seed: u64) -> Self {
        GameMap {
            tiles: Self::make_the_beautiful_map(width, height, seed),
            width,
            height,
            seed,
        }
    }
    /// function to create a map with a seed
    ///
    /// ## note
    /// for now, the seed is completely useless <br>
    /// - todo implement the map_seed
    fn make_the_beautiful_map(width: usize, height: usize, map_seed: u64) -> Vec<Vec<u8>> {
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
    pub fn is_wall(&self, pos_x: usize, pos_y: usize) -> bool {
        self.tiles[pos_x][pos_y] == 1
    }
}
///function to get the cell_size ( dynamic )
pub fn cell_size() -> Vec2 {
    Vec2::new(
        screen_width() / MAP_WIDTH as f32,
        screen_height() / MAP_HEIGHT as f32,
    )
}
