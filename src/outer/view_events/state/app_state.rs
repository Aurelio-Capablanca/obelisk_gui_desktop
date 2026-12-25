use std::{cell::RefCell, rc::Rc};

use crate::outer::view_events::state::easter_egg::{ClickCounter::{self, Decrement, Increment}, EasterEgg};

/**
 * this state will keep growing more with the
 * installment of a WorkingSpace which will be the
 * major container unit to work with at the Data level!
 */
pub struct AppState {
    pub counter: EasterEgg,
}

pub type SharedState = Rc<RefCell<AppState>>;

impl AppState {
    pub fn default() -> Self {
        Self { counter: EasterEgg { counting_sheeps: 0_i32 } }
    }

    pub fn update_sheeps(&mut self, counting: ClickCounter) {
        match counting {
            Increment => self.counter.counting_sheeps += 1,
            Decrement => self.counter.counting_sheeps -= 1,
        }
    }
}
