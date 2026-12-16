use crate::enemy::{Enemy, EnemyType};
use crate::map::GameMap;
use crate::player::Player;
use crate::scale;

impl Enemy {
    /// function to update the lurker
    pub(crate) fn update_lurker(&mut self, delta_time: f32, player: &Player, map: &GameMap) {
        // distance from player to enemy
        let dist_vec = self.pos - player.pos;
        // see if we need to freeze the enemy
        // we freeze if the enemy is inside the lamp radius.
        if dist_vec.length_squared() < player.lamp_radius.powi(2) {
            self.freeze();
        }
        // checking if the enemy is outside the player lamp radius
        if self.is_frozen() {
            // moving if its not freezed
            self.follow_player(map, player.pos);
        } else {
        }
    }
    /// function to know if the lurker is frozen or not
    pub(crate) fn is_frozen(&self) -> bool {
        match self.kind {
            EnemyType::Lurker { frozen } => frozen,
            // still needs to handle other type since we need to handle if somehow the type is wrong
            _ => false,
        }
    }
    /// function to set the freeze tag in the lurker
    fn freeze(&mut self) {
        // we will try to match and if it works we run it
        // &mut self.kind gives a mutable ref to the variant so now frozen is a mut bool reference
        if let EnemyType::Lurker { frozen } = &mut self.kind {
            // so we deference to assign
            *frozen = true;
        }
    }
}
