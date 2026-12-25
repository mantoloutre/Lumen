use macroquad::prelude::*;

pub(crate) mod death_screen;
pub(crate) mod hud;
pub(crate) mod inventory;
pub(crate) mod level_win;
pub(crate) mod main_menu;
pub(crate) mod pause_screen;
pub(crate) mod shop;

/// actions for the ui
pub(crate) enum UiActions {
    None,
    StartGame,
    ResumeLevel,
    PauseLevel,
    QuitLevel,
    LevelWin,
    ResetLevel,
    NextLevel,
    PrecedentLevel,
    ToggleMinimap,
    GoMenu,
    GoShop,
    // OpenInventory, TODO
    /// this one is to close the current
    /// overlay and go straight to 3d view
    CloseOverlay,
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
