use crate::GameMap;
use crate::Player;
use macroquad::prelude::*;
pub struct Camera {
    pos: Vec2,
    dir: Vec2,
    plane: Vec2,
}
impl Camera {
    pub fn new() -> Self {
        let empty_vec = Vec2::new(0.0, 0.0);
        Camera {
            pos: empty_vec,
            dir: empty_vec,
            plane: empty_vec,
        }
    }
    pub fn follow(&mut self, player: &Player, map: &GameMap) {
        // camera is where the player is ( ofc )
        self.pos = player.pos;
        // aiming for there the player is looking
        self.dir = player.dir;
        //camera plan rotated 90 degrees and scaled by tan (FOV/2)
        // 0.66 is around tan(33 degrees) so 66 degres FOV
        self.plane = Vec2::new(-player.dir.x, player.dir.y) * 0.66;
    }
}
