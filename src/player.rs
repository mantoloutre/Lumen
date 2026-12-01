use crate::map::{GameMap, cell_size};
use macroquad::prelude::*;
pub struct Player {
    ///size of the player ( not const )
    size: Vec2,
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
            size: Self::get_player_size(),
            pos,
            dir,
        }
    }
    ///function to get the player size depending
    /// on how big a cell is
    pub fn get_player_size() -> Vec2 {
        let width: f32 = cell_size().x / 0.6;
        let height: f32 = cell_size().y / 0.6;
        Vec2::new(width, height)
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
    ///todo change this cuz its not good
    fn input_looking_direction_v2(&self) -> Vec2 {
        let mut dir: Vec2 = Vec2::ZERO;
        let cs: Vec2 = cell_size();
        let mouse_x: f32 = self.pos.x * cs.x;
        let mouse_y: f32 = self.pos.y * cs.y;
        Vec2::new(mouse_x, mouse_y)
    }
    ///function to get the direction the mouse is
    pub fn input_looking_direction() -> Vec2 {
        let mut dir: Vec2 = Vec2::ZERO;
        let (mouse_pos_x, mouse_pos_y): (f32, f32) = mouse_position();
        Vec2::new(mouse_pos_x, mouse_pos_y)
    }
    ///update the player
    pub fn update(&mut self, delta_time: f32, map: &GameMap) {
        let moving_direction: Vec2 = Self::input_moving_direction();
        //modify where he's looking at
        self.dir = Self::input_looking_direction();
        let move_direction = if moving_direction.length() > 0.0 {
            moving_direction.normalize()
        } else {
            Vec2::ZERO
        };
        //TODO put the try_moving
        self.pos += move_direction * Self::PLAYER_SPEED * delta_time;
        //clamping to screen
        self.pos.x = self.pos.x.clamp(0.0, screen_width() - self.size.x);
        self.pos.y = self.pos.y.clamp(0.0, screen_height() - self.size.y);
    }
    pub fn camera_direction(&self) {
        //TODO
    }
    ///function to draw the player & where he looking
    pub fn draw(&self) {
        self.draw_player();
        if is_mouse_button_down(MouseButton::Right) {
            self.draw_direction_arrow_testing();
        }
    }
    fn try_moving(&mut self, map: &GameMap) {
        let tile_x = (self.pos.x / cell_size().x) as usize;
        let tile_y = (self.pos.y / cell_size().y) as usize;
        if map.is_wall(tile_x, tile_y) {}
    }
    ///function to draw the player
    fn draw_player(&self) {
        let cs = cell_size();
        let screen_x = self.pos.x * cs.x;
        let screen_y = self.pos.y * cs.y;
        draw_circle(screen_x, screen_y, Self::PLAYER_SIZE / 2.0, BLUE)
    }
    fn draw_direction_arrow(&self) {
        const ARROW_LENGTH_CELLS: f32 = 1.5;
        let cs: Vec2 = cell_size();
        //the start of the arrow
        let start_x: f32 = self.pos.x * cs.x;
        let start_y: f32 = self.pos.y * cs.y;
        //the end of the arrow
        let tip_x: f32 = (self.pos.x + self.dir.x * ARROW_LENGTH_CELLS) * cs.x;
        let tip_y: f32 = (self.pos.y + self.dir.y * ARROW_LENGTH_CELLS) * cs.y;
        //where the mouse actually is
        //drawing the line
        draw_line(start_x, start_y, tip_x, tip_y, 2.0, RED);
    }
    ///this is for testing purpose only
    /// todo remove this when done
    fn draw_direction_arrow_testing(&self) {
        let cs = cell_size();
        let start_x: f32 = self.pos.x * cs.x;
        let start_y: f32 = self.pos.y * cs.y;
        draw_line(start_x, start_y, self.dir.x, self.dir.y, 2.0, RED);
        /* TODO maybe to this? its the triangle for the view of the player
        //todo or make it a circle cuz its a lamp
        draw_triangle(
            Vec2::new(start_x, start_y),
            Vec2::new(200.0, 200.0),
            Vec2::new(800.0, 300.0),
            BLUE,
        )
         */
    }
    fn draw_triangle_view(&self) {
        const LENGTH_IN_CELL: f32 = 1.5;
        let cs: Vec2 = cell_size();
        let player_x: f32 = self.pos.x * cs.x;
        let player_y: f32 = self.pos.y * cs.y;
    }
}
