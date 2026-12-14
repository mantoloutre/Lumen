mod enemy;
mod game_state;
mod hud;
mod inventory;
mod light;
mod map;
mod player;
mod ray;
mod renderer3d;
mod test;

use crate::enemy::EnemyType;
use enemy::Enemy;
use game_state::GameState;
use macroquad::prelude::*;
use map::GameMap;
use player::Player;
use player::camera::Camera;

const PLAYER_STARTING_POINT: Vec2 = Vec2::new(2.5, 3.5);
const PLAYER_STARTING_LOOKING_DIRECTION: Vec2 = Vec2::new(1.0, 0.0);
const ENEMY_STARTING_POINT: Vec2 = Vec2::new(18.0, 16.0);
const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 20;
#[macroquad::main(window_configuration)]
async fn main() {
    // only for testing todo remove when done :D
    let mut number_of_shot = 0;
    let mut game_state: GameState = GameState::new();
    let map: GameMap = GameMap::new(MAP_WIDTH, MAP_HEIGHT, 000000);
    let mut player: Player = Player::new(PLAYER_STARTING_POINT, PLAYER_STARTING_LOOKING_DIRECTION);
    //this enemy is for testing purpose todo remove and find a way to implement it automatically
    let enemy: Enemy = Enemy::new(ENEMY_STARTING_POINT, Vec2::new(1.0, 0.0), EnemyType::Lurker);
    let enemy2: Enemy = Enemy::new(
        vec2(ENEMY_STARTING_POINT.x + 2.0, ENEMY_STARTING_POINT.y + 2.0),
        vec2(1.0, 0.0),
        EnemyType::Lurker,
    );
    // the list containing all enemy
    let mut enemy_list: Vec<Enemy> = Vec::new();
    enemy_list.push(enemy);
    enemy_list.push(enemy2);
    let mut camera: Camera = Camera::new();
    loop {
        let delta_time = get_frame_time();
        // m to open or close the menu
        if is_key_pressed(KeyCode::M) {
            game_state.open_or_close_main_menu();
        }
        if game_state.main_menu_open() {
            //in case the cursor is grabbed
            set_cursor_grab(false);
            // in case the cursor is invisible
            show_mouse(true);
            game_state.draw_main_menu();
        } else {
            game_rendering(
                &map,
                &mut player,
                &mut enemy_list,
                &mut camera,
                delta_time,
                &mut number_of_shot,
            )
            .await;
        }
        next_frame().await;
    }
}
/// function to start the game
async fn game_rendering(
    map: &GameMap,
    player: &mut Player,
    enemy_list: &mut Vec<Enemy>,
    camera: &mut Camera,
    delta_time: f32,
    number_of_shots: &mut i32, //TODO remove when done testing :D
) {
    //updating data
    {
        player.update(delta_time, map);
        camera.follow(player);
        player.handle_shooting(camera, number_of_shots, map, enemy_list, delta_time);
        // updating each enemy
        for enemy in &mut *enemy_list {
            enemy.update(delta_time, player, map);
        }
        // making sure enemies aren't overlapping
        for i in 0..enemy_list.len() {
            for j in (i + 1)..enemy_list.len() {
                let enemy_a = &mut enemy_list[i];
                let enemy_b = &mut enemy_list[j];
                // the difference between two enemies
                let diff = enemy_a.pos - enemy_b.pos;
                // seeing if they are far enough from each other
                let min_dist = (enemy_a.radius() / 2.0) + (enemy_b.radius() / 2.0);
                if diff.length() < min_dist {
                    let push = diff.normalize() * (min_dist - diff.length()) * 0.5;
                    enemy_a.pos += push;
                    enemy_b.pos += push;
                }
            }
        }
        // cleaning the list of dead enemies
        enemy_list.retain(|e| !e.is_dead());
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
            ray::ray_testing_v2(player, &map);
            player.draw();
            for enemy in enemy_list {
                enemy.draw();
            }
        } else {
            // hiding the cursor & grabbing it
            set_cursor_grab(true);
            show_mouse(false);
            let mut enemy_pos_list: Vec<Vec2> = Vec::new();
            for enemy in enemy_list {
                enemy_pos_list.push(enemy.pos);
            }
            renderer3d::draw_3d_view(camera, map, &player.lamp_radius, &enemy_pos_list);
            hud::draw_aiming_square();
            hud::draw_hit_markers(player.hit_marker_timer, player.touched_enemy)
        }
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
