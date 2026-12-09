use crate::Player;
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
        let side = rel_pos.x * self.plane.x + rel_pos.y * self.plane.y;
        if depth <= 0.0 {
            // that mean the enemy is behind the player, so no drawing
            // TODO make sure this is catched
            return Vec2::ZERO;
        }
        vec2(depth, side)
    }
    pub(crate) fn get_enemy_onscreen_v2(&self, enemy_pos: &Vec2) {
        // the position relative from camera(player) to the enemy
        let rel= *enemy_pos - self.pos;
        // how far
        let depth = rel.x * self.dir.x + rel.y * self.dir.y;
        let side = rel.x * self.plane.x + rel.y * self.plane.y;
    }
}
