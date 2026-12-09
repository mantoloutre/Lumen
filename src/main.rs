mod camera;
mod enemy;
mod inventory;
mod light;
mod map;
mod menu;
mod player;
mod ray;
mod renderer3d;
mod test;

use crate::enemy::Enemy;
use camera::Camera;
use macroquad::prelude::*;
use map::GameMap;
use player::Player;
const PLAYER_STARTING_POINT: Vec2 = Vec2::new(2.5, 3.5);
const PLAYER_STARTING_LOOKING_DIRECTION: Vec2 = Vec2::new(1.0, 0.0);
const ENEMY_STARTING_POINT: Vec2 = Vec2::new(18.0, 16.0);
const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 20;
#[macroquad::main(window_configuration)]
async fn main() {
    let map: GameMap = GameMap::new(MAP_WIDTH, MAP_HEIGHT, 000000);
    let mut player: Player = Player::new(PLAYER_STARTING_POINT, PLAYER_STARTING_LOOKING_DIRECTION);
    //this ennemy is for testing purpose todo remove and find a way to implement it automatically
    let mut enemy: Enemy = Enemy::new(ENEMY_STARTING_POINT, Vec2::new(1.0, 0.0));
    let mut camera: Camera = Camera::new();
    loop {
        let delta_time = get_frame_time();
        //updating data
        {
            player.update(delta_time, &map);
            camera.follow(&player);
            enemy.update(delta_time, &player, &map);
        }
        //updating screen
        {
            clear_background(Color::from(GRAY));
            if is_key_pressed(KeyCode::Tab) {
                player.open_or_close_minimap();
            }
            if player.mini_open {
                // showing the cursor & releasing it
                set_cursor_grab(false);
                show_mouse(true);
                map.draw_grid();
                ray::ray_testing_v2(&player, &map);
                player.draw();
                enemy.draw();
            } else {
                // hiding the cursor & grabbing it
                set_cursor_grab(true);
                show_mouse(false);
                renderer3d::draw_3d_view(&camera, &map, &player.lamp_radius, &enemy.pos, player.pos);
            }
        }
        next_frame().await;
    }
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
