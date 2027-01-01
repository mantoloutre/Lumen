use crate::map::GameMap;
use macroquad::prelude::*;

pub(crate) mod camera;
pub(crate) mod drawing;
mod lamp;

use crate::enemy::Enemy;
use crate::player::lamp::Lamp;
use camera::Camera;

pub(crate) struct Player {
    ///size of the player ( not const ) ( in cell size )
    pub(crate) radius: f32,
    /// position on the grid, not in pixels
    pub(crate) pos: Vec2,
    /// direction the player is facing
    pub(crate) dir: Vec2,
    /// the angle player is looking at ( in radians )
    pub(crate) angle: f32,
    /// the money during the level ( unsafe )
    pub(crate) carried_lumens: f32,
    /// the money in bank ( safe )
    pub(crate) banked_lumens: f32,
    /// this is the fire rate of the player
    pub(crate) shot_timer: f32,
    /// the duration of the hit marker
    pub(crate) hit_marker_timer: f32,
    /// if the player hit an enemy or no TODO maybe this doesn't belong here?
    /// ( maybe let since only used to show the hit marker? )
    pub(crate) touched_enemy: bool,
    /// the boost applied for the speed
    pub(crate) speed: f32,
    /// everything about the light for the player
    pub(crate) lamp: Lamp,
    /// the different boost applied to the player
    pub(crate) boosts: PlayerUpgrades,
    pub(crate) damage: u32,
    pub(crate) coin_multiplier: f32,
}

pub(crate) struct PlayerUpgrades {
    pub(crate) shield_lvl: u32,
    pub(crate) power_lvl: u32,
    pub(crate) speed_lvl: u32,
    pub(crate) damage_lvl: u32,
    pub(crate) coin_multiplier_lvl: u32,
    //pub(crate) healing_bonus_lvl: u32, TODO
}
impl PlayerUpgrades {
    /// Create the default state for the Player upgrades.
    ///
    /// All is initiated to 0
    fn new() -> Self {
        PlayerUpgrades {
            shield_lvl: 0,
            power_lvl: 0,
            speed_lvl: 0,
            damage_lvl: 0,
            coin_multiplier_lvl: 0,
        }
    }
}
impl Player {
    pub(crate) const SHOT_COOLDOWN: f32 = 0.5;
    pub(crate) const HIT_MARKER_DURATION: f32 = 0.15;
    pub(crate) fn new(pos: Vec2, dir: Vec2) -> Self {
        Player {
            radius: 0.4,
            pos,
            dir,
            angle: 1.0, //random angle ( has to change )
            shot_timer: 0.0,
            hit_marker_timer: 0.0,
            touched_enemy: false,
            speed: 4.0,
            lamp: Lamp::new(8.0, 8.0),
            carried_lumens: 0.0,
            banked_lumens: 0.0,
            boosts: PlayerUpgrades::new(),
            damage: 10,
            coin_multiplier: 1.0,
        }
    }
    /// reload the health and the shield
    ///
    /// To be used after buying an upgrade in the shop
    fn reload_stats(&mut self) {
        self.lamp.power = self.lamp.max_power;
        self.lamp.shield = self.lamp.max_shield;
    }
    /// Level up the shield ( level and the stat itself )
    ///
    /// The calling function doesn't need to check if the player has enough lumens in bank.
    pub(crate) fn level_up_shield(&mut self, price: f32) {
        if self.banked_lumens >= price {
            self.banked_lumens -= price;
            self.boosts.shield_lvl += 1;
            self.lamp.max_shield += 10;
            self.reload_stats();
        }
    }
    /// level up the speed
    pub(crate) fn level_up_speed(&mut self, price: f32) {
        if self.banked_lumens >= price {
            self.banked_lumens -= price;
            self.boosts.speed_lvl += 1;
            self.speed = self.boosts.speed_lvl as f32 * 0.2 + 3.5;
        }
    }
    pub(crate) fn level_up_power(&mut self, price: f32) {
        if self.banked_lumens >= price {
            self.banked_lumens -= price;
            self.boosts.power_lvl += 1;
            self.lamp.max_power += 10;
            self.reload_stats();
        }
    }
    pub(crate) fn level_up_damage(&mut self, price: f32) {
        if self.banked_lumens >= price {
            self.banked_lumens -= price;
            self.boosts.damage_lvl += 1;
            self.damage += 2;
        }
    }
    pub(crate) fn level_up_coin_multiplier(&mut self, price: f32) {
        if self.banked_lumens >= price {
            self.banked_lumens -= price;
            self.boosts.coin_multiplier_lvl += 1;
            self.coin_multiplier += 0.2;
        }
    }

