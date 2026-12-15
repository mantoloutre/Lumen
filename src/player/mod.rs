use crate::map::GameMap;
use macroquad::prelude::*;

pub(crate) mod camera;
pub(crate) mod drawing;

use crate::enemy::Enemy;
use camera::Camera;

pub(crate) struct Player {
    ///size of the player ( not const ) ( in cell size )
    pub(crate) radius: f32,
    /// position on the grid, not in pixels
    pub(crate) pos: Vec2,
    /// direction the player is facing
    pub(crate) dir: Vec2,
    /// if the minimap is open or no TODO maybe remove this idk?
    pub(crate) mini_open: bool,
    /// the angle player is looking at ( in radians )
    pub(crate) angle: f32,
    ///the light radius
    pub(crate) lamp_radius: f32,
    //lamp: f32, // for the health // TODO
    //lumens: f32 // for economy //TODO
    /// this is the fire rate of the player
    pub(crate) shot_timer: f32,
    /// the duration of the hit marker
    pub(crate) hit_marker_timer: f32,
    /// if the player hit an enemy or no TODO maybe this doesn't belong here?
    pub(crate) touched_enemy: bool,
    /// the hp of the player
    pub(crate) hp: u32,
    /// max hp of the player
    pub(crate) max_hp: u32,
}
impl Player {
    pub(crate) const PLAYER_SPEED: f32 = 4.0;
    pub(crate) const SHOT_COOLDOWN: f32 = 0.5;
    pub(crate) const HIT_MARKER_DURATION: f32 = 0.15;
    pub(crate) fn new(pos: Vec2, dir: Vec2) -> Self {
        Player {
            radius: 0.4,
            pos,
            dir,
            mini_open: false,
            angle: 1.0, //random angle ( has to change )
            lamp_radius: 8.0,
            shot_timer: 0.0,
            hit_marker_timer: 0.0,
            touched_enemy: false,
            hp: 100,
            max_hp: 100,
        }
    }
    /// function to open or close the minimap by setting
    /// the mini_open from the Player to either true or false
    pub(crate) fn open_or_close_minimap(&mut self) {
        self.mini_open = !self.mini_open;
    }

    ///function to handle the input for moving and looking
    ///
    /// it handles if the player is either in small map ( for debug purpose )
    /// or if the player is in full map
    fn input_moving_direction(&self) -> Vec2 {
        let mut dir = Vec2::ZERO;
        if self.mini_open {
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                dir.y -= 1.0;
            }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                dir.y += 1.0;
            }
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                dir.x -= 1.0;
            }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                dir.x += 1.0;
            }
        } else {
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                dir += self.dir;
            }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                dir -= self.dir;
            }
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                dir += vec2(self.dir.y, -self.dir.x);
            }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                dir += vec2(-self.dir.y, self.dir.x);
            }
        }
        dir
    }
    /// handles the shooting
    pub(crate) fn handle_shooting(
        &mut self,
        camera: &Camera,
        nbs: &mut i32,
        map: &GameMap,
        enemy_list: &mut Vec<Enemy>,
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
        for enemy in enemy_list {
            let can_see = camera.can_see_enemy(&enemy.pos, map);
            // we don't do anything if the player cant see the enemy
            if !can_see {
                // TODO not sure bout this one but maybe
                continue;
            }
            let shot = enemy.try_receive_shot(self.pos, self.dir, map);
            if shot {
                // we set the touched_enemy to true
                self.touched_enemy = true;
                // we add one to shot counter
                *nbs += 1;
                // we print it
                println!("shot number : {}", nbs);
                // print the health too
                println!("enemy health : {}", enemy.hp);
                break;
            }
        }
        // we set the duration of the marker
        self.hit_marker_timer = Self::HIT_MARKER_DURATION;
    }
    /// function to be able to move the camera around
    fn input_good_looking_direction(&mut self) {
        if !self.mini_open {
            // camera section
            //the first part is for fps mode
            const MOUSE_SENSITIVITY: f32 = 0.3; // radians per pixel
            let distance = mouse_delta_position();
            //simple little guard against one frame spikes
            let distance_x = distance.x.clamp(-50.0, 50.0);
            self.angle -= distance_x * MOUSE_SENSITIVITY;
            self.dir = vec2(self.angle.cos(), self.angle.sin());
        }
    }
    /// function to update stuff about the player.
    ///
    /// - handles the moving
    /// - handles the looking direction
    /// - if applicable, reduce the hit_marker_timer so it can eventually disappear
    pub(crate) fn update(&mut self, delta_time: f32, map: &GameMap) {
        let moving_direction: Vec2 = self.input_moving_direction();
        //modify where he's looking at
        self.input_good_looking_direction();
        let move_direction = moving_direction.normalize_or_zero();
        let wanted_position = self.pos + move_direction * Self::PLAYER_SPEED * delta_time;
        self.try_moving(map, wanted_position);
        // reduce the hit marker duration so it can eventually disappear
        self.hit_marker_timer = (self.hit_marker_timer - delta_time).max(0.0);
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
