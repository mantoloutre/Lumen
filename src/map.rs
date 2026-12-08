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
                    map[y][x] = 0;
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
    pub(crate) fn path_finder(&self, player_pos: Vec2) /*-> Vec<Vec<u32>>*/
    {
        const INFINITE: i32 = 999999;
        let mut queue: VecDeque<Vec2> = VecDeque::new();
        //distance from the player
        let mut distance = vec![vec![INFINITE; self.width]; self.height];
        let starting_point = GameMap::get_tile_with_pos(player_pos);
        //making the line and column to use for later
        let line = starting_point.y as usize;
        let column = starting_point.x as usize;
        //making the itinial be 0
        distance[line][column] = 0;
        queue.push_back(starting_point);
        // as long as the queue isnt empty
        while let Some(current) = queue.pop_front() {
            // useful variable to set the correct distance
            let dist = distance[current.y as usize][current.x as usize];
            // finding out if the top is good
            let top = Self::get_tile_up(self, current);
            if top.1 == GameMap::WALL {
                //TODO its a wall, so not valid
            } else {
                distance[top.0.y as usize][top.0.x as usize] += dist + 1;
                // adding the top tile to the queue
                queue.push_back(top.0);
            }
            // finding out if the bottom is good
            {
                let bottom = Self::get_tile_down(self, current);
                if bottom.1 == GameMap::WALL {
                    //TODO its a wall, so not valid
                } else {
                    // adding the bottom tile to the queue
                    queue.push_back(bottom.0);
                }
            }
            // finding out if the right is good
            let right = Self::get_tile_right(self, current);
            if right.1 == GameMap::WALL {
                //TODO wall
            } else {
                // adding the right tile to the queue
                queue.push_back(right.0);
            }
            // finding out if the left is good
            let left = Self::get_tile_left(self, current);
            if left.1 == GameMap::WALL {
                //TODO wall
            } else {
                //TODO not wall
            }
        }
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
    /// if the pos_tile is down to a room tile, we want to make sure the function for getting the
    /// up tile of it will indeed return the correct position and will return the room type
    /// which is 0.
    fn get_tile_up_from_pos_no_wall() {
        let result = GameMap::get_tile_up(&map(), vec2(2.0, 3.0));
        assert_eq!(result, (vec2(2.0, 2.0), 0));
    }
    #[test]
    /// # description
    ///
    /// if the pos_tile is down to a wall, we want to make sure the function for getting the up
    /// tile of it will indeed return the correct position and will return the wall type which
    /// is 1.
    fn get_tile_up_from_pos_yes_wall() {
        let result = GameMap::get_tile_up(&map(), vec2(2.0, 1.0));
        assert_eq!(result, (vec2(2.0, 0.0), 1));
    }
    #[test]
    /// # description
    ///
    /// if the pos_tile is up to a room tile, we want to make sure the function for getting
    /// the down tile of it will indeed return the correct position and will return the room
    /// type which is 0
    fn get_tile_down_from_pos_no_wall() {
        let result = GameMap::get_tile_down(&map(), vec2(2.0, 3.0));
        assert_eq!(result, (vec2(2.0, 4.0), 0));
    }
    #[test]
    /// # description
    ///
    /// if the pos_tile is up to a wall tile, we want to make sure the function for getting
    /// the down tile of it will indeed return the correct position and will return the wall
    /// type which is 1
    fn get_tile_down_from_pos_yes_wall() {
        let result = GameMap::get_tile_down(&map(), vec2(5.0, 18.0));
        assert_eq!(result, (vec2(5.0, 19.0), 1));
    }
    #[test]
    /// # description
    ///
    /// if the pos_tile is right to a room tile, we want to make the sure the function for
    /// getting the left of it will indeed return the correct position and will return the room
    /// type which is 0.
    fn get_tile_left_from_pos_no_wall() {
        let result = GameMap::get_tile_left(&map(), vec2(3.0, 2.0));
        assert_eq!(result, (vec2(2.0, 2.0), 0));
    }
    #[test]
    /// # description
    ///
    /// if the pos_tile is right to a wall, we want to make sure the function for getting
    /// the left of it will indeed return the correct position and will return the wall type
    /// which is 1.
    fn get_tile_left_from_pos_yes_wall() {
        let result = GameMap::get_tile_left(&map(), vec2(1.0, 2.0));
        assert_eq!(result, (vec2(0.0, 2.0), 1));
    }
    #[test]
    /// # description
    ///
    /// if the pos_tile is left to a room tile, we want to make sure the function for
    /// getting the right tile of it will indeed return the correct position and will return the
    /// room type which is 0.
    fn get_tile_right_from_pos_no_wall() {
        let result = GameMap::get_tile_right(&map(), vec2(1.0, 2.0));
        assert_eq!(result, (vec2(2.0, 2.0), 0));
    }
    #[test]
    /// # description
    ///
    /// if the pos_tile is left to a wall, we want to make sure the function for getting the
    /// right tile of it will indeed return the correct position and will return the wall type
    /// which is 1.
    fn get_tile_right_from_pos_yes_wall() {
        let result = GameMap::get_tile_right(&map(), vec2(22.0, 2.0));
        assert_eq!(result, (vec2(23.0, 2.0), 1));
    }
}
