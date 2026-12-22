use crate::enemy::{Enemy, EnemyType};
use crate::map::MapFile;
use crate::player::Player;
use crate::{player, rng};
use macroquad::prelude::*;

pub(crate) struct GameState {
    pub(crate) minimap_open: bool,
    pub(crate) main_menu_open: bool,
    pub(crate) player_dead: bool,
    pub(crate) level: usize,
}
impl GameState {
    /// creating a new_default "GameState"
    pub(crate) fn new() -> Self {
        GameState {
            minimap_open: false,
            main_menu_open: true,
            player_dead: false,
            level: 1,
        }
    }
    /// function to reset the gameplayer of the current level
    pub(crate) fn reset_gameplay(
        &mut self,
        enemy_list: &mut Vec<Enemy>,
        player: &mut Player,
        player_pos: Vec2,
        camera: &mut player::camera::Camera,
    ) {
        // first we clear any enemies
        enemy_list.clear();
        // close minimap, open main menu, set player alive
        self.player_dead = false;
        self.minimap_open = false;
        self.main_menu_open = true;
        // initialize the game
        self.initialize_game(self.level, enemy_list);

        // reset player stats
        player.pos = player_pos;
        player.angle = 1.0;
        player.lamp_radius = player.max_lamp_radius;
        // reset camera stats
        camera.follow(player);
        player.hp = player.max_hp;
        // empty the list of enemy
    }
    /// function to initialize the game
    ///
    /// It's main purpose it to initialize the ennemies
    pub(crate) fn initialize_game(&mut self, level: usize, enemy_list: &mut Vec<Enemy>) {
        let level_data = MapFile::new(level);
        {
            // random ahh number :D TODO make this more random? ( without a seed )
            let mut rng = rng::Rng::new(8592837572);
            // for each crawler we put them in the list
            for _ in 0..level_data.enemy_counts.crawler {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::Crawler,
                ));
            }
            // for each lurker we put them in the list
            for _ in 0..level_data.enemy_counts.lurker {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::Lurker { frozen: false },
                ));
            }
            // for each moth we put them in the list
            for _ in 0..level_data.enemy_counts.moth {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::Moth,
                ));
            }
            // for each light thief we put them in the list
            for _ in 0..level_data.enemy_counts.light_thief {
                let random_spawn = rng.range(level_data.enemy_spawns.len());
                enemy_list.push(Enemy::new(
                    level_data.enemy_spawns[random_spawn],
                    Vec2::new(1.0, 0.0),
                    EnemyType::LightThief,
                ))
            }
        }
    }
    /// opening or closing the menu depending on
    /// if it's already open or not
    pub(crate) fn open_or_close_main_menu(&mut self) {
        self.main_menu_open = !self.main_menu_open
    }
    /// opening or closing the minimap depending on
    /// if it's already open or not
    pub(crate) fn toggle_minimap(&mut self) {
        self.minimap_open = !self.minimap_open;
    }
    /// function to know if the main menu is open or not
    pub(crate) fn main_menu_open(&self) -> bool {
        self.main_menu_open
    }
}
