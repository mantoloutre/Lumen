mod player;

use macroquad::prelude::*;
use player::Player;
const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 18;
#[macroquad::main(window_configuration)]
async fn main() {
    loop {
        let delta_time = get_frame_time();
        //todo logic
        clear_background(Color::from(BLACK));
        //todo drawing
        next_frame().await;
    }
}
fn make_the_beautiful_map(width: usize, height: usize, map_seed: u64) -> Vec<Vec<u8>>{
    //creating the map would be the first step
    //for now everything is wall ( 1 )
    let mut map = vec![vec![1u8; width]; height];
    //creating the rooms
    //size is 24 width by 18 heigh
    let rooms = [(2,2,8,6)];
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
fn window_configuration() -> Conf {
    Conf{
        window_title: "Lumen".to_owned(),
        window_width: 800,
        window_height: 480,
        ..Default::default()
    }
}
//old code used for understanding macroquad better
/*
let mut player: Player = Player::new();
loop {
    //get the time it took to load the last frame
    let delta_time: f32 = get_frame_time();
    //todo make the player update
    player.update_position(delta_time);
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    player.draw();
    next_frame().await
}
 */