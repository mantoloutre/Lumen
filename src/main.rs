mod camera;
mod light;
mod map;
mod player;
mod ray;

use camera::Camera;
use macroquad::prelude::*;
use map::GameMap;
use player::Player;
const MAP_WIDTH: usize = 24;
const MAP_HEIGHT: usize = 18;
#[macroquad::main(window_configuration)]
async fn main() {
    let map: GameMap = GameMap::new(MAP_WIDTH, MAP_HEIGHT, 000000);
    let mut player: Player = Player::new(Vec2::new(2.5, 3.5), Vec2::new(1.0, 0.0));
    let mut camera: Camera = Camera::new();
    let mut minimap_shown: bool = false;
    loop {
        let delta_time = get_frame_time();
        //todo logic
        //TODO remove map cuz i dont like that using it like this
        player.update(delta_time, &map);
        camera.follow(&player, &map);
        clear_background(Color::from(GRAY));
        if is_key_pressed(KeyCode::Tab) {
            minimap_shown = !minimap_shown;
        }
        if minimap_shown {
            //todo drawing
            draw_grid(&map);
            ray::ray_testing_v2(&player, &map);
            player.draw();
        } else {
            draw_3d_view(&camera, &map);
        }
        next_frame().await;
    }
}
///function to draw the grid in the map
///
/// it's not really a grid tho, just saying
fn draw_grid(map: &GameMap) {
    let s = scale();
    let offset = offset();
    for row in 0..MAP_HEIGHT {
        for column in 0..MAP_WIDTH {
            let screen_x: f32 = column as f32 * s + offset.x;
            let screen_y: f32 = row as f32 * s + offset.y;
            draw_rectangle(
                screen_x,
                screen_y,
                s,
                s,
                if map.tiles[row][column] == GameMap::WALL {
                    DARKGRAY
                } else {
                    BROWN
                },
            )
        }
    }
}
/// function to draw the view in 3d :D
///
/// # parameters
///
/// - camera : the camera ( self-explanatory )
/// - map : the map ( self-explanatory )
pub fn draw_3d_view(camera: &Camera, map: &GameMap) {
    let screen_h = screen_height();
    let screen_w = screen_height();
    // drawing the celing and floor,
    draw_rectangle(0.0, 0.0, screen_w, screen_h, DARKGRAY); //ceiling
    draw_rectangle(0.0, screen_h, screen_w, screen_h, BLACK); //floor
    //one ray for each column
    for x in 0..screen_w as usize {
        let ray_dir = camera.ray_dir_for_column(x as f32);
        let hit = ray::cast_ray(camera.pos, ray_dir, map);

        //TODO think if i remove it or nah
        if !hit.hit {
            continue; //maybe useless since the room is made of walls... todo
        }

        //distance -> wall height cuz farther mean smoller
        let line_height = screen_h / hit.distance;
        let y_start = (screen_h - line_height) * 0.5;

        draw_rectangle(x as f32, y_start, 1.0, line_height, GRAY);
    }
}
fn window_configuration() -> Conf {
    Conf {
        window_title: "Lumen".to_owned(),
        window_width: 800,
        window_height: 480,
        ..Default::default()
    }
}
/// size of a cell on the screen, square
fn scale() -> f32 {
    (screen_width() / MAP_WIDTH as f32).min(screen_height() / MAP_HEIGHT as f32)
}
/// offset to center the game in the middle of the screen if the window is bigger
fn offset() -> Vec2 {
    let s = scale();
    vec2(
        (screen_width() - s * MAP_WIDTH as f32) * 0.5,
        (screen_height() - s * MAP_HEIGHT as f32) * 0.5,
    )
}
