use std::{cell::RefCell, rc::Rc};

use crate::outer::view_events::state::easter_egg::ClickCounter::{self, Decrement, Increment};

/**
 * this state will keep growing more with the
 * installment of a WorkingSpace which will be the
 * major container unit to work with at the Data level!
 */
pub struct AppState {
    pub counter: i32,
}

pub type SharedState = Rc<RefCell<AppState>>;

impl AppState {
    pub fn default() -> Self {
        Self { counter: 0_i32 }
    }

    pub fn update_sheeps(&mut self, counting: ClickCounter) {
        match counting {
            Increment => self.counter += 1,
            Decrement => self.counter -= 1,
        }
    }
}
