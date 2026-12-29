pub(crate) struct Lamp {
    /// Current visibility radius in tiles
    pub(crate) radius: f32,
    /// the lamp health system
    pub(crate) power: u32,
    /// the max health for the lamp TODO maybe remove?
    pub(crate) max_power: u32,
    /// the protection for the lamp's power
    pub(crate) shield: u32,
    /// the value the shield cannot go past
    pub(crate) max_shield: u32,
    /// Max visibility radius in tiles
    pub(crate) max_radius: f32,
    /// time passed since last hit to the lamp
    pub(crate) time_since_hit: f32,
    /// how much time in seconds in between restoration
    pub(crate) regen_tick: f32,
    /// Radius restored per tick, in lamp's power per tick
    pub(crate) regen_rate: u32,
}
impl Lamp {
    /// Create a lamp at full charge
    ///
    /// - `radius` : The initial visibility radius
    /// - `max_radius` : Hard cap on the radius
    /// - `power` : Default 100 TODO make it default player health
    /// - `max_power` : Default 100 TODO make it default player health
    /// - `time_since_hit` : Default 0
    /// - `regen_tick` : 2 second by default
    /// - `regen_rate` : 0.1 tiles by default
    pub(crate) fn new(radius: f32, max_radius: f32) -> Self {
        Lamp {
            radius,
            max_radius,
            power: 100,
            max_power: 100,
            shield: 100,
            max_shield: 100,
            time_since_hit: 0.0,
            regen_tick: 2.0,
            regen_rate: 1,
        }
    }
    pub(crate) fn take_hit(&mut self, dmg: u32) {
        // all steps ( cuz brain not braining )
        // is shield broken?
        // -> yes: apply damage to power, no floor
        // -> no:
        // --> is current power > 90% of max and would removing dmg make it go under 90%: ( in loop )
        // ---> yes: for each damage, apply it, when under 90% also apply damage to shield
        // - if shield become 0, then we need to remove the floor
        // - if shield is not 0, and power is like 40 or 50% we need to stop damaging it
        // ---> no: remove damage from lamp only
        for _ in 0..dmg {
            // is shield broken?
            if self.shield == 0 {
                // removing one without going under 0
                self.power = self.power.saturating_sub(1);
            //
            } else if ((self.power.saturating_sub(1) / self.max_power) * 100) > 90 {
            }
        }
    }
    /// Will remove 1 from power only if there is more than 50% remaining
    fn try_remove_one_power(&mut self) {
        if self.power_percentage() > 50 {
            self.power = self.power.saturating_sub(1);
        }
    }
    /// Percentage of power left
    fn power_percentage(&self) -> u32 {
        (self.power / self.max_power) * 100
    }
    pub(crate) fn update(&mut self) {}
}
