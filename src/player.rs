use crate::map::GameMap;
use crate::{offset, scale};
use macroquad::prelude::*;
pub struct Player {
    ///size of the player ( not const ) ( in cell size )
    radius: f32,
    /// position on the grid, not in pixels
    pos: Vec2,
    /// direction the player is facing
    dir: Vec2,
    //lamp: f32, // for the health // TODO
    //lumens: f32 // for economy //TODO
}
impl Player {
    pub(crate) const PLAYER_SPEED: f32 = 4.0;
    pub fn new(pos: Vec2, dir: Vec2) -> Self {
        Player {
            radius: 0.4,
            pos,
            dir,
        }
    }
    ///function to handle the input for moving and looking
    fn input_moving_direction() -> Vec2 {
        let mut dir: Vec2 = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }
        dir
    }
    ///function to get the direction the mouse is
    pub fn input_looking_direction(&self) -> Vec2 {
        //mouse in screen pixel
        let (mx, my) = mouse_position();
        let mouse_screen = vec2(mx, my);
        //pixel to screen cells
        let mouse_world = (mouse_screen - offset()) / scale();
        //direction of the player to the mouse and normalized
        (mouse_world - self.pos).normalize_or_zero()
    }
    ///update the player
    pub fn update(&mut self, delta_time: f32, map: &GameMap) {
        let moving_direction: Vec2 = Self::input_moving_direction();
        //modify where he's looking at
        self.dir = self.input_looking_direction();
        let move_direction = moving_direction.normalize_or_zero();
        //TODO put the try_moving
        let wanted_position = self.pos + move_direction * Self::PLAYER_SPEED * delta_time;
        self.try_moving(map, wanted_position)
    }
    ///function to draw the player & where he looking
    pub fn draw(&self) {
        self.draw_player();
        if is_mouse_button_down(MouseButton::Right) {
            self.draw_direction_arrow();
        }
    }
    fn try_moving(&mut self, map: &GameMap, wp: Vec2) {
        if !self.collide_at(map, wp) {
            self.pos = wp;
        }
    }
    fn collide_at(&self, map: &GameMap, position: Vec2) -> bool {
        let rad = self.radius;
        for (offx, offy) in [(rad, rad), (-rad, rad), (rad, -rad), (-rad, -rad)] {
            if map.is_wall_at(position.x + offx, position.y + offy) {
                return true;
            }
        }
        false
    }
    ///function to draw the player
    fn draw_player(&self) {
        let s = scale();
        let offset = offset();
        let screen = self.pos * s + offset;
        draw_circle(screen.x, screen.y, self.radius * s, BLUE)
    }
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
    pub fn ray_testing(&self, map: &GameMap) {
        let s: f32 = scale();
        let off: Vec2 = offset();
        //the start ( the player )
        let start: Vec2 = self.pos * s + off;
        //the end of the arrow
        let mut tip_world: Vec2 = self.pos + self.dir;
        let mut i: f32 = 1.0;
        while !GameMap::is_wall_at(map, tip_world.x, tip_world.y) {
            tip_world = self.pos + (self.dir * i);
            i += 0.05; //TODO maybe make this 0.1 instead?
        }
        let tip = tip_world * s + off;

        //drawing the line
        draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
    }
    fn draw_triangle_view(&self) {
        const LENGTH_IN_CELL: f32 = 1.5;
        let s = crate::scale();
    }
}
