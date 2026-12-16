//! the camera is the 3d view for the player.
//!
//! Its job is to hold information only meant for the graphic view.
//!
//! The rest of the information for the actual data, should be in the player/mod.rs file

use super::Player;
use crate::GameMap;
use crate::ray::cast_ray;
use macroquad::prelude::*;

pub(crate) struct Camera {
    /// the position of the Camera
    pub(crate) pos: Vec2,
    /// the direction the Camera is facing
    pub(crate) dir: Vec2,
    /// the plane ( cuz ofc we're flying a plane )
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
    ///
    /// this doesn't check if the enemy is behind a wall, if you need to check that, see
    pub(crate) fn get_enemy_onscreen(&self, enemy_pos: &Vec2) -> Option<Vec2> {
        // the relative position from camera(player) to the enemy
        let rel_pos = *enemy_pos - self.pos;
        // how far from the front
        let depth = rel_pos.x * self.dir.x + rel_pos.y * self.dir.y;
        // 90 degrees rotation
        let p = vec2(-self.dir.y, self.dir.x);
        let side = rel_pos.x * p.x + rel_pos.y * p.y;
        let half_fov_tan = self.plane.length();
        if (depth <= 0.0) || side.abs() > depth * half_fov_tan {
            // that mean the enemy is behind the player, so no drawing
            return None;
        }
        Some(vec2(depth, side))
    }
    /// by casting a ray from the camera toward the enemy position, this function returns true
    /// if a ray can be casted directly from the camera to the enemy.
    ///
    /// # important
    ///
    /// it doesn't check if the enemy is infront!!!
    ///
    /// for this, go with camera.get_enemy_onscreen which returns some or none
    pub(crate) fn no_wall_between(&self, enemy_pos: &Vec2, map: &GameMap) -> bool {
        // the dir & dist to the enemy
        let (dir, enemy_dist) = self.get_to_enemy(enemy_pos);
        // casting a ray toward the enemy
        let ray = cast_ray(self.pos, dir, map);
        // it can see if
        // 1: no hit ( prob never )
        // 2: first wall hit is farther than enemy ( so through it )
        !ray.hit || ray.distance > enemy_dist
    }
    /// function that returns two useful things :
    ///
    /// 1. the direction from the camera to the enemy ( Vec2 )
    /// 2. the distance from the camera to the enemy ( f32 )
    fn get_to_enemy(&self, enemy_pos: &Vec2) -> (Vec2, f32) {
        // the vector from the camera to the enemy, and it's true length
        let to_enemy = *enemy_pos - self.pos;
        let enemy_dist = to_enemy.length();
        //the direction of the vector
        (to_enemy.normalize_or_zero(), enemy_dist)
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
    /// testing the function no_wall_between to make sure it works well
    fn seeing_enemy() {
        let m = map();
        let p = player();
        let c = camera(&p);
        let close_enemy_pos = Vec2::new(5.0, 3.5);
        // the player is not supposed to see the enemy in the beginning
        assert!(!c.no_wall_between(&ENEMY_STARTING_POINT, &m));
        // can the player see the enemy in the same room
        assert!(c.no_wall_between(&close_enemy_pos, &m));
    }
}
