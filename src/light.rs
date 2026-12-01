//! this file is going to be to define how the light system works
use macroquad::prelude::*;
struct Lantern {
    ///this will be the center of the light source
    pos: Vec2,
    ///this is gonna be the strength of the light source
    strength: f32,
}
