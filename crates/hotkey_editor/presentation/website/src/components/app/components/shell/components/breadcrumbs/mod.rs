use dioxus::prelude::{EventHandler, MouseEvent};

#[derive(Clone, PartialEq)]
pub struct Breadcrumb {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}
