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
    let map: GameMap = GameMap::new(1);
    let w_h = map.get_width_and_height();
    let mut player: Player = Player::new(map.player_spawn, PLAYER_STARTING_LOOKING_DIRECTION);
    //this enemy is for testing purpose todo remove and find a way to implement it automatically
    let enemy: Enemy = Enemy::new(
        map.enemy_spawn[0],
        Vec2::new(1.0, 0.0),
        EnemyType::Lurker { frozen: false },
    );
    let enemy2: Enemy = Enemy::new(
        map.enemy_spawn[0],
        vec2(1.0, 0.0),
        EnemyType::Lurker { frozen: false },
    );
    // the list containing all enemy
    let mut enemy_list: Vec<Enemy> = Vec::new();
    enemy_list.push(enemy);
    enemy_list.push(enemy2);
    let mut camera: Camera = Camera::new();
    loop {
        let delta_time = get_frame_time();
        // handles the key down before the main loop ( as the function name says )
        stuff_before_main_game_loop(&mut game_state, &mut enemy_list, &mut player, &mut camera)
            .await;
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
                &mut game_state,
                &mut number_of_shot,
            )
            .await;
        }
        next_frame().await;
    }
}
/// pretty self-explanatory function :D
async fn stuff_before_main_game_loop(
    game_state: &mut GameState,
    enemy_list: &mut Vec<Enemy>,
    player: &mut Player,
    camera: &mut Camera,
) {
    // is the player dead
    // m to open or close the menu
    if is_key_pressed(KeyCode::M) {
        game_state.open_or_close_main_menu();
    }
    if is_key_pressed(KeyCode::L) {
        game_state.reset_gameplay(enemy_list, player, camera);
    }
}
/// function that does the most of the game logic & rendering.
async fn game_rendering(
    map: &GameMap,
    player: &mut Player,
    enemy_list: &mut Vec<Enemy>,
    camera: &mut Camera,
    delta_time: f32,
    game_state: &mut GameState,
    number_of_shots: &mut i32, //TODO remove when done testing :D
) {
    //updating data
    {
        player.update(delta_time, map, game_state.minimap_open);
        camera.follow(player);
        player.handle_shooting(camera, number_of_shots, map, enemy_list, delta_time);
        // updating each enemy
        for enemy in &mut *enemy_list {
            let can_see_enemy = camera.get_enemy_onscreen(&enemy.pos).is_some()
                && camera.no_wall_between(&enemy.pos, map);
            // update position and state of enemy
            enemy.update(delta_time, player, map, &can_see_enemy);
            // see if the enemy can maybe damage the player
            enemy.try_damage_player(player, delta_time);
        }
        // making sure enemies aren't overlapping
        separate_enemies(enemy_list);
        // cleaning the list of dead enemies
        enemy_list.retain(|e| !e.is_dead());
        // seeing if its game over
    }
    //updating screen
    {
        clear_background(Color::from(GRAY));
        if is_key_pressed(KeyCode::Tab) {
            game_state.toggle_minimap();
        }
        if game_state.minimap_open {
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
            // putting enemy pos in another vec
            let enemy_pos_list: Vec<Vec2> = enemy_list.iter().map(|enemy| enemy.pos).collect();
            renderer3d::draw_3d_view(camera, map, &player.lamp_radius, &enemy_pos_list);
            hud::draw_aiming_square();
            hud::draw_hit_markers(player.hit_marker_timer, player.touched_enemy);
            hud::draw_player_health(player.hp);
        }
    }
}
/// function to separate the enemies in case they are overlapping
fn separate_enemies(enemy_list: &mut Vec<Enemy>) {
    for i in 0..enemy_list.len() {
        for j in (i + 1)..enemy_list.len() {
            // useful variables
            let pos_a = enemy_list[i].pos;
            let pos_b = enemy_list[j].pos;
            let radius_a = enemy_list[i].radius();
            let radius_b = enemy_list[j].radius();

            // now we calculate
            let diff: Vec2 = pos_a - pos_b;
            // how far appart they are
            let current_dist = diff.length();
            // how far appart they are supposed to be
            let min_dist = radius_a + radius_b;

            // we don't do anything if they are enough far appart
            if current_dist >= min_dist {
                continue;
            }

            //if there is something to do, we push
            // the enemy only moves half the overlap
            let half_overlap = (min_dist - current_dist) / 2.0;
            let push_direction: Vec2;
            // we need to handle in case the enemies ( unlikely to happen ) are almost same pos
            // and normalizing would give NaN
            if current_dist < 0.000001 {
                // simply going to push them on x-axis hoping this doesn't cause them
                // to clip in a wall.
                push_direction = vec2(1.0, 0.0)
            } else {
                push_direction = diff / current_dist;
            }
            // the amount we push
            let push_amount = push_direction * half_overlap;

            // now we actually apply the push
            // we don't push in the same direction too
            enemy_list[i].pos += push_amount;
            enemy_list[j].pos -= push_amount;
        }
    }
}
/// function for the configuration of the window
fn window_configuration() -> Conf {
    Conf {
        window_title: "Lumen".to_owned(),
        window_width: 800,
        window_height: 480,
        ..Default::default()
    }
}
/// TODO finish this function and use it
///
/// this function will return the size of the cell depending on the width
/// and the height of the map ( so you can give it any size ( preferably give the
/// GameMap.width and GameMap.height ( the object ))
fn scale(width: usize, height: usize) -> f32 {
    (screen_width() / width as f32).min(screen_height() / height as f32)
}
/// TODO finish this function and use it
fn offset(width: usize, height: usize) -> Vec2 {
    let s = scale(width, height);
    vec2(
        (screen_width() - s * width as f32) * 0.5,
        (screen_height() - s * height as f32) * 0.5,
    )
}
/// size of a cell on the screen, square
fn scale_v2() -> f32 {
    (screen_width() / MAP_WIDTH as f32).min(screen_height() / MAP_HEIGHT as f32)
}
/// offset to center the game in the middle of the screen if the window is bigger
fn offset_v2() -> Vec2 {
    let s = scale_v2();
    vec2(
        (screen_width() - s * MAP_WIDTH as f32) * 0.5,
        (screen_height() - s * MAP_HEIGHT as f32) * 0.5,
    )
}
