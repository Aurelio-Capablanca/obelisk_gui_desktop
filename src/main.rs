use std::{cell::Cell, rc::Rc};

slint::include_modules!();

mod counting_sheeps {
    use std::cell::Cell;

    use crate::{
        MainWindow,
        counting_sheeps::ClickCounter::{Decrement, Increment},
    };

    #[derive(Clone, Copy)]
    pub enum ClickCounter {
        Increment,
        Decrement,
    }

    pub fn update_sheeps(count: i32, counter: ClickCounter) -> i32 {
        match counter {
            Increment => count + 1,
            Decrement => count - 1,
        }
    }

    pub fn show_dispatch(ui: &MainWindow, state: &Cell<i32>, counter: ClickCounter) {
        state.set(update_sheeps(state.get(), counter));
        ui.set_counter(state.get());
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui_manger = MainWindow::new().unwrap();
    let state = Rc::new(Cell::new(0));

    let (weak_ref, state_shared) = (ui_manger.as_weak(), state.clone());

    ui_manger.on_increase(move || {
        if let Some(ui_manager) = weak_ref.upgrade() {
            counting_sheeps::show_dispatch(
                &ui_manager,
                &state_shared,
                counting_sheeps::ClickCounter::Increment,
            );
        }
    });

    let (weak_ref, state_shared) = (ui_manger.as_weak(), state.clone());
    ui_manger.on_decrease(move || {
        if let Some(ui_manager) = weak_ref.upgrade() {
            counting_sheeps::show_dispatch(
                &ui_manager,
                &state_shared,
                counting_sheeps::ClickCounter::Decrement,
            );
        }
    });    

    ui_manger.run()
}
