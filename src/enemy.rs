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
    /// function to update the enemy
    pub(crate) fn update(&mut self, delta_time: f32, player: &Player, map: &GameMap) {
        // toward the player position
        let toward_player: Vec2 = vec2(player.pos.x - self.pos.x, player.pos.y - self.pos.y);
        //we need to set the movement toward the player in the .dir of the enemy struct
        self.get_movement_to_player(toward_player);
        //now we go foward toward the player
        self.pos = self.pos + self.dir * Self::ENEMY_SPEED * delta_time;
    }
    /// this will be the pathfinding method
    ///
    /// for the first version, its simply toward center of square
    fn pathFinding(&mut self, map: &GameMap, player_tile: Vec2) {
        let mut queue: Vec<Vec2> = Vec::new();
        queue.push(player_tile);
        
        let dis_player = 0.0;
        //todo
        while !queue.is_empty() {
            
        }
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
