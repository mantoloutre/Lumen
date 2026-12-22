mod enemy;
mod game_state;
mod light;
mod map;
mod player;
mod ray;
mod renderer3d;
mod rng;
mod ui;

use crate::enemy::EnemyType;
use enemy::Enemy;
use game_state::GameState;
use macroquad::prelude::*;
use map::{GameMap, MapFile};
use player::Player;
use player::camera::Camera;
use ui::hud;
#[macroquad::main(window_configuration)]
async fn main() {
    let mut game_state: GameState = GameState::new();
    let level_data: MapFile = MapFile::new(game_state.level);
    // the list for all the enemies
    let mut enemy_list: Vec<Enemy> = Vec::new();
    game_state.initialize_game(game_state.level, &mut enemy_list);
    let mut map: GameMap = GameMap::new(level_data);
    let mut player: Player = Player::new(map.player_spawn, vec2(1.0, 0.0));
    let mut camera: Camera = Camera::new();
    let mut screen: Screen = Screen::MainMenu;
    loop {
        // clearing the background
        clear_background(BLACK);
        match screen {
            Screen::MainMenu => {
                // TODO handle main menu
                match ui::main_menu::draw().await {
                    ui::UiActions::StartGame => {
                        screen = Screen::Playing3d;
                        // TODO reset or sum
                    }
                    _ => { // nothing happen here
                    }
                }
            }
            Screen::Paused => {
                // TODO handle paused menu
            }
            Screen::Playing3d => {
                // TODO handle playing in 3d view
                let delta_time = get_frame_time();
                // logical block
                logical_block(
                    delta_time,
                    &mut player,
                    &map,
                    &mut enemy_list,
                    &mut camera,
                    &game_state,
                )
                .await;
                if is_key_pressed(KeyCode::Tab) {
                    game_state.toggle_minimap();
                }
                rendering_block_3d(&mut game_state, &map, &player, &mut enemy_list, &camera).await;
            }
            Screen::PlayingMinimap => {
                // TODO handle playing in minimap view
                let delta_time = get_frame_time();
                logical_block(
                    delta_time,
                    &mut player,
                    &map,
                    &mut enemy_list,
                    &mut camera,
                    &game_state,
                )
                .await;
                if is_key_pressed(KeyCode::Tab) {}
            }
        }
        next_frame().await;
    }
}
async fn rendering_block_minimap(map: &GameMap, player: &Player, enemy_list: &[Enemy]) {
    // showing the cursor & releasing it
    set_cursor_grab(false);
    show_mouse(true);
    map.draw_grid();
    ray::ray_testing_v2(player, map);
    player.draw(map);
    for enemy in enemy_list {
        enemy.draw(map);
    }
}
async fn rendering_block_3d(
    game_state: &mut GameState,
    map: &GameMap,
    player: &Player,
    enemy_list: &mut Vec<Enemy>,
    camera: &Camera,
) {
    clear_background(GRAY);
    if game_state.minimap_open {
        // showing the cursor & releasing it
        set_cursor_grab(false);
        show_mouse(true);
        map.draw_grid();
        ray::ray_testing_v2(player, map);
        player.draw(map);
        for enemy in enemy_list {
            enemy.draw(map);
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
/// function to update the logical side
async fn logical_block(
    delta_time: f32,
    player: &mut Player,
    map: &GameMap,
    enemy_list: &mut Vec<Enemy>,
    camera: &mut Camera,
    game_state: &GameState,
) {
    //TODO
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
const PLAYER_STARTING_LOOKING_DIRECTION: Vec2 = Vec2::new(1.0, 0.0);
//#[macroquad::main(window_configuration)]
async fn main_v1() {
    let mut game_state: GameState = GameState::new();
    let level_data: MapFile = MapFile::new(game_state.level);
    // the list containing all enemy
    let mut enemy_list: Vec<Enemy> = Vec::new();
    game_state.initialize_game(1, &mut enemy_list);
    let mut map: GameMap = GameMap::new(level_data);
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
            ui::main_menu::draw().await;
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
/// the enum containing the different screens
/// that are going to be used.
enum Screen {
    MainMenu,
    Playing3d,
    PlayingMinimap,
    Paused,
    // Inventory, TODO
    // Shop, TODO
}
/// pretty self-explanatory function :D
///
/// ## what does it do:
///
/// - open or close the main menu, if applicable ( only if "m" key is pressed )
/// - reset the game, if applicable ( only if "l" key is pressed )
/// - change the level, if applicable ( only if "b" or "n" is pressed )
///     - b will make level go down ( by 1 ) ( min 0 )
///     - n will make level go up ( by 1 ) ( fallback if level doesn't exist )
async fn stuff_before_main_game_loop(
    game_state: &mut GameState,
    enemy_list: &mut Vec<Enemy>,
    player: &mut Player,
    camera: &mut Camera,
    map: &mut GameMap,
) {
    // is the player dead
    if player.hp == 0 {
        game_state.player_dead = true;
    }
    // m to open or close the menu
    //if is_key_pressed(KeyCode::M) {
    //  game_state.open_or_close_main_menu();
    //}
    if is_key_pressed(KeyCode::L) {
        game_state.reset_gameplay(enemy_list, player, map.player_spawn, camera);
    }
    // seeing if any map change
    // variable to know if we add or sub the level
    let add = is_key_pressed(KeyCode::N);
    let sub = is_key_pressed(KeyCode::B);
    // making sure cant have both at same time
    if (add || sub) && !(add && sub) {
        // now we do depending
        if add {
            game_state.level = game_state.level.saturating_add(1);
        }
        if sub {
            game_state.level = game_state.level.saturating_sub(1);
        }
        // then we do the rest
        let map_file = MapFile::new(game_state.level);
        *map = GameMap::new(map_file);
        game_state.reset_gameplay(enemy_list, player, map.player_spawn, camera);
    }
}
/// function that does the most of the game logic & rendering.
///
/// It updates all data, then will update the rendering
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
        clear_background(GRAY);
        if is_key_pressed(KeyCode::Tab) {
            game_state.toggle_minimap();
        }
        if game_state.minimap_open {
            // showing the cursor & releasing it
            set_cursor_grab(false);
            show_mouse(true);
            map.draw_grid();
            ray::ray_testing_v2(player, map);
            player.draw(map);
            for enemy in enemy_list {
                enemy.draw(map);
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
fn separate_enemies(enemy_list: &mut [Enemy]) {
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

            // TODO refactor theses matches!
            // now we actually apply the push
            // we don't push in the same direction too
            if matches!(enemy_list[i].kind, EnemyType::Lurker { .. }) {
                if !enemy_list[i].is_frozen() {
                    enemy_list[i].pos += push_amount;
                }
            } else {
                enemy_list[i].pos += push_amount;
            }
            if matches!(enemy_list[j].kind, EnemyType::Lurker { .. }) {
                if !enemy_list[j].is_frozen() {
                    enemy_list[j].pos -= push_amount;
                }
            } else {
                enemy_list[j].pos -= push_amount;
            }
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
