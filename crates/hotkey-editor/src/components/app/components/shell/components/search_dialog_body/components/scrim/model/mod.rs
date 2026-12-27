use super::view::ScrimView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ScrimModel {
    pub onclick: EventHandler<MouseEvent>,
    pub departure_state: bool,
}

impl From<&ScrimView> for ScrimModel {
    fn from(view: &ScrimView) -> Self {
        let ScrimView {
            onclick,
            departure_state,
        } = view.clone();
        Self {
            onclick,
            departure_state,
        }
    }
}

impl Layer for ScrimModel {
    type Layer = PresentationLayer;
}

impl Model for ScrimModel {
    type View = ScrimView;
}
