use macroquad::prelude::*;

pub struct Player {
    /// position on the grid, not in pixels
    pos: Vec2,
    /// direction the player is facing
    dir: Vec2,
    //lamp: f32, // for the health // TODO
    //lumens: f32 // for economy //TODO
}
impl Player {
    pub(crate) const PLAYER_SIZE: f32 = 24.0;
    pub(crate) const PLAYER_SPEED: f32 = 350.0;
    pub fn new(pos: Vec2, dir: Vec2) -> Self {
        Player { pos, dir }
    }
    fn input_direction() -> Vec2 {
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
    pub fn update(&mut self, delta_time: f32) {
        let direction: Vec2 = Self::input_direction();
        let move_direction = if direction.length() > 0.0 {
            direction.normalize()
        } else {
            Vec2::ZERO
        };
        self.pos += move_direction * Self::PLAYER_SPEED * delta_time;
        //clamping to screen
        self.pos.x = self.pos.x.clamp(0.0, screen_width() - Self::PLAYER_SIZE);
        self.pos.y = self.pos.y.clamp(0.0, screen_height() - Self::PLAYER_SIZE);
    }
    pub fn camera_direction(&self) {
        //TODO
    }
    pub fn draw(&self, cell_size: &Vec2) {
        let screen_x = self.pos.x * cell_size.x;
        let screen_y = self.pos.y * cell_size.y;
        draw_rectangle(
            screen_x,
            screen_y,
            Self::PLAYER_SIZE,
            Self::PLAYER_SIZE,
            BLUE,
        )
    }
}
