//! this file deal with rendering the game
//!
//! it's going to deal with the 3d view & the shaders
//! when I will do some
//!
//! yeet ( I had to mb )

use crate::camera::Camera;
use crate::enemy::Enemy;
use crate::map::GameMap;
use crate::ray;
use macroquad::color::{BLACK, Color, RED};
use macroquad::prelude::{Vec2, draw_rectangle, screen_height, screen_width};

/// function to draw the view in 3d :D
///
/// # parameters
///
/// - camera : the camera ( self-explanatory )
/// - map : the map ( self-explanatory )
/// - lamp_radius ( the lamp radius from the player )
pub(crate) fn draw_3d_view(camera: &Camera, map: &GameMap, lamp_radius: &f32, enemy_pos: &Vec2) {
    let screen_h = screen_height();
    let screen_w = screen_width();
    // the z buffer is going to be useful for making the enemy not clip throught walls
    let mut z_buffer: Vec<f32> = vec![0.0; screen_w as usize];
    {
        // drawing the ceiling and floor,
        draw_rectangle(0.0, 0.0, screen_w, screen_h * 0.5, BLACK); //ceiling
        draw_rectangle(0.0, screen_h * 0.5, screen_w, screen_h * 0.5, BLACK); //floor
        //one ray for each column
        for x in 0..screen_w as usize {
            let ray_dir = camera.ray_dir_for_column(x as f32);
            let hit = ray::cast_ray(camera.pos, ray_dir, map);
            //the shade
            let shade = 1.0 - (hit.distance / lamp_radius).clamp(0.0, 1.0);
            let base_color = Color::from_rgba(128, 128, 128, 1);
            let color_shaded = Color::new(
                base_color.r * shade,
                base_color.g * shade,
                base_color.b * shade,
                1.0, //we want it mate, not transparent :D
            );
            if !hit.hit {
                continue; //maybe useless since the room is made of walls... todo
            }

            //distance -> wall height cuz farther mean smoller
            let line_height = screen_h / hit.distance;
            let y_start = (screen_h - line_height) * 0.5;
            // we store the distance for rendering the enemy later on
            z_buffer[x] = (hit.distance);
            draw_rectangle(x as f32, y_start, 1.0, line_height, color_shaded);
        }
    }
    //second try of drawing enemy another way
    {
        // making sure enemy is on screen
        if !camera.can_see_enemy(enemy_pos, map) {
            return;
        }
        // making sure enemy is in front of player
        let onscreen = camera.get_enemy_onscreen(enemy_pos);
        if onscreen == Vec2::ZERO {
            return;
        }
        // we gonna print the enemy at each column
        for x in 0..screen_w as usize {
            let ray_dir = camera.ray_dir_for_column(x as f32);
            let hit = ray::cast_ray(camera.pos, ray_dir, map);
        }
    }
    // the enemy now
    {
        //making sure it's not behind a wall
        if !camera.can_see_enemy(enemy_pos, map) {
            return;
        }
        // making sure enemy is in front of player
        let onscreen = camera.get_enemy_onscreen(enemy_pos);
        if onscreen == Vec2::ZERO {
            // catching if the enemy is behind
            return;
        }
        // the wall height at the position
        let wall_height = screen_h / onscreen.x;
        // the enemy height at the position ( 60% of the wall )
        let enemy_height = wall_height * 0.6; //TODO maybe change the number?
        // position on horizontal of the screen
        let fov_scale = camera.plane.length();
        let pos_x = (screen_w / 2.0) * (1.0 + onscreen.y / (onscreen.x * fov_scale));
        // position on vertical of the screen and enemy feet need to be on the ground
        let screen_bottom = (screen_h / 2.0) + (wall_height / 2.0);
        // the top of the enemy
        let enemy_top = screen_bottom - enemy_height;
        // TODO change this ( for now its gonna be a square for testing purpose )
        let enemy_width = enemy_height;
        // center on x position
        let left_x = pos_x - enemy_width / 2.0;
        // color now
        let shade = 1.0 - (onscreen.x / lamp_radius).clamp(0.0, 1.0);
        let base_color = Color::from_rgba(255, 0, 255, 1);
        let shaded = Color::new(
            base_color.r * shade,
            base_color.g * shade,
            base_color.b * shade,
            1.0, // to have it mate, not transparent
        );
        draw_rectangle(left_x, enemy_top, enemy_width, enemy_height, shaded);
    }
}
