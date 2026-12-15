//! this file doesn't contain the tests, sorry for the hopes :c
//!
//! however, it contains function(s) used by the tests

use crate::enemy::{Enemy, EnemyType};
use crate::map::GameMap;
use crate::player::Player;
use crate::{MAP_HEIGHT, MAP_WIDTH};
use macroquad::prelude::vec2;

/// utility function to create a map for testing purposes
pub(crate) fn map() -> GameMap {
    GameMap::new(MAP_WIDTH, MAP_HEIGHT, 00000000)
}

/// function to create an enemy at the position 4.0, 4.0
///
/// the facing direction is useless here.
///
/// the type of this enemy is a lurker
pub(crate) fn enemy() -> Enemy {
    Enemy::new(
        vec2(4.0, 4.0),
        vec2(0.0, 1.0),
        EnemyType::Lurker { frozen_timer: 0.0 },
    )
}
/// function to create a player at the position 4.0, 4.0
///
/// the facing direction is useless here
pub(crate) fn player() -> Player {
    Player::new(vec2(4.0, 4.0), vec2(0.0, 1.0))
}
