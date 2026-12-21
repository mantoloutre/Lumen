use crate::enemy::{Enemy, EnemyType};
use crate::map::MapFile;
use crate::player::Player;
use crate::{player, rng};
use macroquad::prelude::*;

pub(crate) struct GameState {
    pub(crate) minimap_open: bool,
    pub(crate) main_menu_open: bool,
    pub(crate) player_dead: bool,
    pub(crate) level: usize,
}
impl GameState {
    /// creating a new_default "GameState"
    pub(crate) fn new() -> Self {
        GameState {
            minimap_open: false,
            main_menu_open: true,
            player_dead: false,
            level: 1,
        }
    }
    /// function to reset the gameplayer of the current level
    pub(crate) fn reset_gameplay(
        &mut self,
        enemy_list: &mut Vec<Enemy>,
        player: &mut Player,
        player_pos: Vec2,
        camera: &mut player::camera::Camera,
    ) {
        // first we clear any enemies
        enemy_list.clear();
        // close minimap, open main menu, set player alive
        self.player_dead = false;
        self.minimap_open = false;
        self.main_menu_open = true;
        // initialize the game
        self.initialize_game(self.level, enemy_list);

        // reset player stats
        player.pos = player_pos;
        player.angle = 1.0;
        player.lamp_radius = player.max_lamp_radius;
        // reset camera stats
        camera.follow(player);
        player.hp = player.max_hp;
        // empty the list of enemy
    }
    /// function to initialize the game
    ///
    /// It's main purpose it to initialize the ennemies
    pub(crate) fn initialize_game(&mut self, level: usize, enemy_list: &mut Vec<Enemy>) {
        let level_data = MapFile::new(level);
        {
            // random ahh number :D TODO make this more random? ( without a seed )
            let mut rng = rng::Rng::new(8592837572);
            // for each crawler we put them in the list
            for _ in 0..level_data.enemy_counts.crawler {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::Crawler,
                ));
            }
            // for each lurker we put them in the list
            for _ in 0..level_data.enemy_counts.lurker {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::Lurker { frozen: false },
                ));
            }
            // for each moth we put them in the list
            for _ in 0..level_data.enemy_counts.moth {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::Moth,
                ));
            }
            // for each light thief we put them in the list
            for _ in 0..level_data.enemy_counts.light_thief {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::LightThief,
                ))
            }
        }
    }
    /// opening or closing the menu depending on
    /// if it's already open or not
    pub(crate) fn open_or_close_main_menu(&mut self) {
        self.main_menu_open = !self.main_menu_open
    }
    /// opening or closing the minimap depending on
    /// if it's already open or not
    pub(crate) fn toggle_minimap(&mut self) {
        self.minimap_open = !self.minimap_open;
    }
    /// function to know if the main menu is open or not
    pub(crate) fn main_menu_open(&self) -> bool {
        self.main_menu_open
    }
    /// function to draw the main menu
    pub(crate) fn draw_main_menu(&self) {
        let screen_w = screen_width();
        let screen_h = screen_height();
        // the background
        clear_background(DARKGRAY);

        // the player button
        let text = "start ( press m for now )";
        let font_size = 24.0;

        // we measure the text first ( cuz I want that if I change the text,
        // the button width will adapt )
        let dimensions = measure_text(text, None, font_size as u16, 1.0);

        // now making button
        let padding = 20.0;
        let button_width = dimensions.width + padding * 2.0;
        let button_height = dimensions.height + padding * 2.0;
        // now we center the button
        let pos = vec2(
            (screen_w - button_width) / 2.0,
            (screen_h - button_height) / 2.0,
        );
        // and then we draw it
        draw_rectangle(pos.x, pos.y, button_width, button_height, BLACK);
        // now we draw the text
        let text_x = pos.x + padding;
        let text_y = pos.y + button_height / 2.0 + dimensions.offset_y / 2.0;
        draw_text(text, text_x, text_y, font_size, RED);
    }
    pub(crate) fn render_death_screen(game_state: &mut GameState) {
        let screen_w = screen_width();
        let screen_h = screen_height();
        // the background
        clear_background(DARKGRAY);
        // the death text

        // again going to make it in the center of the screen
        {
            let text = "You blind now.. and dead..";
            let font_size = 20.0;
            let dimensions = measure_text(text, None, font_size as u16, 1.0);
            let padding = 15.0;
            let dialog_width = dimensions.width + padding * 2.0;
            let dialog_height = dimensions.height + padding * 2.0;

            // center it ( again )
            let pos = vec2(
                (screen_w - dialog_width) / 2.0,
                (screen_h - dialog_height) / 2.0,
            );

            // now we draw
            let text_x = pos.x + padding;
            let text_y = pos.y + dialog_height / 2.0 + dimensions.offset_y / 2.0;
            draw_text(text, text_x, text_y, font_size, RED);
        }
    }
}
