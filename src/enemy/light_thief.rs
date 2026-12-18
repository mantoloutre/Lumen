use crate::enemy::Enemy;
use crate::map::GameMap;
use crate::player;
use crate::player::Player;

impl Enemy {
    pub(super) fn update_light_thief(&mut self, delta_time: f32, player: &Player, map: &GameMap) {
        self.update_position(delta_time, map, player);
    }
}
