//! Combat display preferences live with the client, outside the intent channel.
use super::{Game, wasm_bindgen};

#[wasm_bindgen]
impl Game {
    /// Switch the local arena display without changing aim or sending an intent.
    pub fn toggle_tactical_mode(&self) {
        let mut app = self.0.borrow_mut();
        let mut s = app.world.state_mut();
        if s.combat.battle.is_some() {
            s.combat.tactics.toggle_style();
        }
    }

    /// Cycle Ghost, Hidden and Opaque. Fighter visibility remains independent.
    pub fn toggle_occlusion_mode(&self) {
        let mut app = self.0.borrow_mut();
        let mut s = app.world.state_mut();
        if s.combat.battle.is_some() {
            s.combat.tactics.toggle_occlusion();
        }
    }

    /// The local display preference survives leaving a fight.
    pub fn is_tactical_mode(&self) -> bool {
        self.0.borrow().world.state().combat.tactics.tactical()
    }
}
