use dioxus::prelude::Signal;

pub mod context;

#[derive(Clone, Copy, PartialEq)]
pub struct ResolveSelection {
    selected_move_category: Signal<Option<String>>,
}

impl From<Signal<Option<String>>> for ResolveSelection {
    fn from(selected_move_category: Signal<Option<String>>) -> Self {
        Self {
            selected_move_category,
        }
    }
}

impl ResolveSelection {
    pub fn selected_move_category(&self) -> Signal<Option<String>> {
        self.selected_move_category
    }
}
