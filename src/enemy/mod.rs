use crate::map::GameMap;
use crate::player::Player;
use crate::ray::cast_ray;
use crate::{offset, scale};
use macroquad::prelude::*;

pub(crate) enum EnemyType {
    /// the lurker basically freeze at lights ( im not sure how i wanna do it)
    Lurker,
    /// suicide enemy, get as close as it can do you and explode on u ( idk if i wanna do
    /// explosion )
    Moth,
    /// this one will prob like come to u, steal a lil of ur lumens and light, and
    /// then run, leaving a light trail behind him
    LightThief,
}
pub(crate) struct Enemy {
    ///position in tiles
    pub(crate) pos: Vec2,
    ///direction the enemy is facing
    dir: Vec2,
    ///the radius of the enemy
    radius: f32,
    /// the hp
    pub(crate) hp: u32,
    /// the max hp
    max_hp: u32,
}
impl Enemy {
    pub(crate) const ENEMY_SPEED: f32 = 3.0;
    /// creating a new enemy :D
    pub(crate) fn new(pos: Vec2, dir: Vec2, enemy_type: EnemyType) -> Self {
        /// local function to get the hp according to the enemy type
        fn get_max_hp(enemy_type: EnemyType) -> u32 {
            match enemy_type {
                EnemyType::Lurker => 100,
                EnemyType::Moth => 100,
                EnemyType::LightThief => 100,
            }
        }
        let max_hp = get_max_hp(enemy_type);
        // we create the enemy
        Enemy {
            pos,
            dir,
            radius: 0.4,
            hp: max_hp,
            max_hp,
        }
    }
    /// function to update the enemy
    pub(crate) fn update(&mut self, delta_time: f32, player: &Player, map: &GameMap) {
        /*
        // toward the player position
        let toward_player: Vec2 = vec2(player.pos.x - self.pos.x, player.pos.y - self.pos.y);
        //we need to set the movement toward the player in the .dir of the enemy struct
        se
        lf.get_movement_to_player(toward_player);
         */
        self.follow_player(map, player.pos);
        //now we go foward toward the player
        self.pos = self.pos + self.dir * Self::ENEMY_SPEED * delta_time;
    }
    /// function to take a normal hit
    fn take_normal_hit(&mut self, damage: u32) {
        // removing hp and minimum 0 hp, cant go under
        self.hp = self.hp.saturating_sub(damage);
        if self.hp == 0 {
            //TODO the enemy needs to die
        }
    }
    /// function to see if the hit touch the enemy
    pub(crate) fn try_receive_shot_v1(
        &mut self,
        origin: Vec2,
        dir: Vec2,
        good_dir: Vec2,
        map: &GameMap,
    ) -> bool {
        let shot = cast_ray(origin, dir, map);
        let dist_from_wall = shot.distance;
        let vector_toward_enemy = self.pos - origin;
        // forgot to test the "in front" condition for the shot to register
        let in_front = vector_toward_enemy.x * dir.x + vector_toward_enemy.y * dir.y;
        //return false if its not in fron
        if in_front >= 0.0 {
            return false;
        }
        //calculate the space between center of enemy & shot ( in cells )
        let dist_between = vector_toward_enemy.x * dir.y - vector_toward_enemy.y * dir.x;
        //is the space within the radius of the enemy
        let touched = dist_between <= self.radius;
        let dist_to_enemy = vector_toward_enemy.length();
        if dist_to_enemy < dist_from_wall && touched {
            self.take_normal_hit(10);
            return true;
        }
        false
    }
    pub(crate) fn try_receive_shot(&mut self, origin: Vec2, dir: Vec2, map: &GameMap) -> bool {
        let vector_toward_enemy = self.pos - origin;
        // how far along the shot line the enemy is
        let dist_al_shot = vector_toward_enemy.x * dir.x + vector_toward_enemy.y * dir.y;
        // we return false if ennemy  is behind the player
        if dist_al_shot < 0.0 {
            return false;
        }
        // the gap between the shot line and the enemy center
        let gap = (vector_toward_enemy.x * dir.y - vector_toward_enemy.y * dir.x).abs();
        // if the shot passes next to the enemy then it misses
        if gap > self.radius {
            return false;
        }
        // we need to check where the shot line enter the enemy circle
        let half_chord = (self.radius.powi(2) - gap.powi(2)).sqrt();
        let entry_distance = dist_al_shot - half_chord;
        // we check for walls
        let shot = cast_ray(origin, dir, map);
        // if there is no wall ( unlikely since i usually put walls all around the map )
        // but in case i decide do change that later ill still check for it
        let dist_from_wall = if shot.hit {
            // if hit then its the distance
            shot.distance
        } else {
            // if no hit then to infinity and beyond :D!!!
            f32::INFINITY
        };
        // then we verify that the enemy is infront of the wall
        if entry_distance < dist_from_wall {
            self.take_normal_hit(10);
            return true;
        }
        false
    }
    /// function to use the path finder to get to the player
    fn follow_player(&mut self, map: &GameMap, player_pos: Vec2) {
        // the enemy tile
        let enemy_tile = GameMap::get_tile_with_pos(self.pos);
        let paths = map.path_finder(player_pos);
        // now we need to find best path ( getting ready )
        let mut best = enemy_tile;
        let mut best_distance = paths[enemy_tile.y as usize][enemy_tile.x as usize];
        // now we compare
        let around = [
            map.get_tile_up(enemy_tile),
            map.get_tile_down(enemy_tile),
            map.get_tile_right(enemy_tile),
            map.get_tile_left(enemy_tile),
        ];
        for (pos, tile_type) in around {
            if tile_type != GameMap::WALL {
                let before_distance = paths[pos.y as usize][pos.x as usize];
                if before_distance < best_distance {
                    best = pos;
                    best_distance = before_distance
                }
            }
        }
        // then who win? ( its center )
        let target = vec2(best.x + 0.5, best.y + 0.5);
        //then we put it toward the player
        self.get_movement_to_player(target - self.pos);
    }
    ///function that will make the enemy take the shortest path toward the player
    ///
    /// the vec2 is stored in the enemy direction
    ///
    /// so like self.dir gets you it.
    ///
    /// This also means going through the walls
    fn get_movement_to_player(&mut self, toward_player: Vec2) {
        // the disance between the player and the enemy
        let dist_between = ((toward_player.x.powi(2)) + (toward_player.y.powi(2))).sqrt();
        self.dir = vec2(
            toward_player.x / dist_between,
            toward_player.y / dist_between,
        );
    }
    ///function to draw the enemy on the map
    ///
    /// only draws it on 2d map tho, the 3d is not handled here
    pub(crate) fn draw(&self) {
        let s = scale();
        let screen_pos = self.pos * s + offset();
        draw_circle(screen_pos.x, screen_pos.y, self.radius * s, RED);
    }
}
#[cfg(test)]
mod test {
    use crate::test::*;
    use macroquad::prelude::vec2;
    #[test]
    fn testing_shot() {
        let mut e = enemy();
        let m = map();
        // the shot origin is down of enemy
        let mut shot_origin = vec2(4.0, 5.0);
        // the shot direction is up ( toward enemy )
        let shot_dir = vec2(0.0, -1.0);
        // we test a valid shot
        assert!(e.try_receive_shot(shot_origin, shot_dir, &m));
        // we test an invalid shot
        shot_origin.x -= 1.0;
        assert!(!e.try_receive_shot(shot_origin, shot_dir, &m));
    }
}
