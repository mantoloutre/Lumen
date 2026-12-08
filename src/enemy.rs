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
    /// function to use the path finder to get to the player
    fn follow_player(&mut self, map: &GameMap, player_pos: Vec2) {
        // the enemy tile
        let enemy_tile = GameMap::get_tile_with_pos(self.pos);
        let paths = map.path_finder(player_pos);
        // now we need to find best path ( getting ready )
        let mut best = enemy_tile;
        let mut best_distance = paths[enemy_tile.y as usize][enemy_tile.x as usize];
        // now we compare
        // the top
        {
            let top = map.get_tile_up(enemy_tile);
            if top.1 != GameMap::WALL {
                let before = paths[top.0.y as usize][top.0.x as usize];
                if before < best_distance {
                    best = top.0;
                    best_distance = before;
                }
            }
        }
        // the bottom
        {
            let bottom = map.get_tile_down(enemy_tile);
            if bottom.1 != GameMap::WALL {
                let before = paths[bottom.0.y as usize][bottom.0.x as usize];
                if before < best_distance {
                    best = bottom.0;
                    best_distance = before;
                }
            }
        }
        // left
        {
            let left = map.get_tile_left(enemy_tile);
            if left.1 != GameMap::WALL {
                let before = paths[left.0.y as usize][left.0.x as usize];
                if before < best_distance {
                    best = left.0;
                    best_distance = before;
                }
            }
        }
        // right
        {
            let right = map.get_tile_right(enemy_tile);
            if right.1 != GameMap::WALL {
                let before = paths[right.0.y as usize][right.0.x as usize];
                if before < best_distance {
                    best = right.0;
                    best_distance = before;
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
}
