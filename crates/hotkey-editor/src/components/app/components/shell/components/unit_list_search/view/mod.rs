use dioxus::prelude::{EventHandler, FormEvent, KeyboardEvent, ReadSignal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitListSearchView {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub on_input: EventHandler<FormEvent>,
    pub on_keydown: EventHandler<KeyboardEvent>,
}

impl Layer for UnitListSearchView {
    type Layer = PresentationLayer;
}

impl View for UnitListSearchView {}
