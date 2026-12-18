//! this file containing function to draw stuff for the player

use crate::map::GameMap;
use crate::player::Player;
use macroquad::color::{BLUE, RED};
use macroquad::input::{MouseButton, is_mouse_button_down};
use macroquad::prelude::{draw_circle, draw_line, draw_rectangle, screen_height, screen_width};

impl Player {
    ///function to draw the player & where he's looking
    ///
    /// if player is clicking mouse button right,
    /// will call draw_direction_arrow() to get
    /// the red line
    pub(crate) fn draw(&self, map: &GameMap) {
        self.draw_player(map);
        if is_mouse_button_down(MouseButton::Right) {
            self.draw_direction_arrow(map);
        }
    }
    ///function to draw the player
    fn draw_player(&self, map: &GameMap) {
        let s = map.scale();
        let offset = map.offset();
        let screen = self.pos * s + offset;
        draw_circle(screen.x, screen.y, self.radius * s, BLUE);
    }
    ///function to draw the red line of where the
    /// player is facing
    fn draw_direction_arrow(&self, map: &GameMap) {
        const ARROW_LENGTH_CELLS: f32 = 1.5;
        let s = map.scale();
        let off = map.offset();
        //the start of the arrow
        let start = self.pos * s + off;
        //the end of the arrow
        let tip_world = self.pos + self.dir * ARROW_LENGTH_CELLS;
        let tip = tip_world * s + off;
        //where the mouse actually is
        //drawing the line
        draw_line(start.x, start.y, tip.x, tip.y, 2.0, RED);
    }
}
