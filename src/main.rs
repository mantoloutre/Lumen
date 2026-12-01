mod light;
mod map;
mod player;

use macroquad::prelude::*;
use player::Player;
const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 18;
#[macroquad::main(window_configuration)]
async fn main() {
    let mut map: Vec<Vec<u8>> = map::make_the_beautiful_map(MAP_WIDTH, MAP_HEIGHT, 00000000);
    let mut player: Player = Player::new(Vec2::new(2.5, 3.5), Vec2::new(1.0, 0.0));
    loop {
        let delta_time = get_frame_time();
        //todo logic
        //TODO remove map cuz i dont like that using it like this
        player.update(delta_time, &map);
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
fn window_configuration() -> Conf {
    Conf {
        window_title: "Lumen".to_owned(),
        window_width: 800,
        window_height: 480,
        ..Default::default()
    }
}
