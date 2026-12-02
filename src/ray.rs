use crate::map::GameMap;
use crate::player::Player;
use crate::{offset, scale};
use macroquad::color::{DARKBROWN, PURPLE};
use macroquad::math::Vec2;
use macroquad::prelude::draw_line;
use std::f32::consts::PI;
pub(crate) struct RayHit {
    ///did the ray hit something?
    pub(crate) hit: bool,
    ///the distance it hit something
    pub(crate) distance: f32,
    ///the point on the map it touched something
    pub(crate) impact_point: Vec2,
    ///the type of tiles it touched
    pub(crate) tile: u8,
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
    /// function to draw a ray on the map
    ///
    /// # paramaters
    ///
    /// - start: the start of the ray  ( need to be player.pos * scale() + offset() )
    pub fn draw(&self, start: &Vec2) {
        if self.hit {
            let tip = self.impact_point * scale() + offset();
            draw_line(start.x, start.y, tip.x, tip.y, 2.0, DARKBROWN);
        }
    }
}
pub(crate) fn cast_ray(origin: Vec2, dir: Vec2, map: &GameMap) -> RayHit {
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
pub(crate) fn ray_testing_v2(player: &Player, map: &GameMap) {
    //useful variables for all ray
    let s: f32 = scale();
    let off: Vec2 = offset();
    let start: Vec2 = player.pos * s + off;
    //casting the ray ( front ray )
    {
        let ray_front: RayHit = cast_ray(player.pos, player.dir, map);
        if ray_front.hit {
            let tip: Vec2 = ray_front.impact_point * s + off;
            draw_line(start.x, start.y, tip.x, tip.y, 2.0, DARKBROWN);
        }
    }

    //testing a diagonal ray
    /*
    {
        let player_diagonal_left_behind: Vec2 = Vec2::new(-player.dir.x, -player.dir.y);
        let ray_diagonal_behind: RayHit = cast_ray(player.pos, player_diagonal_left_behind, map);
        if ray_diagonal_behind.hit {
            let tip: Vec2 = ray_diagonal_behind.impact_point * s + off;
            draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
        }
    }

     */
    {
        /*
        ///the number of ray I want to cast
        const NUMBER_OF_RAYS: u8 = 8;
        for i in 0..NUMBER_OF_RAYS {
            //rotation angle
            //let rt = i as f32 * (0.1 * PI / number_of_rays as f32);
            let rt = i as f32 * (-5.0_f32).to_radians();
            let ray_dir_diagonal = Vec2::new(
                player.dir.x * rt.cos() - player.dir.y * rt.sin(),
                player.dir.x * rt.sin() + player.dir.y * rt.cos(),
            );
            let test_diag_ray: RayHit = cast_ray(player.pos, ray_dir_diagonal, map);
            if test_diag_ray.hit {
                let tip: Vec2 = test_diag_ray.impact_point * s + off;
                draw_line(start.x, start.y, tip.x, tip.y, 2.0, PURPLE);
            }
        }

         */
    }
    {
        const NUMBER_OF_RAYS: u8 = 8;
        ///the spread on each side for the cone
        const CONE_SPREAD: f32 = 0.5;
        for i in 0..NUMBER_OF_RAYS {
            let transition = (i as f32 / (NUMBER_OF_RAYS - 1) as f32) * 2.0 - 1.0;
            let angle = transition * CONE_SPREAD;
            let ray = Vec2::new(
                player.dir.x * angle.cos() - player.dir.y * angle.sin(),
                player.dir.x * angle.sin() + player.dir.y * angle.cos(),
            );
            let ray_hit = cast_ray(player.pos, ray, map);
            ray_hit.draw(&start);
        }
    }
}
/// function to make one single ray for testing purpose
pub(crate) fn ray_testing(player: &Player, map: &GameMap) {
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
