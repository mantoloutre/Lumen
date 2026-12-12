//! this file containing function to draw stuff for the player

use macroquad::color::{BLUE, RED};
use macroquad::input::{is_mouse_button_down, MouseButton};
use macroquad::prelude::{draw_circle, draw_line, draw_rectangle, screen_height, screen_width};
use crate::player::Player;
use crate::{offset, scale};

impl Player {
    
    ///function to draw the player & where he's looking
    ///
    /// if player is clicking mouse button right,
    /// will call draw_direction_arrow() to get
    /// the red line
    pub(crate) fn draw(&self) {
        self.draw_player();
        if is_mouse_button_down(MouseButton::Right) {
            self.draw_direction_arrow();
        }
    }
    ///function to draw the player
    fn draw_player(&self) {
        let s = scale();
        let offset = offset();
        let screen = self.pos * s + offset;
        draw_circle(screen.x, screen.y, self.radius * s, BLUE);
    }
    ///function to draw the red line of where the
    /// player is facing
    fn draw_direction_arrow(&self) {
        const ARROW_LENGTH_CELLS: f32 = 1.5;
        let s = scale();
        let off = offset();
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