mod camera;
mod light;
mod map;
mod player;
mod ray;

use macroquad::prelude::*;
use map::GameMap;
use player::Player;
const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 18;
#[macroquad::main(window_configuration)]
async fn main() {
    let map: GameMap = GameMap::new(MAP_WIDTH, MAP_HEIGHT, 000000);
    let mut player: Player = Player::new(Vec2::new(2.5, 3.5), Vec2::new(1.0, 0.0));
    let mut minimap_shown: bool = false;
    loop {
        let delta_time = get_frame_time();
        //todo logic
        //TODO remove map cuz i dont like that using it like this
        player.update(delta_time, &map);
        clear_background(Color::from(GRAY));
        if is_key_pressed(KeyCode::Tab) {
            minimap_shown = !minimap_shown;
        }
        if minimap_shown {
            //todo drawing
            draw_grid(&map);
            ray::ray_testing_v2(&player, &map);
            player.draw();
        }
        next_frame().await;
    }
}
fn draw_grid(map: &GameMap) {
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
                if map.tiles[row][column] == GameMap::WALL {
                    DARKGRAY
                } else {
                    BROWN
                },
            )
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
/// size of a cell on the screen, square
fn scale() -> f32 {
    (screen_width() / MAP_WIDTH as f32).min(screen_height() / MAP_HEIGHT as f32)
}
/// offset to center the game in the middle of the screen if the window is bigger
fn offset() -> Vec2 {
    let s = scale();
    vec2(
        (screen_width() - s * MAP_WIDTH as f32) * 0.5,
        (screen_height() - s * MAP_HEIGHT as f32) * 0.5,
    )
}
