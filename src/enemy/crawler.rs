use crate::enemy::Enemy;
use crate::map::GameMap;
use crate::player::Player;

impl Enemy {
    pub(super) fn update_crawler(
        &mut self,
        delta_time: f32,
        player: &Player,
        map: &GameMap,
        paths: &[Vec<u32>],
    ) {
        self.update_position(delta_time, map, player, paths);
    }
}
