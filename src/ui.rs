use macroquad::prelude::*;

pub(crate) mod death_screen;
pub(crate) mod hud;
pub(crate) mod inventory;
pub(crate) mod level_win;
pub(crate) mod main_menu;
pub(crate) mod pause_screen;
pub(crate) mod shop;

/// Different actions that can be used by all of the different screens
pub(crate) enum UiActions {
    /// meaning no actions were done in the current frame
    NoAction,
    /// Should be sent from the `MainMenu` screen, to start the game
    StartGame,
    /// Should be called from the `Paused` screen to resume the game
    ResumeLevel,
    /// Should be used in `Playing3d` or `PlayingMinimap` screen
    PauseLevel,
    /// Abandon the current level, reset to level 1, then go to the `MainMenu` screen
    QuitLevel,
    /// Should be used in `Win` screen to go to the next level
    NextLevel,
    /// Should be used in `Playing3d` or `PlayingMinimap` screen to switch between the two
    ToggleMinimap,
    /// Go to the `MainMenu` screen without touching level state
    GoMenu,
    /// Should be used to go to the `Shop` screen
    GoShop,
    // OpenInventory, TODO
}
/// function to know if button is hovered & clicked
///
/// ## returns
///
/// (is_hovered, is_clicked)
pub(crate) fn button(rect: Rect) -> (bool, bool) {
    let mouse = mouse_position();
    let hovered = rect.contains(Vec2::from(mouse));
    // is it clicked or not
    (
        hovered,
        hovered && is_mouse_button_pressed(MouseButton::Left),
    )
}
