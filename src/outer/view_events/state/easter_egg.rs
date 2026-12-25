use slint::ComponentHandle;

use crate::{CountingSheepsLogics, MainWindow, outer::view_events::state::app_state::SharedState};

#[derive(Clone, Copy)]
pub struct EasterEgg {
    pub counting_sheeps: i32,
}


#[derive(Clone, Copy)]
pub enum ClickCounter {
    Increment,
    Decrement,
}

pub fn render(ui: &slint::Weak<MainWindow>, state: &SharedState) {
    if let Some(ui) = ui.upgrade() {
        ui.global::<CountingSheepsLogics>()
            .set_counter(state.borrow().counter.counting_sheeps);
    }
}

pub fn dispatcher(ui: &slint::Weak<MainWindow>, state: &SharedState, counter: ClickCounter) {
    state.borrow_mut().update_sheeps(counter);
    render(ui, state);
}

pub fn wire_ui(ui: &MainWindow, state: SharedState) {
    let counting_sheeps = ui.global::<CountingSheepsLogics>();
    let ref_ui = ui.as_weak();

    counting_sheeps.on_increase({
        let (ui_m, state_shared) = (ref_ui.clone(), state.clone());
        move || dispatcher(&ui_m, &state_shared, ClickCounter::Increment)
    });

    counting_sheeps.on_decrease({
        let (ui_m, state_shared) = (ref_ui.clone(), state.clone());
        move || dispatcher(&ui_m, &state_shared, ClickCounter::Decrement)
    });
}
