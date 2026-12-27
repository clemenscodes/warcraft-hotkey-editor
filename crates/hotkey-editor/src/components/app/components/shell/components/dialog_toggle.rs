use dioxus::prelude::{
    Callback, EventHandler, MouseEvent, PointerEvent, ReadableExt, Signal, WritableExt, use_hook,
};
use dioxus::web::WebEventExt;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone)]
pub(crate) struct DialogToggle {
    open: Signal<bool>,
    press_open_state: Rc<Cell<Option<bool>>>,
    close_time: Rc<Cell<f64>>,
}

impl DialogToggle {
    pub(crate) fn on_open_change(&self) -> Callback<bool> {
        let mut open = self.open;
        let close_time = self.close_time.clone();
        Callback::new(move |is_open: bool| {
            if !is_open {
                close_time.set(now());
            }
            open.set(is_open);
        })
    }

    pub(crate) fn onpointerdown(&self) -> EventHandler<PointerEvent> {
        let open = self.open;
        let press_open_state = self.press_open_state.clone();
        let close_time = self.close_time.clone();
        EventHandler::new(move |event: PointerEvent| {
            let press_time = event
                .data()
                .try_as_web_event()
                .map(|web_event| web_event.time_stamp())
                .unwrap_or(f64::INFINITY);
            let closed_by_this_press = close_time.get() >= press_time;
            press_open_state.set(Some(*open.peek() || closed_by_this_press));
        })
    }

    pub(crate) fn onclick(&self) -> EventHandler<MouseEvent> {
        let mut open = self.open;
        let press_open_state = self.press_open_state.clone();
        EventHandler::new(move |_event: MouseEvent| {
            let was_open = press_open_state.take().unwrap_or(*open.peek());
            open.set(!was_open);
        })
    }
}

fn now() -> f64 {
    web_sys::window()
        .and_then(|window| window.performance())
        .map(|performance| performance.now())
        .unwrap_or(f64::NEG_INFINITY)
}

pub(crate) fn use_dialog_toggle(open: Signal<bool>) -> DialogToggle {
    let press_open_state = use_hook(|| Rc::new(Cell::new(None)));
    let close_time = use_hook(|| Rc::new(Cell::new(f64::NEG_INFINITY)));
    DialogToggle {
        open,
        press_open_state,
        close_time,
    }
}
