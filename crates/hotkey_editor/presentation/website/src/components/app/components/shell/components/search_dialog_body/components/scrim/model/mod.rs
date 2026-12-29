use super::view::ScrimView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ScrimModel {
    pub click_handler: EventHandler<MouseEvent>,
    pub departure_state: bool,
}

impl From<&ScrimView> for ScrimModel {
    fn from(view: &ScrimView) -> Self {
        let ScrimView {
            click_handler,
            departure_state,
        } = view.clone();
        Self {
            click_handler,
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
