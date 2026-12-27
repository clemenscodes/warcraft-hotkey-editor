use dioxus::prelude::{EventHandler, FormEvent, KeyboardEvent, MouseEvent, ReadSignal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SearchDialogBarView {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub on_input: EventHandler<FormEvent>,
    pub on_keydown: EventHandler<KeyboardEvent>,
    pub on_clear: EventHandler<MouseEvent>,
    pub active_filter_count: usize,
    pub panel_open: bool,
    pub on_toggle_panel: EventHandler<MouseEvent>,
}

impl Layer for SearchDialogBarView {
    type Layer = PresentationLayer;
}

impl View for SearchDialogBarView {}
