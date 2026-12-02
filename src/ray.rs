use crate::map::GameMap;
use crate::player::Player;
use crate::{offset, scale};
use macroquad::color::PURPLE;
use macroquad::math::Vec2;
use macroquad::prelude::draw_line;
use std::ptr::null;
pub struct RayHit {
    ///did the ray hit something?
    hit: bool,
    ///the distance it hit something
    distance: f32,
    ///the point on the map it touched something
    impact_point: Vec2,
    ///the type of tiles it touched
    tile: u8,
}

impl RayHit {
    ///function that return a ray hit with false as the hit value
    pub fn no_hit() -> RayHit {
        RayHit {
            hit: false,
            distance: 0.0,
            impact_point: Vec2::ZERO,
            tile: 0,
        }
    }
}
pub fn cast_ray(origin: Vec2, dir: Vec2, map: &GameMap) -> RayHit {
    ///the steps to move forward
    const STEP: f32 = 0.05;
    let mut pt = origin;
    let mut dist = 0.0;

    //going foward lil by lil
    loop {
        dist += STEP;
        pt += dir * STEP;
        if map.is_wall_at(pt.x, pt.y) {
            //if it's a wall we make the rayHit and return
            return RayHit {
                hit: true,
                distance: dist,
                impact_point: pt,
                tile: GameMap::WALL,
            };
        }
        //guard clause
        if dist > 26.0 {
            return RayHit::no_hit();
        }
    }
}
pub fn ray_testing_v2(player: &Player, map: &GameMap) {
    //useful variables for all ray
    let s: f32 = scale();
    let off: Vec2 = offset();
    let start: Vec2 = player.pos * s + off;
    //casting the ray ( front ray )
    {
        let ray_front: RayHit = cast_ray(player.pos, player.dir, map);
        if ray_front.hit {
            let tip: Vec2 = ray_front.impact_point * s + off;
            draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
        }
    }
    //testing ray left ( turns out to be behind )
    {
        let player_dir_behind: Vec2 = Vec2::new(-player.dir.x, -player.dir.y);
        let ray_behind: RayHit = cast_ray(player.pos, player_dir_behind, map);
        //doing the rest only if the ray actually hit something
        if ray_behind.hit {
            let tip: Vec2 = ray_behind.impact_point * s + off;
            draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
        }
    }
    {
        let player_dir_left: Vec2 = Vec2::new(-player.dir.y, player.dir.x);
        let ray_left: RayHit = cast_ray(player.pos, player_dir_left, map);
        if ray_left.hit {
            let tip: Vec2 = ray_left.impact_point * s + off;
            draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
        }
    }
}
/// function to make one single ray for testing purpose
pub fn ray_testing(player: &Player, map: &GameMap) {
    let s: f32 = scale();
    let off: Vec2 = offset();
    //the start ( the player )
    let start: Vec2 = player.pos * s + off;
    //the end of the arrow
    let mut tip_world: Vec2 = player.pos + player.dir;
    let mut i: f32 = 0.0;
    while !GameMap::is_wall_at(map, tip_world.x, tip_world.y) {
        tip_world = player.pos + (player.dir * i);
        i += 0.05;
    }
    let tip = tip_world * s + off;
    //drawing the line
    draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
}
