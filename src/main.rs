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
use crate::ui::UiActions;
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
    game_state.initialize_game(&mut enemy_list);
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
                // unlock mouse and appear it
                appear_mouse();
                match ui::main_menu::draw().await {
                    UiActions::StartGame => {
                        screen = Screen::Playing3d;
                    }
                    UiActions::GoShop => {
                        screen = Screen::Shop;
                    }
                    _ => { // nothing happen here
                    }
                }
            }
            Screen::Paused => {
                // TODO handle paused menu
                // unlock mouse and appear it
                appear_mouse();
                match ui::pause_screen::draw().await {
                    // TODO finish this
                    UiActions::ResumeLevel => {
                        screen = Screen::Playing3d;
                    }
                    UiActions::QuitLevel => {
                        screen = Screen::MainMenu;
                    }
                    _ => {
                        // nothing happen here
                    }
                }
            }
            Screen::Playing3d => {
                // TODO decompose the stuff_before_main_game_loop function?
                match stuff_before_main_game_loop(
                    &mut game_state,
                    &mut enemy_list,
                    &mut player,
                    &mut camera,
                    &mut map,
                )
                .await
                {
                    UiActions::None => {
                        let delta_time = get_frame_time();
                        // logical block
                        logical_block(
                            delta_time,
                            &mut player,
                            &map,
                            &mut enemy_list,
                            &mut camera,
                            &screen,
                        )
                        .await;
                        rendering_block_3d(
                            &mut game_state,
                            &map,
                            &player,
                            &mut enemy_list,
                            &camera,
                        )
                        .await;

                        // if the player died in this part
                        if player.hp == 0 {
                            screen = Screen::Death;
                        }
                    }
                    // if we open the minimap
                    UiActions::ToggleMinimap => {
                        screen = Screen::PlayingMinimap;
                    }
                    // if we decide to pause the level
                    UiActions::PauseLevel => {
                        screen = Screen::Paused;
                    }
                    UiActions::QuitLevel => {
                        screen = Screen::MainMenu;
                    }
                    _ => {
                        // nothing happens here
                    }
                }
                if enemy_list.is_empty() {
                    screen = Screen::Win;
                }
            }
            Screen::PlayingMinimap => {
                // TODO handle playing in minimap view
                match stuff_before_main_game_loop(
                    &mut game_state,
                    &mut enemy_list,
                    &mut player,
                    &mut camera,
                    &mut map,
                )
                .await
                {
                    UiActions::None => {
                        let delta_time = get_frame_time();
                        logical_block(
                            delta_time,
                            &mut player,
                            &map,
                            &mut enemy_list,
                            &mut camera,
                            &screen,
                        )
                        .await;
                        rendering_block_minimap(&map, &player, &enemy_list).await;
                        // if the player died here
                        if player.hp == 0 {
                            screen = Screen::Death
                        }
                    }
                    // if we close the minimap
                    UiActions::ToggleMinimap => {
                        screen = Screen::Playing3d;
                    }
                    UiActions::PauseLevel => {
                        screen = Screen::Paused;
                    }
                    UiActions::QuitLevel => {
                        screen = Screen::MainMenu;
                    }
                    _ => {
                        // nothing happens here
                    }
                }
                if enemy_list.is_empty() {
                    screen = Screen::Win;
                }
            }
            Screen::Death => {
                // TODO handle the death screen
                appear_mouse();
                match ui::death_screen::render_death_screen(&mut game_state) {
                    UiActions::QuitLevel => {
                        screen = Screen::MainMenu;
                        game_state.level = 1;
                        change_level(
                            &mut game_state,
                            &mut map,
                            &mut enemy_list,
                            &mut player,
                            &mut camera,
                        );
                    }
                    _ => {
                        // nothing happens here
                    }
                }
            }
            Screen::Win => {
                appear_mouse();
                match ui::level_win::draw() {
                    UiActions::QuitLevel => {
                        game_state.level = 1;
                        change_level(
                            &mut game_state,
                            &mut map,
                            &mut enemy_list,
                            &mut player,
                            &mut camera,
                        );
                        screen = Screen::MainMenu;
                    }
                    UiActions::NextLevel => {
                        game_state.level += 1;
                        change_level(
                            &mut game_state,
                            &mut map,
                            &mut enemy_list,
                            &mut player,
                            &mut camera,
                        );
                        screen = Screen::Playing3d;
                    }
                    _ => {
                        // nothing happen here
                    }
                }
            }
            Screen::Shop => {
                appear_mouse();
                match ui::shop::draw(&player) {
                    UiActions::GoMenu => {
                        screen = Screen::MainMenu;
                    }
                    _ => {
                        // nothing happens here
                    }
                }
            }
        }
        next_frame().await;
    }
}
/// Release and show the mouse
fn appear_mouse() {
    set_cursor_grab(false);
    show_mouse(true);
}
/// Grab and hide the mouse
fn disappear_mouse() {
    set_cursor_grab(true);
    show_mouse(false);
}
/// This is simply a "cheat function" to be able to finish level
/// as quick as possible if i need to test stuff according to the level
async fn cheating_stuff(enemy_list: &mut [Enemy]) {
    // this will set the hp of each enemy to 0
    if is_key_pressed(KeyCode::U) {
        for enemy in enemy_list {
            enemy.hp = 0;
        }
    }
}
/// function to render everything when in the minimap view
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
/// function to render everything needed to render in 3d view
async fn rendering_block_3d(
    game_state: &mut GameState,
    map: &GameMap,
    player: &Player,
    enemy_list: &mut [Enemy],
    camera: &Camera,
) {
    clear_background(GRAY);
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
/// Must be called after stuff_before_main_game_loop function
async fn logical_block(
    delta_time: f32,
    player: &mut Player,
    map: &GameMap,
    enemy_list: &mut Vec<Enemy>,
    camera: &mut Camera,
    screen: &Screen,
) {
    player.update(delta_time, map, matches!(screen, Screen::PlayingMinimap));
    camera.follow(player);
    player.handle_shooting(camera, map, enemy_list, delta_time);
    // the list of frozen lurker position
    let mut frozen_lurkers: Vec<Vec2> = vec![];
    // adding the frozen lurker tile position
    for enemy in &*enemy_list {
        if matches!(enemy.kind, EnemyType::Lurker { .. }) && enemy.is_frozen() {
            frozen_lurkers.push(GameMap::get_tile_with_pos(enemy.pos))
        }
    }
    let paths = map.path_finder(player.pos, &frozen_lurkers);
    // updating each enemy
    for enemy in &mut *enemy_list {
        // can we see the enemy ( for the lurker )
        let can_see_enemy = camera.get_enemy_onscreen(&enemy.pos).is_some()
            && camera.no_wall_between(&enemy.pos, map);

        // update position and state of enemy
        enemy.update(delta_time, player, map, &can_see_enemy, &paths);
        // see if the enemy can maybe damage the player
        enemy.try_damage_player(player, delta_time);
    }
    // making sure enemies aren't overlapping
    separate_enemies(enemy_list, map);
    // cleaning the list of dead enemies
    enemy_list.retain(|e| !e.is_dead());
}
/// the enum containing the different screens
/// that are going to be used.
enum Screen {
    MainMenu,
    Playing3d,
    PlayingMinimap,
    Paused,
    Death,
    Win,
    // Inventory, TODO
    Shop,
}
/// function to be called before the logical_block function
///
/// ## what does it do:
///
/// - seeing if the enemy is dead
/// - open or close the main menu, if applicable ( only if "m" key is pressed )
/// - reset the game, if applicable ( only if "l" key is pressed )
/// - change the level, if applicable ( only if "b" or "n" is pressed )
///     - b will make level go down ( by 1 ) ( min 0 )
///     - n will make level go up ( by 1 ) ( fallback if level doesn't exist )
///
/// ## can return
///
/// - PauseLevel
/// - QuitLevel
/// - ToggleMinimap
/// - None
async fn stuff_before_main_game_loop(
    game_state: &mut GameState,
    enemy_list: &mut Vec<Enemy>,
    player: &mut Player,
    camera: &mut Camera,
    map: &mut GameMap,
) -> UiActions {
    // the stuff for cheating
    // TODO remove when done testing and remove before shipping
    cheating_stuff(enemy_list).await;
    if is_key_pressed(KeyCode::L) {
        game_state.reset_level(enemy_list, player, map.player_spawn, camera);
    }
    //
    if is_key_pressed(KeyCode::P) {
        return UiActions::PauseLevel;
    }
    if is_key_pressed(KeyCode::M) {
        return UiActions::QuitLevel;
    }
    if is_key_pressed(KeyCode::Tab) {
        return UiActions::ToggleMinimap;
    }
    // seeing if any map change
    // variable to know if we add or sub the level
    let add = is_key_pressed(KeyCode::N); //TODO remove when game is done
    let sub = is_key_pressed(KeyCode::B); //TODO remove when game is done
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
        game_state.reset_level(enemy_list, player, map.player_spawn, camera);
    }
    UiActions::None
}
/// in order to change the level,
/// change the level before calling this function.
///
/// exemple:
///
/// ```
/// game_state.level += 1;
/// change_level(...);
/// ```
///
/// ( this will change the level to the next one )
fn change_level(
    game_state: &mut GameState,
    map: &mut GameMap,
    enemy_list: &mut Vec<Enemy>,
    player: &mut Player,
    camera: &mut Camera,
) {
    let map_file = MapFile::new(game_state.level);
    *map = GameMap::new(map_file);
    game_state.reset_level(enemy_list, player, map.player_spawn, camera);
}
/// function to separate the enemies in case they are overlapping
fn separate_enemies(enemy_list: &mut [Enemy], map: &GameMap) {
    for i in 0..enemy_list.len() {
        for j in (i + 1)..enemy_list.len() {
            // useful variables
            let pos_a = enemy_list[i].pos;
            let pos_b = enemy_list[j].pos;
            let min_distance = enemy_list[i].radius() + enemy_list[j].radius();

            // now the difference
            let diff = pos_a - pos_b;
            let current_dist = diff.length();
            if current_dist >= min_distance {
                // if they are enough far appart, no need to do anything
                continue;
            }

            // each only go half the overlap
            let half_overlap = (min_distance - current_dist) / 2.0;
            // in case they are on same position
            let push_direction = if current_dist < 0.000001 {
                vec2(1.0, 0.0)
            } else {
                diff / current_dist
            };
            let push_amount = push_direction * half_overlap;

            // now we try to push for both enemies
            enemy_list[i].try_push(push_amount, map);
            enemy_list[j].try_push(-push_amount, map);
        }
    }
}

/// config for the game window
///
/// ## note
///
/// if the width or height is changed, see
///
/// player.rs -> input_good_looking_direction(...) and modify the base width.
fn window_configuration() -> Conf {
    Conf {
        window_title: "Lumen".to_owned(),
        window_width: 800,
        window_height: 480,
        ..Default::default()
    }
}
