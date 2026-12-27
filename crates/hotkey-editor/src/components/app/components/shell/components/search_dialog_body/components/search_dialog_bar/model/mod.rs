use super::view::SearchDialogBarView;
use dioxus::prelude::{
    EventHandler, FormEvent, KeyboardEvent, MouseEvent, Props, ReadSignal, ReadableExt,
};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchDialogBarModel {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub on_input: EventHandler<FormEvent>,
    pub on_keydown: EventHandler<KeyboardEvent>,
    pub on_clear: EventHandler<MouseEvent>,
    pub active_filter_count: usize,
    pub panel_open: bool,
    pub on_toggle_panel: EventHandler<MouseEvent>,
}

impl From<&SearchDialogBarView> for SearchDialogBarModel {
    fn from(view: &SearchDialogBarView) -> Self {
        let SearchDialogBarView {
            value,
            placeholder,
            on_input,
            on_keydown,
            on_clear,
            active_filter_count,
            panel_open,
            on_toggle_panel,
        } = view.clone();
        Self {
            value,
            placeholder,
            on_input,
            on_keydown,
            on_clear,
            active_filter_count,
            panel_open,
            on_toggle_panel,
        }
    }
}

impl Layer for SearchDialogBarModel {
    type Layer = PresentationLayer;
}

impl Model for SearchDialogBarModel {
    type View = SearchDialogBarView;
}
