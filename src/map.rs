use crate::{MAP_HEIGHT, MAP_WIDTH, offset, scale};
use macroquad::prelude::*;
use std::collections::VecDeque;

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
    pub(crate) const ROOM: u8 = 0;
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
        //size is 24 width by 20 height ( in code size: 23 by 19 )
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
                    map[y][x] = Self::ROOM;
                }
            }
        }
        //corridor, todo
        map
    }
    /// function to get the tile you are in with a set of position
    pub(crate) fn get_tile_with_pos(pos: Vec2) -> Vec2 {
        vec2(pos.x.floor(), pos.y.floor())
    }
    /// if i didn't do random stuff, this function should
    /// return the tile up of the giving tile position
    ///
    /// ## note
    ///
    /// no need to give a tile position, just give any position and
    /// this function will automatically convert it to a tile by calling get_tile_with_post
    pub(crate) fn get_tile_up(&self, tile: Vec2) -> (Vec2, u8) {
        let the_tile = Self::get_tile_with_pos(tile);
        //removing one from y to get the up
        let the_up_tile_pos = vec2(the_tile.x, the_tile.y - 1.0);
        (the_up_tile_pos, self.get_tile_type(the_up_tile_pos))
    }
    /// get the tile down from the tile you give this function
    ///
    /// ## note
    ///
    /// no need to give a tile position, just give any position and this function
    /// will automatically convert it to a tile by calling get_tile_with_pos
    pub(crate) fn get_tile_down(&self, tile: Vec2) -> (Vec2, u8) {
        let the_tile = Self::get_tile_with_pos(tile);
        //adding one to y to get the down
        let the_down_tile_pos = vec2(the_tile.x, the_tile.y + 1.0);
        (the_down_tile_pos, self.get_tile_type(the_down_tile_pos))
    }
    /// get the tile left from the tile you give this function
    ///
    /// ## note
    ///
    /// no need to give a tile position, just give any position and this function
    /// will automatically convert it to a tile by calling get_tile_with_pos
    pub(crate) fn get_tile_left(&self, tile: Vec2) -> (Vec2, u8) {
        let the_tile = Self::get_tile_with_pos(tile);
        //removing one to x to get the left
        let left_tile = vec2(the_tile.x - 1.0, the_tile.y);
        (left_tile, self.get_tile_type(left_tile))
    }
    /// get the tile to the right of the tile you give this function
    ///
    /// ## note
    ///
    /// no need to give a tile position, just gijve any position and this
    /// function will automatically convert it to a tile by calling get_tile_with_pos
    pub(crate) fn get_tile_right(&self, tile: Vec2) -> (Vec2, u8) {
        let the_tile = Self::get_tile_with_pos(tile);
        // adding one to x to get the right
        let right_tile = vec2(the_tile.x + 1.0, the_tile.y);
        (right_tile, self.get_tile_type(right_tile))
    }
    /// function to get the type of tile
    ///
    /// ## param
    ///
    /// tile - position of the tile we want to know the type of
    ///
    /// ## returns
    ///
    /// the type of the tile
    fn get_tile_type(&self, tile: Vec2) -> u8 {
        let the_tile = Self::get_tile_with_pos(tile);
        self.tiles[the_tile.y as usize][the_tile.x as usize]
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
    /// simple function to know if a position is inbound
    ///
    /// ## note
    ///
    /// this doesn't check if the pos is in a wall
    fn is_inbound(&self, pos: Vec2) -> bool {
        pos.x >= 0.0 && pos.y >= 0.0 && pos.x < (self.width as f32) && pos.y < (self.height as f32)
    }
    /// the pathfinding function, it returns the path...
    ///
    /// ## note
    ///
    /// doesn't need to give this function a tile position, it can be any position
    /// ( so simply give the player position )
    pub(crate) fn path_finder(&self, player_pos: Vec2) -> Vec<Vec<u32>> {
        const INFINITE: u32 = 999999;
        let mut queue: VecDeque<Vec2> = VecDeque::new();
        //distance from the player
        let mut distance = vec![vec![INFINITE; self.width]; self.height];
        let starting_point = GameMap::get_tile_with_pos(player_pos);
        //making the itinial be 0
        distance[starting_point.y as usize][starting_point.x as usize] = 0;
        queue.push_back(starting_point);
        // as long as the queue isnt empty
        while let Some(current) = queue.pop_front() {
            // useful variable to set the correct distance
            let dist = distance[current.y as usize][current.x as usize];
            // finding out if the top is good
            {
                let top = self.get_tile_up(current);
                if top.1 != GameMap::WALL {
                    let before = top.0;
                    let line = before.y as usize;
                    let column = before.x as usize;
                    if self.is_inbound(before) && distance[line][column] == INFINITE {
                        distance[line][column] = dist + 1;
                        // adding the top tile to the queue
                        queue.push_back(before);
                    }
                }
            }
            // finding out if the bottom is good
            {
                let bottom = self.get_tile_down(current);
                if bottom.1 != GameMap::WALL {
                    let before = bottom.0;
                    let line = before.y as usize;
                    let column = before.x as usize;
                    if self.is_inbound(before) && distance[line][column] == INFINITE {
                        distance[line][column] = dist + 1;
                        // adding the bottom to the queue
                        queue.push_back(before);
                    }
                }
            }
            // finding out if the right is good
            {
                let right = self.get_tile_right(current);
                if right.1 != GameMap::WALL {
                    let before = right.0;
                    let line = before.y as usize;
                    let column = before.x as usize;
                    if self.is_inbound(before) && distance[line][column] == INFINITE {
                        distance[line][column] = dist + 1;
                        // adding the right to the queue
                        queue.push_back(before);
                    }
                }
            }
            // finding out if the left is good
            {
                let left = self.get_tile_left(current);
                if left.1 != GameMap::WALL {
                    let before = left.0;
                    let line = before.y as usize;
                    let column = before.x as usize;
                    if self.is_inbound(before) && distance[line][column] == INFINITE {
                        distance[line][column] = dist + 1;
                        // adding the left to the queue
                        queue.push_back(before);
                    }
                }
            }
        }
        // we return the distance
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// utility function to create a map for testing purposes
    fn map() -> GameMap {
        GameMap::new(MAP_WIDTH, MAP_HEIGHT, 00000000)
    }
    #[test]
    /// # description
    ///
    /// simply verify if the get_tile_with_pos function round down all numbers
    fn compare_position_to_tile() {
        let result = GameMap::get_tile_with_pos(vec2(2.8, 2.8));
        assert_eq!(result, vec2(2.0, 2.0));
    }
    #[test]
    /// # description
    ///
    /// we need to make sure that getting the up, down, left, right tile of the pos_tile
    /// works well.
    ///
    /// we need to make sure they return the right answer (position & true or false if it's a
    /// wall or no )
    fn get_tile_around() {
        let m = map();
        // testing up tile & it's a room tile
        assert_eq!(m.get_tile_up(vec2(2.4, 3.9)), (vec2(2.0, 2.0), 0));
        // testing up tile & it's a wall tile
        assert_eq!(m.get_tile_up(vec2(2.5, 1.4)), (vec2(2.0, 0.0), 1));
        // testing down tile & it's a room tile
        assert_eq!(m.get_tile_down(vec2(2.0, 3.0)), (vec2(2.0, 4.0), 0));
        // testing down tile & it's a wall tile
        assert_eq!(m.get_tile_down(vec2(5.0, 18.0)), (vec2(5.0, 19.0), 1));
        // testing left tile & it's a room tile
        assert_eq!(m.get_tile_left(vec2(3.0, 2.0)), (vec2(2.0, 2.0), 0));
        // testing left tile & it's a wall tile
        assert_eq!(m.get_tile_left(vec2(1.0, 2.0)), (vec2(0.0, 2.0), 1));
        // testing right tile & it's a room tile
        assert_eq!(m.get_tile_right(vec2(1.0, 2.0)), (vec2(2.0, 2.0), 0));
        // testing right tile & it's a wall tile
        assert_eq!(m.get_tile_right(vec2(22.0, 2.0)), (vec2(23.0, 2.0), 1));
    }
    #[test]
    /// testing inbound & outbound to make sure it get catched proprely
    fn tests_inbound_outbound() {
        let m = map();
        assert!(!m.is_inbound(vec2(-1.0, 10.0)));
        assert!(m.is_inbound(vec2(1.0, 10.0)));
    }
    #[test]
    /// testing the queue for the pathfinding
    fn path_finding_test() {
        let m = map();
        let distances = m.path_finder(vec2(2.5, 3.5)); // player position
        assert_eq!(distances[3][2], 0); // player tile = 0
        // a free neighboring tile = 1 ( so like (2,2), above in the room )
        assert_eq!(distances[2][2], 1);
        // a certain distance to the player
        assert_eq!(distances[18][22], 35);
    }
}
