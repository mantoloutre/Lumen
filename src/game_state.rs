use crate::enemy::Enemy;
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
    pub(crate) fn reset_gameplay(enemy_list: &mut Vec<Enemy>, player: &mut Player) {}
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
