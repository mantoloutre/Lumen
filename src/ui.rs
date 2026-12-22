mod death_screen;
pub(crate) mod hud;
mod inventory;
pub(crate) mod main_menu;
mod pause;
/// actions for the ui
pub(crate) enum UiActions {
    None,
    StartGame,
    ResumeLevel,
    PauseLevel,
    QuitLevel,
    ResetLevel,
    NextLevel,
    PrecedentLevel,
    // OpenInventory, TODO
    /// this one is to close the current
    /// overlay and go straight to 3d view
    CloseOverlay,
}
