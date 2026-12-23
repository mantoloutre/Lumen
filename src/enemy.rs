mod crawler;
mod light_thief;
mod lurker;
mod moth;

use crate::map::GameMap;
use crate::player::Player;
use crate::ray::cast_ray;
use macroquad::prelude::*;
pub(crate) enum EnemyType {
    /// just a standard enemy that basically run at you and won't stop
    /// until the player is dead or the enemy is dead
    Crawler,
    /// the lurker basically freeze at lights ( im not sure how i wanna do it)
    Lurker { frozen: bool },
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
    /// the timer for the attack ( this one that changes )
    attack_timer: f32,
    /// the hp
    pub(crate) hp: u32,
    /// what kind of enemy is it ( I can't use "type", it's a special word :c )
    pub(crate) kind: EnemyType,
    /// contain stats for each enemy type
    pub(crate) stats: EnemyStats,
}
pub(crate) struct EnemyStats {
    /// the max hp of the enemy
    pub(crate) max_hp: u32,
    /// the damage the enemy does
    dmg: u32,
    /// the attack cooldown
    attack_cooldown: f32,
    /// the attack range of the enemy
    attack_range: f32,
    /// the radius of the enemy
    radius: f32,
    /// the speed of the enemy
    speed: f32,
    /// the color of the enemy
    color: Color,
}
impl Enemy {
    /// creating a new_default enemy :D
    pub(crate) fn new(pos: Vec2, dir: Vec2, enemy_type: EnemyType) -> Self {
        // the stats of the enemy
        let stats = Self::stats(&enemy_type);
        // we create the enemy
        Enemy {
            pos,
            dir,
            attack_timer: 0.0,
            hp: stats.max_hp,
            kind: enemy_type,
            stats,
        }
    }
    /// function to update the enemy depending on it's type
    pub(crate) fn update(
        &mut self,
        delta_time: f32,
        player: &Player,
        map: &GameMap,
        can_see_enemy: &bool,
    ) {
        match self.kind {
            EnemyType::Lurker { .. } => self.update_lurker(delta_time, player, map, can_see_enemy),
            EnemyType::Crawler { .. } => self.update_crawler(delta_time, player, map),
            EnemyType::Moth { .. } => self.update_moth(delta_time, player, map),
            EnemyType::LightThief { .. } => self.update_light_thief(delta_time, player, map),
        }
    }
    /// get the stats of the enemy depending on it's type
    fn stats(enemy_type: &EnemyType) -> EnemyStats {
        match enemy_type {
            EnemyType::Lurker { .. } => EnemyStats {
                max_hp: 100,
                dmg: 5,
                attack_cooldown: 1.0,
                attack_range: 1.0,
                radius: 0.4,
                speed: 3.5,
                color: Color::from_rgba(180, 40, 40, 255), // darkish red
            },
            EnemyType::Moth => EnemyStats {
                // TODO
                max_hp: 100,
                dmg: 5,
                attack_cooldown: 1.0,
                attack_range: 1.0,
                radius: 0.4,
                speed: 3.0,
                color: GREEN,
            },
            EnemyType::LightThief => EnemyStats {
                // TODO
                max_hp: 100,
                dmg: 5,
                attack_cooldown: 1.0,
                attack_range: 1.0,
                radius: 0.4,
                speed: 3.0,
                color: BLUE,
            },
            EnemyType::Crawler => EnemyStats {
                max_hp: 100,
                dmg: 5,
                attack_cooldown: 1.0,
                attack_range: 1.5,
                radius: 0.4,
                speed: 2.0,
                color: YELLOW,
            },
        }
    }
    /// function to return the radius of the enemy
    pub(crate) fn radius(&self) -> f32 {
        self.stats.radius
    }
    /// function to update the position of the enemy when it's all good
    pub(super) fn update_position(&mut self, delta_time: f32, map: &GameMap, player: &Player) {
        self.follow_player(map, player.pos);
        self.pos += self.dir * self.stats.speed * delta_time;
    }
    /// the function checks if the cooldown is 0, then will check if the player is in the range
    /// of the enemy, then if yes, will deal damage and reset its cooldown.
    pub(crate) fn try_damage_player(&mut self, player: &mut Player, delta_time: f32) {
        // reduce the timer
        self.attack_timer = (self.attack_timer - delta_time).max(0.0);
        // verify if the attack cooldown is over
        if self.attack_timer > 0.0 {
            return;
        }
        let diff = self.pos - player.pos;
        let dist = diff.length();
        // verifying if the player is in the attack range
        if dist < self.stats.attack_range {
            // the damage dealt to the player and making sure doesn't go below 0
            player.hp = player.hp.saturating_sub(self.stats.dmg);
            // to calculate lamp radius its basically (current * hp) / max_hp ( so like in % )
            player.lamp_radius = (player.max_lamp_radius * player.hp as f32) / player.max_hp as f32;
            // resetting the cooldown
            self.attack_timer = self.stats.attack_cooldown;
            // verifying if the player is dead
            if player.hp == 0 {
                // TODO kill the player
            }
        }
    }
    /// function to take a normal hit
    pub(crate) fn take_normal_hit(&mut self, damage: u32) {
        // removing hp and minimum 0 hp, cant go under
        self.hp = self.hp.saturating_sub(damage);
        // NOTE: the dying is handled in the main, because this function only handles
        // a single enemy, it doesn't know the existence of the others.
    }
    /// simple function to return if the enemy is dead or not
    pub(crate) fn is_dead(&self) -> bool {
        self.hp == 0
    }
    /// function to see if the enemy can receive the shot sent by the player
    ///
    /// if the enemy can receive the shot, will return Some(entry_dist)
    ///
    /// entry_dist being from origin toward side of the enemy circle
    pub(crate) fn try_receive_shot(&self, origin: Vec2, dir: Vec2, map: &GameMap) -> Option<f32> {
        let vector_toward_enemy = self.pos - origin;
        // how far along the shot line the enemy is
        let dist_al_shot = vector_toward_enemy.x * dir.x + vector_toward_enemy.y * dir.y;
        // we return false if enemy  is behind the player
        if dist_al_shot < 0.0 {
            return None;
        }
        // the gap between the shot line and the enemy center
        let gap = (vector_toward_enemy.x * dir.y - vector_toward_enemy.y * dir.x).abs();
        // if the shot passes next to the enemy then it misses
        if gap > self.stats.radius {
            return None;
        }
        // we need to check where the shot line enter the enemy circle
        let half_chord = (self.stats.radius.powi(2) - gap.powi(2)).sqrt();
        let entry_distance = dist_al_shot - half_chord;
        // we check for walls
        let shot = cast_ray(origin, dir, map);
        // if there is no wall ( unlikely since I usually put walls all around the map )
        // but in case I decide do change that later ill still check for it
        let dist_from_wall = if shot.hit {
            // if hit then it's the distance
            shot.distance
        } else {
            // if no hit then to infinity and beyond :D!!!
            f32::INFINITY
        };
        // then we verify that the enemy is infront of the wall
        if entry_distance < dist_from_wall {
            Some(entry_distance)
        } else {
            None
        }
    }
    /// function to use the pathfinder to get to the player
    fn follow_player(&mut self, map: &GameMap, player_pos: Vec2) {
        // the enemy tile
        let enemy_tile = GameMap::get_tile_with_pos(self.pos);
        let paths = map.path_finder(player_pos);
        // now we need to find the best path ( getting ready )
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
        // the distance between the player and the enemy
        let dist_between = ((toward_player.x.powi(2)) + (toward_player.y.powi(2))).sqrt();
        self.dir = vec2(
            toward_player.x / dist_between,
            toward_player.y / dist_between,
        );
    }
    ///function to draw the enemy on the map
    ///
    /// only draws it on 2d map tho, the 3d is not handled here
    pub(crate) fn draw(&self, map: &GameMap) {
        let s = map.scale();
        let screen_pos = self.pos * s + map.offset();
        draw_circle(
            screen_pos.x,
            screen_pos.y,
            self.stats.radius * s,
            self.stats.color,
        );
    }
    /// function to try and push the enemy
    ///
    /// take into account if the enemy is a lurker and is frozen.
    pub(crate) fn try_push(&mut self, delta: Vec2, map: &GameMap) -> bool {
        // if the enemy is a lurker and it's frozen
        if matches!(self.kind, EnemyType::Lurker { .. }) && self.is_frozen() {
            return false;
        }
        let new_pos = self.pos + delta;
        // if there is a wall at the pos ( of if the enemy would clip in the wall )
        if map.is_wall_at(new_pos.x + self.radius(), new_pos.y + self.radius()) {
            return false;
        }
        // if everything is good
        self.pos = new_pos;
        true
    }
    /// function to try and push the enemy
    ///
    /// if the enemy can't have the exact wanted position,
    /// will try to either move only on x or y-axis.
    ///
    /// take into account if the enemy is a lurker and is frozen.
    pub(crate) fn try_push_v2(&mut self, delta: Vec2, map: &GameMap) {
        // if the enemy is a lurker and it's frozen
        if matches!(self.kind, EnemyType::Lurker { .. }) && self.is_frozen() {
            return;
        }
        let r = self.radius();
        let new_pos = self.pos + delta;

        if !self.collision(new_pos, map) {
            self.pos = new_pos
        }
        // now we try to move on either y or x axis
        let x_only = self.pos + vec2(delta.x, 0.0);
        if !self.collision(x_only, map) {
            self.pos = x_only;
        }
        let y_only = self.pos + vec2(0.0, delta.y);
        if !self.collision(y_only, map) {
            self.pos = y_only
        }
    }
    /// function to check every corner if there is a collision or not
    fn collision(&self, new_pos: Vec2, map: &GameMap) -> bool {
        let r = self.radius();
        map.is_wall_at(new_pos.x + r, new_pos.y + r)
            || map.is_wall_at(new_pos.x - r, new_pos.y + r)
            || map.is_wall_at(new_pos.x + r, new_pos.y - r)
            || map.is_wall_at(new_pos.x - r, new_pos.y - r)
    }
}
