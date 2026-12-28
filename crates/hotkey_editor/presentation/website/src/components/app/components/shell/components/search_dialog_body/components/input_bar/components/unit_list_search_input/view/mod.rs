use dioxus::prelude::{EventHandler, FormEvent, KeyboardEvent, Props, ReadSignal, ReadableExt};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitListSearchInputView {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub input_handler: EventHandler<FormEvent>,
    pub keydown_handler: EventHandler<KeyboardEvent>,
}

impl Layer for UnitListSearchInputView {
    type Layer = PresentationLayer;
}

impl View for UnitListSearchInputView {}
