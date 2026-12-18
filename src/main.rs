use std::{cell::{Cell, RefCell}, rc::Rc};

use crate::outer::view_events::state::{app_state::{AppState, SharedState}, easter_egg};

mod internal;
mod outer;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new().unwrap();
    let state = SharedState::new(RefCell::new(AppState::default()));    
    easter_egg::wire_ui(&ui, state);
    ui.run()
}
