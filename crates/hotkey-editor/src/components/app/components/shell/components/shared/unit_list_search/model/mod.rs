use super::view::UnitListSearchView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitListSearchModel {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub on_input: EventHandler<FormEvent>,
    pub on_keydown: EventHandler<KeyboardEvent>,
}

impl From<&UnitListSearchView> for UnitListSearchModel {
    fn from(view: &UnitListSearchView) -> Self {
        let UnitListSearchView {
            value,
            placeholder,
            on_input,
            on_keydown,
        } = view.clone();
        Self {
            value,
            placeholder,
            on_input,
            on_keydown,
        }
    }
}

impl Layer for UnitListSearchModel {
    type Layer = PresentationLayer;
}

impl Model for UnitListSearchModel {
    type View = UnitListSearchView;
}
