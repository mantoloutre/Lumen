use crate::enemy::Enemy;
use crate::map::GameMap;
use crate::player::Player;
use crate::scale;

impl Enemy {
    /// function to update the lurker
    pub(crate) fn update_lurker(&mut self, delta_time: f32, player: &Player, map: &GameMap) {
        // distance from player to enemy
        let v = self.pos - player.pos;
        let dist = v.length();
        if dist < player.lamp_radius * scale() {
            println!("far enough");
        }
        self.follow_player(map, player.pos);
        // going forward toward the player
    }
}
