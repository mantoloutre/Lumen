use crate::ui::{UiActions, button};
use macroquad::prelude::*;

pub(crate) fn draw() -> UiActions {
    // useful variables
    let screen_w = screen_width();
    let screen_h = screen_height();
    let padding = 20.0;
    // the back to menu button
    {
        let font_size = 24.0;
        let text = "Menu";
        let dimensions = measure_text(text, None, font_size as u16, 1.0);
        let button_width = dimensions.width + padding * 2.0;
        let button_height = dimensions.height + padding * 2.0;

        // now the position ( top left of the screen )
        let pos = vec2(
            ((screen_w / 2.0) - button_width) / 3.33,
            (screen_h - button_width) / 1.1,
        );
        let button_conditions = button(Rect::new(pos.x, pos.y, button_width, button_height));
        let color = if button_conditions.0 { PURPLE } else { BLACK };
        // now we draw
    }

    UiActions::None
}