    ///function to handle the input for moving and looking
    ///
    /// it handles if the player is either in small map ( for debug purpose )
    /// or if the player is in full map
    fn input_moving_direction(&self, mini_open: bool) -> Vec2 {
        let mut dir = Vec2::ZERO;
        let up = is_key_down(KeyCode::W) || is_key_down(KeyCode::Up);
        let down = is_key_down(KeyCode::S) || is_key_down(KeyCode::Down);
        let left = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
        let right = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
        if mini_open {
            if up {
                dir.y -= 1.0;
            }
            if down {
                dir.y += 1.0;
            }
            if left {
                dir.x -= 1.0;
            }
            if right {
                dir.x += 1.0;
            }
        } else {
            if up {
                dir += self.dir;
            }
            if down {
                dir -= self.dir;
            }
            if left {
                dir += vec2(self.dir.y, -self.dir.x);
            }
            if right {
                dir += vec2(-self.dir.y, self.dir.x);
            }
        }
        dir
    }
    /// handles the shooting
    pub(crate) fn handle_shooting(
        &mut self,
        camera: &Camera,
        map: &GameMap,
        enemy_list: &mut [Enemy],
        delta_time: f32,
    ) {
        // if the marker duration is over ( 0.0 ), we set the touched_enemy back to false
        if self.hit_marker_timer == 0.0 {
            self.touched_enemy = false;
        }
        // update the timer
        self.shot_timer = (self.shot_timer - delta_time).max(0.0);
        //verify if the player is shooting or trying to shoot
        if !is_mouse_button_down(MouseButton::Left) {
            return;
        }
        // verify if the player can shoot
        if self.shot_timer > 0.0 {
            return;
        }
        // reset the timer
        self.shot_timer = Self::SHOT_COOLDOWN;
        // the default enemy ( dist is too long )
        let mut closest_enemy: Option<(f32, usize)> = None;
        {
            for (i, enemy) in enemy_list.iter().enumerate() {
                // making sure the player can see the enemy
                if !camera.no_wall_between(&enemy.pos, map) {
                    continue;
                }
                // storing the dist if there is one, or else skip to next enemy
                // if there is no dist, mainly mean player missed the shot
                let Some(entry_dist) = enemy.try_receive_shot(self.pos, self.dir, map) else {
                    continue;
                };
                // if there is no enemy to compare against we give true ( as default ) for the shot
                // to take the one in the list
                // if not well we let the old one.
                if closest_enemy.map_or(true, |(best_dist, _)| entry_dist < best_dist) {
                    closest_enemy = Some((entry_dist, i));
                }
            }
            // we assign damage to the closest enemy
            if let Some((_, i)) = closest_enemy {
                enemy_list[i].take_normal_hit(10);
                self.touched_enemy = true;
            }
        }
        // we set the duration of the marker
        self.hit_marker_timer = Self::HIT_MARKER_DURATION;
    }
    /// function to be able to move the camera around
    ///
    /// ## note
    ///
    /// the base sensitivity is the config of the window in
    ///
    /// main.rs -> window_configuration()
    fn input_good_looking_direction(&mut self, mini_open: bool) {
        // if the minimap is open, we don't apply the looking direction
        if mini_open {
            return;
        }
        const BASE_SENSITIVITY: f32 = 0.3; // radians per pixel
        const REFERENCE_WIDTH: f32 = 800.0;
        // camera section

        //the first part is for fps mode
        let distance = mouse_delta_position();
        //simple little guard against one frame spikes
        let distance_x = distance.x.clamp(-50.0, 50.0);
        let scale = screen_width() / REFERENCE_WIDTH;
        self.angle -= distance_x * scale * BASE_SENSITIVITY; // TODO player sensitivity
        self.dir = vec2(self.angle.cos(), self.angle.sin());
    }
    /// function to update stuff about the player.
    ///
    /// - handles the moving
    /// - handles the looking direction
    /// - if applicable, reduce the hit_marker_timer so it can eventually disappear
    pub(crate) fn update(&mut self, delta_time: f32, map: &GameMap, mini_open: bool) {
        let moving_direction: Vec2 = self.input_moving_direction(mini_open);
        //modify where he's looking at
        self.input_good_looking_direction(mini_open);
        let move_direction = moving_direction.normalize_or_zero();
        let wanted_position = self.pos + move_direction * self.speed * delta_time;
        self.try_moving(map, wanted_position);
        // reduce the hit marker duration so it can eventually disappear
        self.hit_marker_timer = (self.hit_marker_timer - delta_time).max(0.0);
        // updating the lamp
        self.lamp.update(delta_time);
    }
    ///function to see if a move is legal or not.
    ///
    /// if for exemple x direction is out of bound but y direction isn't
    /// the y direction will change but the x direction will not
    fn try_moving(&mut self, map: &GameMap, wp: Vec2) {
        let (cant_move_x, cant_move_y) = self.collide_at(map, wp);
        //move on x-axis or not
        if !cant_move_x {
            self.pos.x = wp.x;
        }
        //move on y-axis or not
        if !cant_move_y {
            self.pos.y = wp.y;
        }
    }
    /// function to check if, with the direction the player is going toward, would it go through the
    /// wall. If the answer is yes, it's going to return either false or true for each axis the player
    /// is moving toward.
    ///
    /// the reason it's like that is because instead of stopping, the player will slide on the wall.
    fn collide_at(&self, map: &GameMap, position: Vec2) -> (bool, bool) {
        let rad = self.radius;
        let distance_x = position.x - self.pos.x;
        let distance_y = position.y - self.pos.y;
        //testing the x position
        let blocked_x = if distance_x == 0.0 {
            // there ain't no x movement so no need to test anything
            false
        } else {
            //either - or +
            let side = distance_x.signum() * rad;
            self.verify_corner(
                map,
                (position.x + side, self.pos.y - rad), // top corner
                (position.x + side, self.pos.y + rad), // bottom corner
            )
        };
        //we correct the x position before doing the test for the y position
        let corrected_x = if blocked_x { self.pos.x } else { position.x };

        // testing the y position
        let blocked_y = if distance_y == 0.0 {
            // there ain't no y movement so no need to test anything
            false
        } else {
            let side = distance_y.signum() * rad;
            self.verify_corner(
                map,
                (corrected_x - rad, position.y + side), // left corner
                (corrected_x + rad, position.y + side), // right corner
            )
        };
        (blocked_x, blocked_y)
    }
    fn verify_corner(&self, map: &GameMap, corner1: (f32, f32), corner2: (f32, f32)) -> bool {
        map.is_wall_at(corner1.0, corner1.1) || map.is_wall_at(corner2.0, corner2.1)
    }
}
