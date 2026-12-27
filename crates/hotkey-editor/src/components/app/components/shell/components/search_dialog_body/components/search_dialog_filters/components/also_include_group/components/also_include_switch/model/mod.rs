use super::view::AlsoIncludeSwitchView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AlsoIncludeSwitchModel {
    pub label: &'static str,
    pub popover_text: &'static str,
    pub is_on: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&AlsoIncludeSwitchView> for AlsoIncludeSwitchModel {
    fn from(view: &AlsoIncludeSwitchView) -> Self {
        let AlsoIncludeSwitchView {
            label,
            popover_text,
            is_on,
            onclick,
        } = view.clone();
        Self {
            label,
            popover_text,
            is_on,
            onclick,
        }
    }
}

impl Layer for AlsoIncludeSwitchModel {
    type Layer = PresentationLayer;
}

impl Model for AlsoIncludeSwitchModel {
    type View = AlsoIncludeSwitchView;
}
