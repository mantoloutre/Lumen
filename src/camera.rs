use crate::Player;
use crate::ray::cast_ray;
use crate::{GameMap, scale};
use macroquad::prelude::*;

pub(crate) struct Camera {
    /// the position of the Camera
    pub(crate) pos: Vec2,
    /// the direction the Camera is facing
    pub(crate) dir: Vec2,
    /// the plane ( cuz ofc we flying a plane )
    pub(crate) plane: Vec2,
}
impl Camera {
    pub(crate) fn new() -> Self {
        let empty_vec = Vec2::new(0.0, 0.0);
        Camera {
            pos: empty_vec,
            dir: empty_vec,
            plane: empty_vec,
        }
    }
    /// Update the camera to match the player at every single frame
    ///
    /// It gives a field of view of 66 degrees
    pub(crate) fn follow(&mut self, player: &Player) {
        // camera is where the player is ( ofc )
        self.pos = player.pos;
        // aiming for there the player is looking
        self.dir = player.dir;
        //camera plan rotated 90 degrees and scaled by tan (FOV/2)
        // 0.66 is around tan(33 degrees) so 66 degrees FOV
        self.plane = Vec2::new(-player.dir.y, player.dir.x) * 0.66;
    }
    /// the direction of ray for a single vertical column on screen
    ///
    /// x goes from 0 ( left edge ) to screen_width() ( right edge )
    pub(crate) fn ray_dir_for_column(&self, x: f32) -> Vec2 {
        // cam: -1.0 at left edge, 0.0 at middle, +1.0 right side
        let camera_x = 2.0 * (x / screen_width()) - 1.0;
        //the ray: a bit of forward and a bit of sideways
        //more sideways at edge of screen
        self.dir + self.plane * camera_x
    }
    /// get the position of the enemy on the screen
    pub(crate) fn get_enemy_onscreen(&self, enemy_pos: &Vec2) -> Vec2 {
        // the relative position from camera(player) to the enemy
        let rel_pos = *enemy_pos - self.pos;
        // how far from the front
        let depth = rel_pos.x * self.dir.x + rel_pos.y * self.dir.y;
        // 90 degre rotation
        let p = vec2(-self.dir.y, self.dir.x);
        let side = rel_pos.x * p.x + rel_pos.y * p.y;
        if depth <= 0.0 {
            // that mean the enemy is behind the player, so no drawing
            return Vec2::ZERO;
        }
        vec2(depth, side)
    }
    /// by casting a ray from the camera toward the enemy position, this function returns true
    /// if the ray did hit the enemy or false if the ray hit a wall before seeing the enemy
    ///
    /// # returns
    ///
    /// 1. can the camera see the enemy
    /// 2. the direction from camera to enemy
    /// 3. the distance from camera to enemy
    pub(crate) fn can_see_enemy(&self, enemy_pos: &Vec2, map: &GameMap) -> (bool, Vec2) {
        // the dir & dist to the enemy
        let (dir, enemy_dist) = self.get_to_enemy(enemy_pos, map);
        // casting a ray toward the enemy
        let ray = cast_ray(self.pos, dir, map);
        // it can see if
        // 1: no hit ( prob never )
        // 2: first wall hit is farther than enemy ( so through it )
        (!ray.hit || ray.distance > enemy_dist, dir)
    }
    /// function that returns two useful things :
    ///
    /// 1. the direction from the camera to the enemy ( Vec2 )
    /// 2. the distance from the camera to the enemy ( f32 )
    fn get_to_enemy(&self, enemy_pos: &Vec2, map: &GameMap) -> (Vec2, f32) {
        // the vector from the camera to the enemy, and it's true length
        let to_enemy = *enemy_pos - self.pos;
        let enemy_dist = to_enemy.length();
        //the direction of the vector
        (to_enemy.normalize_or_zero(), enemy_dist)
    }
    /// handles the shooting
    pub(crate) fn handle_shooting(&self, nbs: &mut i32, map: &GameMap, enemy: &mut crate::Enemy) {
        //TODO do a timer to limit fire rate

        // if isn't holding left mouse button, then isn't shooting
        if !is_mouse_button_down(MouseButton::Left) {
            return;
        }
        let (can_see, dir) = self.can_see_enemy(&enemy.pos, map);
        // we dont do nothing if the player cant see the enemy
        // TODO later on, maybe still do like a visual change that the player shot?
        if !can_see {
            return;
        }
        // can the camera see the enemy
        let shot = enemy.try_receive_shot(self.pos, self.dir, dir, map);
        if shot {
            // we add one to shot counter
            *nbs += 1;
            // we print it
            println!("shot number : {}", nbs);
            // print the health too
            println!("enemy health : {}", enemy.hp);
        }
    }
}
#[cfg(test)]
mod test {
    use super::*;
    use crate::ENEMY_STARTING_POINT;
    use crate::test::map;

    /// utility function to get a camera already defined
    fn camera(player: &Player) -> Camera {
        let mut camera = Camera::new();
        camera.follow(&player);
        camera
    }
    /// utility function to get a player
    fn player() -> Player {
        Player::new(
            crate::PLAYER_STARTING_POINT,
            crate::PLAYER_STARTING_LOOKING_DIRECTION,
        )
    }
    #[test]
    /// testing the function can_see_enemy to make sure it works well
    fn seeing_enemy() {
        let m = map();
        let p = player();
        let c = camera(&p);
        let close_enemy_pos = Vec2::new(5.0, 3.5);
        // the player is not supposed to see the enemy in the begining
        assert!(!c.can_see_enemy(&ENEMY_STARTING_POINT, &m).0);
        // can the player see the enemy in the same room
        assert!(c.can_see_enemy(&close_enemy_pos, &m).0);
    }
}
