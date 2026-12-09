//! this file doesn't contain the tests, sorry for the hopes :c
//!
//! however, it contains function(s) used by almost all tests

use crate::map::GameMap;
use crate::{MAP_HEIGHT, MAP_WIDTH};

/// utility function to create a map for testing purposes
pub(crate) fn map() -> GameMap {
    GameMap::new(MAP_WIDTH, MAP_HEIGHT, 00000000)
}
