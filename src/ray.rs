use crate::map::GameMap;
use crate::player::Player;
use crate::{offset, scale};
use macroquad::color::DARKBROWN;
use macroquad::math::Vec2;
use macroquad::prelude::draw_line;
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
/// function to cast a ray from one direction to another and seeing if there is a wall in
/// between
///
/// ## parameters
///
/// - origin: where do you cast it from
/// - dir: the direction of the ray
/// - map: the reference to the map
///
/// ## returns
///
/// RayHit Object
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
        //guard clause if distance is too big
        if dist > 26.0 {
            return RayHit::no_hit();
        }
    }
}
pub(crate) fn cast_ray_toward_touch_enemy(origin: Vec2, dir: Vec2, map: &Gamemap) -> {
    /// the steps to move foward
    const STEP: f32 = 0.05;
    // the player tile
    let mut pt = origin;
    let mut dist = 0.0;

    // going forward until we touch enemy
    loop {
        dist += STEP;
        pt += dir * STEP;
        ìf
    }
}
/// this function is to show the rays ( the general location the player is looking at)
/// in the minimap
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
    {
        const NUMBER_OF_RAYS: u8 = 8;
        ///the spread on each side for the cone
        const CONE_SPREAD: f32 = 0.66;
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
#[cfg(test)]
mod test {}
