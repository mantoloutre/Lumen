use crate::enemy::Enemy;
use crate::map::GameMap;
use crate::player::Player;

impl Enemy {
    pub(super) fn update_moth(
        &mut self,
        delta_time: f32,
        player: &Player,
        map: &GameMap,
        can_see_enemy: &bool,
        paths: &[Vec<u32>],
    ) {
        // distance from player to enemy
        let dist_vec = self.pos - player.pos;
        // if the player can see the enemy, only then, does it move
        if (dist_vec.length_squared() < player.lamp.radius.powi(2)) && *can_see_enemy {
            self.update_position(delta_time, map, player, paths);
        }
    }
}
