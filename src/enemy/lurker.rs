use crate::enemy::{Enemy, EnemyType};
use crate::map::GameMap;
use crate::player::Player;

impl Enemy {
    /// function to update the lurker
    pub(super) fn update_lurker(
        &mut self,
        delta_time: f32,
        player: &Player,
        map: &GameMap,
        can_see_enemy: &bool,
        paths: &[Vec<u32>],
    ) {
        // distance from player to enemy
        let dist_vec = self.pos - player.pos;
        // see if we need to freeze the enemy
        // we freeze if the enemy is inside the lamp radius and camera can see enemy
        if (dist_vec.length_squared() < player.lamp_radius.powi(2)) && *can_see_enemy {
            self.freeze();
        } else {
            // if it's all good then we move ( and unfreeze )
            self.unfreeze();
            self.update_position(delta_time, map, player, paths);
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
    /// function to set the freeze tag to true in the lurker
    fn freeze(&mut self) {
        // we will try to match and if it works we run it
        // &mut self.kind gives a mutable ref to the variant so now frozen is a mut bool reference
        if let EnemyType::Lurker { frozen } = &mut self.kind {
            // so we deference to assign
            *frozen = true;
        }
    }
    /// function to set the freeze tag to false in the lurker
    ///
    /// for the inline comments, see the function named "freeze" in lurker.rs
    fn unfreeze(&mut self) {
        if let EnemyType::Lurker { frozen } = &mut self.kind {
            *frozen = false;
        }
    }
}
