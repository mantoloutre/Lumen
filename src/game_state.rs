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
    pub(crate) fn draw_main_menu(&self) {
        let screen_w = screen_width();
        let screen_h = screen_height();
        draw_rectangle(0.0, 0.0, screen_w, screen_h, DARKGRAY);
        draw_rectangle(20.0, 20.0, 100.0, 50.0, GRAY)
    }
}
