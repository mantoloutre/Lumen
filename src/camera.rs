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
        //TODO
    }
}
