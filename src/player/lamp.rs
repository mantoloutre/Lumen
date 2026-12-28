pub(crate) struct Lamp {
    /// Current visibility radius in tiles
    radius: f32,
    /// Max visibility radius in tiles
    max_radius: f32,
    /// time passed since last hit to the lamp
    time_since_hit: f32,
    /// Radius the lamp cannot regenerate past
    max_regen: f32,
    /// how much time in seconds in between restoration
    regen_tick: f32,
    /// Radius restored per tick, in tiles per seconds
    regen_rate: f32,
}
impl Lamp {
    /// Create a lamp at full charge
    ///
    /// - base max regen is the radius given
    /// - base regen tick is 2 seconds
    /// - base regen rate is 0.1 tile
    pub(crate) fn new(radius: f32, max_radius: f32) -> Self {
        Lamp {
            radius,
            max_radius,
            time_since_hit: 0.0,
            max_regen: radius,
            regen_tick: 2.0,
            regen_rate: 0.1,
        }
    }
}
