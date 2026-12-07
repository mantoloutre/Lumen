use crate::map::GameMap;
use crate::player::Player;
use crate::{offset, scale};
use macroquad::prelude::*;

pub(crate) struct Enemy {
    ///position in tiles
    pos: Vec2,
    ///direction the enemy is facing
    dir: Vec2,
    ///the radius of the enemy
    radius: f32,
}
impl Enemy {
    pub(crate) const ENEMY_SPEED: f32 = 3.0;
    pub(crate) fn new(pos: Vec2, dir: Vec2) -> Self {
        Enemy {
            pos,
            dir,
            radius: 0.4,
        }
    }
    ///function to update the enemy position
    pub(crate) fn update(&mut self, delta_time: f32, player: &Player, map: &GameMap) {
        let goal = player.pos;
        let pp = player.pos;
        //normalizing the zero
        let moving_direction = self.get_moving_direction(player).normalize_or_zero();
        let wanted_position = self.pos + moving_direction * Self::ENEMY_SPEED + delta_time;
        self.pos = wanted_position; //TODO correct this when ready
    }
    pub(crate) fn update_v2(&mut self, delta_time: f32, player: &Player, map: &GameMap) {
        let toward_player = vec2(player.pos.x - self.pos.x, player.pos.y - self.pos.y);
        // the disance between the player and the enemy
        let dist_between = ((toward_player.x.powi(2)) + (toward_player.y.powi(2))).sqrt();
        self.dir = vec2(
            toward_player.x / dist_between,
            toward_player.y / dist_between,
        );
        //now we go foward toward the player
        self.pos = self.pos + self.dir * Self::ENEMY_SPEED * delta_time;
    }
    /// function i'm testing to get the enemie direction depending on the player direction
    ///
    /// from my confused understanding of what im doing its moving by 0.01 cell
    /// TODO change this comment when im less confused on what im even doing T-T
    fn get_moving_direction(&self, player: &Player) -> Vec2 {
        let mut direction = Vec2::ZERO;
        let pp = player.pos;
        if self.pos != player.pos {
            if self.pos.x > pp.x {
                direction.x -= 0.1;
            }
            if self.pos.x < pp.x {
                direction.x += 0.1;
            }
            if self.pos.y > pp.y {
                direction.y -= 0.1;
            }
            if self.pos.x < pp.y {
                direction.y += 0.1;
            }
        }
        direction
    }
    ///function that will make the enemy take the shortest path toward the player
    pub(crate) fn move_to_player(&self, player: &Player, map: &GameMap) {
        //TODO if i want to do it
    }
    ///function to draw the enemy on the map
    ///
    /// only draws it on 2d map tho, the 3d is not handled here
    pub(crate) fn draw(&self) {
        let s = scale();
        let screen_pos = self.pos * s + offset();
        draw_circle(screen_pos.x, screen_pos.y, self.radius * s, RED);
    }
    ///function to draw a line from ennemy to player
    ///
    /// TODO fix this
    pub(crate) fn line_to_player(&mut self, map: &GameMap, player: &Player) {
        let s: f32 = scale();
        let off: Vec2 = offset();
        //the start ( the enemy )
        let start: Vec2 = self.pos * s + off;
        // the direction is the position of the player
        self.dir = player.pos * s + off;
        //the end of the arrow
        let mut tip_world: Vec2 = self.dir;
        let mut i: f32 = 0.0;
        while !GameMap::is_wall_at(map, tip_world.x, tip_world.y) {
            tip_world = self.pos + (self.dir * i);
            i += 0.05;
        }
        let tip = tip_world * s + off;
        //drawing the line
        draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
    }
    pub(crate) fn path_to_player(&mut self, map: &GameMap, player: &Player) {
        let s = scale();
        let off = offset();
        //the start is the enemy ( scaled and set to the right position )
        let start = self.pos * s + off;
    }
}
