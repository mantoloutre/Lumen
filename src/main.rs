mod player;
use macroquad::prelude::*;
use player::Player;
#[macroquad::main(window_configuration)]
async fn main() {
    let mut player: Player = Player::new();
    loop {
        //get the time it took to load the last frame
        let delta_time: f32 = get_frame_time();
        //todo make the player update
        player.update_position(delta_time);
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        player.draw();
        next_frame().await
    }
}
fn window_configuration() -> Conf {
    Conf{
        window_title: "Lumen".to_owned(),
        window_width: 800,
        window_height: 480,
        ..Default::default()
    }
}