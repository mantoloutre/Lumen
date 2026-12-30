pub(crate) struct Lamp {
    /// Current visibility radius in tiles
    pub(crate) radius: f32,
    /// the lamp health system
    pub(crate) power: u32,
    /// the max health for the lamp TODO maybe remove?
    pub(crate) max_power: u32,
    /// the protection for the lamp's power ( cannot be regenerated )
    pub(crate) shield: u32,
    /// the value the shield cannot go past
    pub(crate) max_shield: u32,
    /// Max visibility radius in tiles
    pub(crate) max_radius: f32,
    /// Timer that must go down to zero before the player can be healed
    pub(crate) heal_timer: f32,
    /// time passed since last hit to the lamp
    pub(crate) timer_since_hit: f32,
    /// time that must pass after a hit for the player to start healing
    pub(crate) timer_for_hit: f32,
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
    /// - `power` : Default 100 / TODO make it default player health
    /// - `max_power` : Default 100 / TODO make it default player health
    /// - `timer_since_hit` : Default 0
    /// - `timer_for_hit` : 4 second by default
    /// - `heal_timer` : After this much time can the player start healing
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
            heal_timer: 2.0,
            timer_since_hit: 0.0,
            timer_for_hit: 4.0,
            regen_tick: 2.0,
            regen_rate: 1,
        }
    }
    /// Make the lamp take a number of damage
    ///
    /// Also reset the timer_since_hit
    ///
    /// ## Invariants:
    /// - `shield == 0` means shield is broken.
    /// - while shield isn't broken, power cannot drop below 50%
    /// - while power is above 90%, shield isn't consumed ( grace )
    /// ---
    /// Once shield is broken, lamp's power has no floor and when it reaches 0,
    /// the player should die.
    ///
    /// This function doesn't handle killing the player, `player.lamp.power == 0` must
    /// be verified in order to see if the player is dead
    pub(crate) fn take_hit(&mut self, dmg: u32) {
        self.timer_since_hit = self.timer_for_hit;
        for _ in 0..dmg {
            // is shield broken?
            if self.shield == 0 {
                // removing one without going under 0
                self.power = self.power.saturating_sub(1);
            // if still in grace edge ( above 90% lamp's power )
            } else if self.power_percentage() > 90 {
                self.power -= 1;
            // if not then we try to remove 1 hp and we remove 1 shield
            } else {
                self.try_remove_one_power();
                self.shield -= 1;
            }
        }
    }
    /// Will remove 1 from power only if there is more than 50% remaining
    fn try_remove_one_power(&mut self) {
        if self.power_percentage() > 50 {
            self.power -= 1;
        }
    }
    /// Percentage of power left
    ///
    /// Doesn't guard against division by 0, since `max_power` should never be 0
    fn power_percentage(&self) -> u32 {
        (self.power * 100) / self.max_power
    }
    pub(crate) fn update(&mut self, delta_time: f32) {
        self.handle_healing(delta_time);
    }
    /// Checks both timer for the healing and applies the healing if all
    /// conditions are true.
    fn handle_healing(&mut self, delta_time: f32) {
        // reduce the timer since last hit
        self.timer_since_hit = (self.timer_since_hit - delta_time).max(0.0);
        // verify if enough time passed since the last hit
        if self.timer_since_hit > 0.0 {
            return;
        }

        // reduce the heal timer
        self.heal_timer = (self.heal_timer - delta_time).max(0.0);
        // verify if player can heal ( heal timer )
        if self.heal_timer > 0.0 {
            return;
        }
        self.power = (self.power + self.regen_rate).clamp(0, self.max_power);
        self.heal_timer = self.regen_tick;
    }
}
