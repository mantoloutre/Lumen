use crate::enemy::Enemy;
use crate::map::GameMap;
use crate::player::Player;
use crate::{player, scale};

impl Enemy {
    pub(super) const LIGHT_THIEF_ATTACK_COOLDOWN: f32 = 1.0;
    fn update_light_thief(
        &mut self,
        delta_time: f32,
        player: &Player,
        map: &GameMap,
        camera: &player::camera::Camera,
    ) {
        //TODO
    }
}
