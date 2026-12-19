use macroquad::prelude::*;
use std::collections::VecDeque;
use std::fs::File;
use std::io;
use std::io::{BufRead, BufReader};

pub(crate) struct GameMap {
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
struct MapFile {
    /// the Vec containing each rows of tiles
    tiles: Vec<Vec<u8>>,
    /// the width of the map ( in cells )
    width: usize,
    /// the height of the map ( in cells )
    height: usize,
    /// the position of the player spawn ( in cells )
    player_spawn: Vec2,
    /// the list of enemy spawn ( in cells )
    enemy_spawn: Vec<Vec2>,
    /// the count of each enemy
    enemy_counts: EnemyCounts,
}
/// the struct for the counts of each type
struct EnemyCounts {
    /// the count of crawlers
    crawler: usize,
    /// the count of lurkers
    lurker: usize,
    /// the count of moths
    moth: usize,
    /// the count of light thieves
    light_thief: usize,
}
impl EnemyCounts {
    fn new()
}
impl MapFile {
    fn new(file_path: &str) -> Self {
        MapFile = read_map_from_text(file_path)
    }
    fn fall_back() -> Self {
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
        (
            map,
            MAP_WIDTH,
            MAP_HEIGHT,
            player_spawn,
            enemy_spawns,
            0,
            2,
            0,
            0,
        );
        MapFile {

        }
    }
    /// this function returns Result<(map, width, height, player_spawn_point, Vec<enemy_spawn_points)>
    ///
    /// TODO maybe make another function return the number of enemy instead?
    fn read_map_from_text(
        file_path: &str,
    ) -> io::Result<(
        Vec<Vec<u8>>,
        usize,
        usize,
        Vec2,
        Vec<Vec2>,
        usize,
        usize,
        usize,
        usize,
    )> {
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
                let mut nb_crawlers: usize = 0;
                let mut nb_lurker: usize = 0;
                let mut nb_moth: usize = 0;
                let mut nb_light_thief: usize = 0;
                // the reader to read the file
                let reader = BufReader::new(file);
                // the tile we will return
                let mut tiles = vec![];
                // the length of a line to make sure its always same length
                let mut expected_length: Option<usize> = None;
                // for first 4 line we find how much enemies there is
                let mut lines = reader.lines();
                for line in lines.by_ref().take(4) {
                    let line = line?;
                    let (name, value) = line.split_once(':').ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidData,
                            "Missing the ':', cannot parse properly",
                        )
                    })?;
                    let count: usize = value.trim().parse().map_err(|_| {
                        io::Error::new(io::ErrorKind::InvalidData, "Invalid number of enemies")
                    })?;
                    match name.trim() {
                        "Crawler" => nb_crawlers = count,
                        "Lurker" => nb_lurker = count,
                        "Moth" => nb_moth = count,
                        "LightThief" => nb_light_thief = count,
                        _ => {
                            // wont do anything if it doesnt match
                        }
                    }
                }
                // y variable to be able to use to set spawns
                let mut y: usize = 0;
                // for each line we read and convert to a Vec<Vec<u8>>
                for line in lines {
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
                    && player_spawn == PLAYER_SPAWN_COUNT // 1 player spawn point
                    // min 1 enemy spawn point
                    && enemy_spawn >= MIN_ENEMY_SPAWN_COUNT
                {
                    Ok((
                        tiles,
                        width,
                        height,
                        player_spawn_point,
                        enemy_spawn_point,
                        nb_crawlers,
                        nb_lurker,
                        nb_moth,
                        nb_light_thief,
                    ))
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
}
impl GameMap {
    pub(crate) const WALL: u8 = 1;
    pub(crate) const ROOM: u8 = 0;
    pub(crate) const ENEMY_SPAWN: u8 = 5;
    pub(crate) const PLAYER_SPAWN: u8 = 4;
    /// simple function to get the width and the height of the current map
    pub(crate) fn get_width_and_height(&self) -> (usize, usize) {
        (self.width, self.height)
    }
    /// function to create a new map. you have to give the level you want
    pub(crate) fn new(level: usize) -> Self {
        // create the file path depending on the level the player is at
        let file_path = format!("assets/level{}.txt", level);
        // create the tile, width and height to create a GameMap
        let (
            tiles,
            width,
            height,
            player_spawn,
            enemy_spawn,
            crawler_count,
            lurker_count,
            moth_count,
            light_thief_count,
        ) = read_map_from_text(&file_path).unwrap_or_else(|e| {
            println!("Couldnt open the file : {}", e);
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
    /// this function will return the size of the cell depending on the width
    /// and the height of the map ( so you can give it any size ( preferably give the
    /// GameMap.width and GameMap.height ( the object ))
    pub(crate) fn scale(&self) -> f32 {
        (screen_width() / self.width as f32).min(screen_height() / self.height as f32)
    }
    /// the offset on the screen depending on the size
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
    /// get the tile up from the tile you give this function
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

/// function to create the default map
///
/// ## returns
///
/// (tiles, width, height, player_spawn, Vec<enemy_spawn>)
fn default_map() -> (
    Vec<Vec<u8>>,
    usize,
    usize,
    Vec2,
    Vec<Vec2>,
    usize,
    usize,
    usize,
    usize,
) {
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
    (
        map,
        MAP_WIDTH,
        MAP_HEIGHT,
        player_spawn,
        enemy_spawns,
        0,
        2,
        0,
        0,
    )
}
