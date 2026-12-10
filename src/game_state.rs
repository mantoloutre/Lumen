use macroquad::prelude::*;
pub(crate) struct GameState {
    main_menu_open: bool,
}
impl GameState {
    /// creating a new "GameState"
    pub(crate) fn new() -> Self {
        GameState {
            main_menu_open: true,
        }
    }
    /// opening or closing the menu depending on
    /// if it's already open or not
    pub(crate) fn open_or_close_main_menu(&mut self) {
        self.main_menu_open = !self.main_menu_open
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
            // the button width in pixels
            let button_width = 100.0;
            let button_height = 50.0;
            let pos: Vec2 = vec2(
                (screen_w - button_width) / 2.0,
                (screen_h - button_height) / 2.0,
            );
            draw_rectangle(pos.x, pos.y, button_width, button_height, BLACK);
            draw_text(
                "start ( m )",
                pos.x + (button_width * 0.25),
                screen_h / 2.0,
                24.0,
                RED,
            );
        }
    }
}
