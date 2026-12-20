mod enemy;
mod game_state;
mod hud;
mod inventory;
mod light;
mod map;
mod player;
mod ray;
mod renderer3d;
mod rng;

use crate::enemy::EnemyType;
use enemy::Enemy;
use game_state::GameState;
use macroquad::prelude::*;
use map::{GameMap, MapFile};
use player::Player;
use player::camera::Camera;

const PLAYER_STARTING_POINT: Vec2 = Vec2::new(2.5, 3.5);
const PLAYER_STARTING_LOOKING_DIRECTION: Vec2 = Vec2::new(1.0, 0.0);
const ENEMY_STARTING_POINT: Vec2 = Vec2::new(18.0, 16.0);
#[macroquad::main(window_configuration)]
async fn main() {
    let mut game_state: GameState = GameState::new();
    let level_data: MapFile = MapFile::new(1);
    // the list containing all enemy
    let mut enemy_list: Vec<Enemy> = Vec::new();
    {
        // random ahh number :D
        let mut rng = rng::Rng::new(8592837572);
        // for each crawler we put them in the list
        for x in 0..level_data.enemy_counts.crawler {
            let random_spawn = rng.range(level_data.enemy_spawns.len() as u64);
            enemy_list.push(Enemy::new(
                level_data.enemy_spawns[random_spawn as usize],
                Vec2::new(1.0, 0.0),
                EnemyType::Crawler,
            ));
        }
        // for each lurker we put them in the list
        for x in 0..level_data.enemy_counts.lurker {
            let random_spawn = rng.range(level_data.enemy_spawns.len() as u64);
            enemy_list.push(Enemy::new(
                level_data.enemy_spawns[random_spawn as usize],
                Vec2::new(1.0, 0.0),
                EnemyType::Lurker { frozen: false },
            ));
        }
        // for each moth we put them in the list
        for x in 0..level_data.enemy_counts.moth {
            let random_spawn = rng.range(level_data.enemy_spawns.len() as u64);
            enemy_list.push(Enemy::new(
                level_data.enemy_spawns[random_spawn as usize],
                Vec2::new(1.0, 0.0),
                EnemyType::Moth,
            ));
        }
        // for each light thief we put them in the list
        for x in 0..level_data.enemy_counts.light_thief {
            let random_spawn = rng.range(level_data.enemy_spawns.len() as u64);
            enemy_list.push(Enemy::new(
                level_data.enemy_spawns[random_spawn as usize],
                Vec2::new(1.0, 0.0),
                EnemyType::LightThief,
            ))
        }
    }
    let mut map: GameMap = GameMap::new(level_data);
    let w_h = map.get_width_and_height();
    let mut player: Player = Player::new(map.player_spawn, PLAYER_STARTING_LOOKING_DIRECTION);
    let mut camera: Camera = Camera::new();
    loop {
        let delta_time = get_frame_time();
        // handles the key down before the main loop ( as the function name says )
        stuff_before_main_game_loop(
            &mut game_state,
            &mut enemy_list,
            &mut player,
            &mut camera,
            &mut map,
        )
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
    map: &mut GameMap,
) {
    // is the player dead
    // m to open or close the menu
    if is_key_pressed(KeyCode::M) {
        game_state.open_or_close_main_menu();
    }
    if is_key_pressed(KeyCode::L) {
        game_state.reset_gameplay(enemy_list, player, camera);
    }
    // seeing if any map change
    // TODO finish this
    if is_key_pressed(KeyCode::N) {
        // adding one ( with guard )
        game_state.level = game_state.level.saturating_add(1);
        // creating the new map
        let map_file = MapFile::new(game_state.level);
        *map = GameMap::new(map_file);
        // resetting the game
        game_state.reset_gameplay(enemy_list, player, camera);
    } else if is_key_pressed(KeyCode::B) {
        // reducing level ( min 0 )
        game_state.level = game_state.level.saturating_sub(1);
        // creating the new map
        let map_file = MapFile::new(game_state.level);
        *map = GameMap::new(map_file);
        // resetting the game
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
) {
    //updating data
    {
        player.update(delta_time, map, game_state.minimap_open);
        camera.follow(player);
        player.handle_shooting(camera, map, enemy_list, delta_time);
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
            player.draw(map);
            for enemy in enemy_list {
                enemy.draw(&map);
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
