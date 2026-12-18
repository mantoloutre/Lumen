use macroquad::prelude::*;
use std::collections::VecDeque;
use std::fs::File;
use std::io;
use std::io::{BufRead, BufReader};

pub struct GameMap {
    ///the vec containing all tiles
    pub(crate) tiles: Vec<Vec<u8>>,
    /// width of the map
    width: usize,
    /// height of the map
    height: usize,
    /// the player spawn (unique)
    pub(crate) player_spawn: Vec2,
    /// the enemy spawn ( can be multiple )
    pub(crate) enemy_spawn: Vec<Vec2>,
}
impl GameMap {
    pub(crate) const WALL: u8 = 1;
    pub(crate) const ROOM: u8 = 0;
    pub(crate) const ENEMY_SPAWN: u8 = 5;
    pub(crate) const PLAYER_SPAWN: u8 = 4;
    /// function to create a new default map
    pub(crate) fn new_default() -> Self {
        let (tiles, width, height, player_spawn, enemy_spawn) = default_map();
        GameMap {
            tiles,
            width,
            height,
            player_spawn,
            enemy_spawn,
        }
    }
    /// simple function to get the width and the height of the current map
    pub(crate) fn get_width_and_height(&self) -> (usize, usize) {
        (self.width, self.height)
    }
    /// function to create a new map. you have to give the level you want
    pub(crate) fn new(level: usize) -> Self {
        // create the file path depending on the level the player is at
        let file_path = format!("assets/level{}.txt", level);
        // create the tile, width and height to create a GameMap
        let (tiles, width, height, player_spawn, enemy_spawn) = read_map_from_text(&file_path)
            .unwrap_or_else(|e| {
                println!("Couldnt open the file :{}", e);
                default_map()
            });
        GameMap {
            tiles,
            width,
            height,
            player_spawn,
            enemy_spawn,
        }
    }
    /// TODO finish this function and use it
    ///
    /// this function will return the size of the cell depending on the width
    /// and the height of the map ( so you can give it any size ( preferably give the
    /// GameMap.width and GameMap.height ( the object ))
    pub(crate) fn scale(&self) -> f32 {
        (screen_width() / self.width as f32).min(screen_height() / self.height as f32)
    }
    /// TODO finish this function and use it
    pub(crate) fn offset(&self) -> Vec2 {
        let s = self.scale();
        vec2(
            (screen_width() - s * self.width as f32) * 0.5,
            (screen_height() - s * self.height as f32) * 0.5,
        )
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
        // if it's out of bound
        if tx < 0 || ty < 0 || tx >= self.width as i32 || ty >= self.height as i32 {
            return false;
        }
        self.tiles[ty as usize][tx as usize] == GameMap::WALL
    }
    ///function to draw the grid in the map
    ///
    /// it's not really a grid tho, just saying
    pub(crate) fn draw_grid(&self) {
        let (width, height) = self.get_width_and_height();
        let s = self.scale();
        let offset = self.offset();
        for row in 0..height {
            for column in 0..width {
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
        //making the initial be 0
        distance[starting_point.y as usize][starting_point.x as usize] = 0;
        queue.push_back(starting_point);
        // as long as the queue isn't empty
        while let Some(current) = queue.pop_front() {
            // useful variable to set the correct distance
            let dist = distance[current.y as usize][current.x as usize];
            let around = [
                self.get_tile_up(current),
                self.get_tile_down(current),
                self.get_tile_right(current),
                self.get_tile_left(current),
            ];
            // checking top, down, right and left.
            for (pos, tile_type) in around {
                if tile_type != GameMap::WALL {
                    let line = pos.y as usize;
                    let column = pos.x as usize;
                    if self.is_inbound(pos) && distance[line][column] == INFINITE {
                        distance[line][column] = dist + 1;
                        // adding it to the queue
                        queue.push_back(pos);
                    }
                }
            }
        }
        // we return the distance
        distance
    }
}
/// this function returns Result<(map, width, height, player_spawn_point, Vec<enemy_spawn_points)>
fn read_map_from_text(
    file_path: &str,
) -> io::Result<(Vec<Vec<u8>>, usize, usize, Vec2, Vec<Vec2>)> {
    // TODO
    match File::open(file_path) {
        Ok(file) => {
            // useful const & var
            const MIN_WIDTH: usize = 3;
            const MIN_HEIGHT: usize = 3;
            const PLAYER_SPAWN_COUNT: usize = 1;
            const MIN_ENEMY_SPAWN_COUNT: usize = 1;
            let mut player_spawn = 0;
            let mut enemy_spawn = 0;
            let mut player_spawn_point = Vec2::ZERO;
            let mut enemy_spawn_point = vec![];
            // the reader to read the file
            let reader = BufReader::new(file);
            // the tile we will return
            let mut tiles = vec![];
            // the length of a line to make sure its always same length
            let mut expected_length: Option<usize> = None;
            // y variable to be able to use to set spawns
            let mut y: usize = 0;
            // for each line we read and convert to a Vec<Vec<u8>>
            for line in reader.lines() {
                let line = line?;
                // making sure there is no empty lines
                if line.trim().is_empty() {
                    continue;
                }
                y += 1;
                let mut row: Vec<u8> = vec![GameMap::WALL];
                row.extend(line.chars().enumerate().map(|(x, c)| match c {
                    '0' => GameMap::ROOM,
                    '1' => GameMap::WALL,
                    '4' => {
                        player_spawn += 1;
                        // only set the spawn point the first time
                        if player_spawn_point == Vec2::ZERO {
                            // set the x and y
                            player_spawn_point = vec2((x + 1) as f32 + 0.5, (y as f32) + 0.5);
                        }
                        GameMap::PLAYER_SPAWN
                    }
                    '5' => {
                        enemy_spawn_point.push(vec2(((x + 1) as f32 + 0.5), (y as f32) + 0.5));
                        enemy_spawn += 1;
                        GameMap::ENEMY_SPAWN
                    }
                    _ => GameMap::WALL,
                }));
                row.push(GameMap::WALL);
                tiles.push(row);
            }
            //making sure tiles isn't empty
            if tiles.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "map is empty :/",
                ));
            }
            // we put walls on first and last line
            let width = tiles[0].len();
            tiles.insert(0, vec![GameMap::WALL; width]);
            tiles.push(vec![GameMap::WALL; width]);
            let height = tiles.len();
            if width >= MIN_WIDTH // enough width?
                && height >= MIN_HEIGHT // enough height?
                && player_spawn == PLAYER_SPAWN_COUNT // enough player spawn point?
                && enemy_spawn >= MIN_ENEMY_SPAWN_COUNT
            // enough enemy spawn point?
            {
                Ok((tiles, width, height, player_spawn_point, enemy_spawn_point))
            } else {
                Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "map requirement not met",
                ))
            }
        }
        Err(e) => Err(e),
    }
}
/// function to create the default map
///
/// ## returns
///
/// (tiles, width, height, player_spawn, Vec<enemy_spawn>)
fn default_map() -> (Vec<Vec<u8>>, usize, usize, Vec2, Vec<Vec2>) {
    const MAP_WIDTH: usize = 24;
    const MAP_HEIGHT: usize = 20;
    //creating the map would be the first step
    //for now everything is wall ( 1 )
    let mut map = vec![vec![1u8; 24]; 20];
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
        for row in map.iter_mut().skip(room_y).take(room_height) {
            row[room_x..room_x + room_width].fill(GameMap::ROOM);
        }
    }
    let player_spawn = Vec2::new(2.5, 3.5);
    let enemy_spawns = vec![Vec2::new(18.0, 16.0)];
    (map, MAP_WIDTH, MAP_HEIGHT, player_spawn, enemy_spawns)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::map;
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
    /// testing inbound & outbound to make sure it get caught properly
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
