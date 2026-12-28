use crate::services::browser_page::document;
use crate::services::rejection::report_rejection;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt, use_effect, use_signal};

pub struct BurgerMenuView {
    pub(super) open_state: bool,
    pub(super) toggle: EventHandler<MouseEvent>,
    pub(super) close_handler: EventHandler<()>,
    pub(super) close_click_handler: EventHandler<MouseEvent>,
}

pub fn use_burger_menu() -> BurgerMenuView {
    let mut burger_state = use_signal::<bool>(|| false);
    use_effect(move || {
        let open_state = burger_state();
        let body = document().body().expect("the page has a body");
        let style = body.style();
        if open_state {
            report_rejection(style.set_property("overflow", "hidden"));
            report_rejection(style.set_property("overscroll-behavior", "contain"));
        } else {
            report_rejection(style.remove_property("overflow"));
            report_rejection(style.remove_property("overscroll-behavior"));
        }
    });
    let toggle = EventHandler::new(move |_event: MouseEvent| {
        let next_state = !*burger_state.read();
        burger_state.set(next_state);
    });
    let close_handler = EventHandler::new(move |()| burger_state.set(false));
    let close_click_handler = EventHandler::new(move |_event: MouseEvent| burger_state.set(false));
    let open_state = burger_state();
    BurgerMenuView {
        open_state,
        toggle,
        close_handler,
        close_click_handler,
    }
}
