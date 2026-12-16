use crate::enemy::{Enemy, EnemyType};
use crate::player;
use crate::player::Player;
use macroquad::prelude::*;

pub(crate) struct GameState {
    pub(crate) minimap_open: bool,
    pub(crate) main_menu_open: bool,
    pub(crate) player_dead: bool,
}
impl GameState {
    /// creating a new "GameState"
    pub(crate) fn new() -> Self {
        GameState {
            minimap_open: false,
            main_menu_open: true,
            player_dead: false,
        }
    }
    const ENEMY_SPAWN_1: Vec2 = Vec2::new(18.0, 16.0);
    const ENEMY_SPAWN_2: Vec2 = Vec2::new(20.0, 18.0);
    const ENEMY_LOOKING_DIR: Vec2 = Vec2::new(1.0, 0.0);
    const FIRST_PLAYER_SPAWN_POINT: Vec2 = Vec2::new(2.5, 3.5);
    const ORIGINAL_MAP_WIDTH: usize = 24;
    const ORIGINAL_MAP_HEIGHT: usize = 20;
    const ORIGINAL_PLAYER_LOOKING_DIR: Vec2 = Vec2::new(1.0, 0.0);
    pub(crate) fn reset_gameplay(
        &mut self,
        enemy_list: &mut Vec<Enemy>,
        player: &mut Player,
        camera: &mut player::camera::Camera,
    ) {
        // TODO function to reset the gameplay
        // first make the player not dead anymore
        self.player_dead = false;
        // second close the minimap if it was open
        self.minimap_open = false;
        // third open the start menu
        self.main_menu_open = true;
        // reset player stats
        player.pos = Self::FIRST_PLAYER_SPAWN_POINT;
        player.angle = 1.0;
        // reset camera stats
        camera.follow(player);
        player.hp = player.max_hp;
        // see if the enemy list is empty
        if enemy_list.is_empty() {
            let enemy_1 = Enemy::new(
                Self::ENEMY_SPAWN_1,
                Self::ENEMY_LOOKING_DIR,
                EnemyType::Lurker { frozen_timer: 0.0 },
            );
            let enemy_2 = Enemy::new(
                Self::ENEMY_SPAWN_1,
                Self::ENEMY_LOOKING_DIR,
                EnemyType::Lurker { frozen_timer: 0.0 },
            );
            enemy_list.push(enemy_1);
            enemy_list.push(enemy_2);
        }
        // reset enemy stats
        for x in 0..enemy_list.len() {
            // the hp
            enemy_list[x].hp = enemy_list[x].stats.max_hp;
            // the position
            enemy_list[x].pos = Self::ENEMY_SPAWN_1;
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
    ///
    ///
    pub(crate) fn draw_main_menu(&self) {
        let screen_w = screen_width();
        let screen_h = screen_height();
        // the background
        {
            clear_background(DARKGRAY);
        }
        // the player button
        {
            let text = "start ( press m for now )";
            let font_size = 24.0;
            // we measure the text first ( cuz i want that if i change the text,
            // the button width will adapt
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
    }
}
