use super::view::UnitListSearchInputView;
use dioxus::prelude::{EventHandler, FormEvent, KeyboardEvent, ReadSignal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitListSearchInputModel {
    pub value: ReadSignal<String>,
    pub placeholder: &'static str,
    pub input_handler: EventHandler<FormEvent>,
    pub keydown_handler: EventHandler<KeyboardEvent>,
}

impl From<&UnitListSearchInputView> for UnitListSearchInputModel {
    fn from(view: &UnitListSearchInputView) -> Self {
        let UnitListSearchInputView {
            value,
            placeholder,
            input_handler,
            keydown_handler,
        } = view.clone();
        Self {
            value,
            placeholder,
            input_handler,
            keydown_handler,
        }
    }
}

impl Layer for UnitListSearchInputModel {
    type Layer = PresentationLayer;
}

impl Model for UnitListSearchInputModel {
    type View = UnitListSearchInputView;
}
