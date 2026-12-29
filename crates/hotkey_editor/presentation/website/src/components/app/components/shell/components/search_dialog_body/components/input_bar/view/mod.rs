use dioxus::prelude::{
    EventHandler, FormEvent, KeyboardEvent, MouseEvent, Props, ReadSignal, ReadableExt,
};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct InputBarView {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub input_handler: EventHandler<FormEvent>,
    pub keydown_handler: EventHandler<KeyboardEvent>,
    pub clear_handler: EventHandler<MouseEvent>,
    pub active_filter_count: usize,
    pub panel_state: bool,
    pub toggle_panel_handler: EventHandler<MouseEvent>,
}

impl Layer for InputBarView {
    type Layer = PresentationLayer;
}

impl View for InputBarView {}
