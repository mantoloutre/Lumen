use crate::{MAP_HEIGHT, MAP_WIDTH, offset, scale};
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
    pub(crate) const WALL: u8 = 1;
    pub(crate) fn new(width: usize, height: usize, seed: u64) -> Self {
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
        //size is 24 width by 20 height
        //room is position_x, position_y, length going right, height going down
        let rooms = [
            (1, 1, 8, 6),   //top left
            (15, 1, 8, 6),  //top right
            (1, 13, 8, 6),  //bottom left
            (15, 13, 8, 6), //bottom right
            (10, 6, 4, 8),  //middle room
            (9, 3, 6, 2),   //corridor between top left & top right
            (9, 15, 6, 2),  //corridor between bottom left & bottom right
            (4, 7, 2, 6),   //corridor between top left & bottom left
            (18, 7, 2, 8),  //corridor between top right && bottom right
            (6, 9, 4, 2),   //corridor between left corridor & middle
            (14, 9, 4, 2),  //corridor between right corridor & middle
            (11, 14, 2, 1), //corridor between bottom corridor & middle
            (11, 5, 2, 1),  //corridor between top corridor & middle
        ];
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
    pub(crate) fn is_wall_at(&self, world_x: f32, world_y: f32) -> bool {
        let tx = world_x as i32;
        let ty = world_y as i32;
        if tx < 0 || ty < 0 || tx >= self.width as i32 || ty >= self.height as i32 {
            return true;
        }
        self.tiles[ty as usize][tx as usize] == GameMap::WALL
    }
    ///more detailed function to know if a certain location is a wall or no
    ///
    /// ## returns
    ///
    /// (world_at_x, world_at_y) the first one is to know if there is a wall
    /// at the x position and the second to know if there is a wall at the y position
    pub(crate) fn is_wall_at_v2(&self, world_x: f32, world_y: f32) -> (bool, bool) {
        let (mut wall_at_x, mut wall_at_y) = (false, false);
        let tx = world_x as i32;
        let ty = world_y as i32;
        if tx < 0 || tx >= self.width as i32 {
            wall_at_x = true;
        }
        if ty < 0 || ty >= self.height as i32 {
            wall_at_y = true;
        }
        (wall_at_x, wall_at_y)
    }
    ///function to draw the grid in the map
    ///
    /// it's not really a grid tho, just saying
    pub(crate) fn draw_grid(&self) {
        let s = scale();
        let offset = offset();
        for row in 0..MAP_HEIGHT {
            for column in 0..MAP_WIDTH {
                let screen_x: f32 = column as f32 * s + offset.x;
                let screen_y: f32 = row as f32 * s + offset.y;
                draw_rectangle(
                    screen_x,
                    screen_y,
                    s,
                    s,
                    if self.tiles[row][column] == GameMap::WALL {
                        DARKGRAY
                    } else {
                        BROWN
                    },
                )
            }
        }
    }
}
