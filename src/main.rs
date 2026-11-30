mod map;
mod player;

use macroquad::prelude::*;
use player::Player;
const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 18;
#[macroquad::main(window_configuration)]
async fn main() {
    let mut map: Vec<Vec<u8>> = make_the_beautiful_map(MAP_WIDTH, MAP_HEIGHT, 00000000);
    let mut player: Player = Player::new(Vec2::new(2.5, 3.5), Vec2::new(1.0, 0.0));
    loop {
        let delta_time = get_frame_time();
        //todo logic
        player.update(delta_time);
        clear_background(Color::from(BLACK));
        //todo drawing
        draw_grid(&map);
        player.draw();
        next_frame().await;
    }
}
fn draw_grid(map: &Vec<Vec<u8>>) {
    let cs = map::cell_size();
    for row in 0..MAP_HEIGHT {
        for column in 0..MAP_WIDTH {
            let screen_x: f32 = column as f32 * cs.x;
            let screen_y: f32 = row as f32 * cs.y;
            draw_rectangle(
                screen_x,
                screen_y,
                cs.x,
                cs.y,
                if map[row][column] == 1 {
                    DARKGRAY
                } else {
                    BROWN
                },
            );
        }
    }
}
fn making_ray_for_colum(x: usize) {
    //TODO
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
fn is_wall(pos_x: usize, pos_y: usize, map: &Vec<Vec<u8>>) -> bool {
    map[pos_x][pos_y] == 1
}
fn window_configuration() -> Conf {
    Conf {
        window_title: "Lumen".to_owned(),
        window_width: 800,
        window_height: 480,
        ..Default::default()
    }
}
