use crate::services::browser_page::window;
use dioxus::prelude::{
    Callback, EventHandler, MouseEvent, PointerEvent, ReadableExt, Signal, WritableExt, use_hook,
};
use dioxus::web::WebEventExt;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone)]
pub(crate) struct DialogToggle {
    open_state: Signal<bool>,
    press_open_state: Rc<Cell<Option<bool>>>,
    close_time: Rc<Cell<f64>>,
}

impl DialogToggle {
    pub(crate) fn open_change_handler(&self) -> Callback<bool> {
        let mut open_state = self.open_state;
        let close_time = self.close_time.clone();
        Callback::new(move |next_state: bool| {
            close_time.set(read_moment());
            open_state.set(next_state);
        })
    }

    pub(crate) fn compose_press_handler(&self) -> EventHandler<PointerEvent> {
        let open_state = self.open_state;
        let press_open_state = self.press_open_state.clone();
        let close_time = self.close_time.clone();
        EventHandler::new(move |event: PointerEvent| {
            let press_time = event.data().as_web_event().time_stamp();
            let press_dismissal = close_time.get() >= press_time;
            press_open_state.set(Some(*open_state.peek() || press_dismissal));
        })
    }

    pub(crate) fn compose_click_handler(&self) -> EventHandler<MouseEvent> {
        let mut open_state = self.open_state;
        let press_open_state = self.press_open_state.clone();
        EventHandler::new(move |_event: MouseEvent| {
            let previous_open_state = press_open_state.take().unwrap_or(*open_state.peek());
            open_state.set(!previous_open_state);
        })
    }
}

fn read_moment() -> f64 {
    window()
        .performance()
        .map(|performance| performance.now())
        .unwrap_or(f64::NEG_INFINITY)
}

pub(crate) fn use_dialog_toggle(open_state: Signal<bool>) -> DialogToggle {
    let press_open_state = use_hook(|| Rc::new(Cell::new(None)));
    let close_time = use_hook(|| Rc::new(Cell::new(f64::NEG_INFINITY)));
    DialogToggle {
        open_state,
        press_open_state,
        close_time,
    }
}
