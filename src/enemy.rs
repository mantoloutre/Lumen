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
    ///function that will make the enemy take the shortest path toward the player
    pub(crate) fn move_to_player(player: &Player, map: &GameMap) {
        //TODO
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
