use super::view::AdoptionButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AdoptionButtonModel {
    pub adoption_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&AdoptionButtonView> for AdoptionButtonModel {
    fn from(view: &AdoptionButtonView) -> Self {
        let AdoptionButtonView {
            adoption_state,
            click_handler,
        } = view.clone();
        Self {
            adoption_state,
            click_handler,
        }
    }
}

impl Layer for AdoptionButtonModel {
    type Layer = PresentationLayer;
}

impl Model for AdoptionButtonModel {
    type View = AdoptionButtonView;
}
