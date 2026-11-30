use macroquad::prelude::*;
pub struct Player {
    position: Vec2,
}
impl Player {
    const PLAYER_SIZE: f32 = 32.0;
    const PLAYER_SPEED: f32 = 350.0;
    ///function to create a new player
    pub fn new() -> Self {
        Player {
            position: Vec2::new(screen_width() * 0.5, screen_height() * 0.5),
        }
    }
    ///function to handle the input direction (wasd or arrows)
    pub fn handle_input_direction() -> Vec2 {
        let mut direction: Vec2 = Vec2::ZERO;
        let speed_multiplier: f32 = 1.0;
        //going up ( either W or Up )
        if is_key_down(KeyCode::W) ||
            is_key_down(KeyCode::Up){
            //removing to get closer to the top
            direction.y -= 1.0 * speed_multiplier;
        }
        //doing down (either S or Down)
        if is_key_down(KeyCode::S) ||
            is_key_down(KeyCode::Down){
            //adding to get closer to the bottom
            direction.y += 1.0 * speed_multiplier;
        }
        //going left ( either A or Left )
        if is_key_down(KeyCode::A) ||
            is_key_down(KeyCode::Left){
            //removing to get closer to left side
            direction.x -= 1.0 * speed_multiplier;
        }
        //going right ( either D or Right )
        if is_key_down(KeyCode::D) ||
            is_key_down(KeyCode::Right){
            //adding to get closer to the right side
            direction.x += 1.0 * speed_multiplier;
        }
        direction
    }
    ///function to update the position of the player
    pub fn update_position(&mut self, delta_time: f32){
        let direction: Vec2 = Self::handle_input_direction();
        //i'll normalize the movement so diagonal ain't faster
        let move_direction = if direction.length() > 0.0 {
            direction.normalize()
        } else {
            Vec2::ZERO
        };
        //updating position
        self.position += move_direction * Self::PLAYER_SPEED * delta_time;
        //clamp to screen so no more getting out
        self.position.x = self.position.x.clamp(0.0, screen_width() - Self::PLAYER_SIZE);
        self.position.y = self.position.y.clamp(0.0, screen_height() - Self::PLAYER_SIZE);
    }
    ///function to draw the rectangle on the screen
    pub fn draw(&self){
        draw_rectangle(self.position.x, self.position.y, Self::PLAYER_SIZE, Self::PLAYER_SIZE, WHITE);
    }
}
