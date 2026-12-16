use crate::enemy::Enemy;
use crate::map::GameMap;
use crate::player;
use crate::player::Player;

impl Enemy {
    fn update_light_thief(
        &mut self,
        delta_time: f32,
        player: &Player,
        map: &GameMap,
        camera: &player::camera::Camera,
    ) {
        // distance from player to enemy
        let v = self.pos - player.pos;
        let dist = v.length();
        self.follow_player(map, player.pos);
        // going forward toward the player
    }
}
