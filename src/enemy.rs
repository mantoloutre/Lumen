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
    pub(crate) fn new(pos: Vec2, dir: Vec2) -> Self {
        Enemy {
            pos,
            dir,
            radius: 0.4,
        }
    }
    ///function to update the enemy position
    pub(crate) fn update(&mut self, player: &Player) {
        let goal = player.pos;
        let pp = player.pos;
        //the moving should be on cells, not pixels
        if self.pos != pp {
            //if the x of ennemy is bigger
            //than the player x position
            if self.pos.x > pp.x {
                self.pos.x -= 0.01;
            } else if self.pos.x < pp.x {
                self.pos.x += 0.01;
            }
            //if the y position of enemy is
            //bigger than the player y position
            if self.pos.y > pp.y {
                self.pos.y -= 0.01;
            } else if self.pos.y < pp.y {
                self.pos.y += 0.01;
            }
        }
    }
    /// function to test moving in tile ( im testing stuff )
    pub(crate) fn update_tile(&mut self, player: &Player) {
        let s = scale();
        let off = offset();
        let goal = player.pos;
        let pp = player.pos;
        //the moving ill do it with cells this time
        if self.pos.x > pp.x {
            self.pos.x -= 0.1 * s + off.x;
        }
        if self.pos.x < pp.x {
            self.pos.x += 0.1 * s + off.x;
        }
        if self.pos.y > pp.y {
            self.pos.y -= 0.1 * s + off.y;
        }
        if self.pos.y < pp.y {
            self.pos.y += 0.1 * s + off.y;
        }
    }
    ///function that will make the enemy take the shortest path toward the player
    pub(crate) fn move_to_player(player: &Player, map: &GameMap) {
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
