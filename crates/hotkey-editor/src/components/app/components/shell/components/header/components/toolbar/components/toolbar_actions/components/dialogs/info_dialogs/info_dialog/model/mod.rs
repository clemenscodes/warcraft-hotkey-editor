use dioxus::prelude::{Callback, EventHandler, MouseEvent, Props};

#[derive(Props, Clone, PartialEq)]
pub struct InfoDialogConfig {
    pub open: bool,
    pub on_open_change: Callback<bool>,
    pub title: &'static str,
    pub intro: &'static str,
    pub caution: Option<&'static str>,
    pub primary_label: &'static str,
    pub on_primary: EventHandler<MouseEvent>,
}
