use super::view::AdoptionBarView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AdoptionBarModel {
    pub moves_text: String,
    pub unresolved_count: usize,
    pub adoption_state: bool,
    pub adoption_handler: EventHandler<MouseEvent>,
}

impl From<&AdoptionBarView> for AdoptionBarModel {
    fn from(view: &AdoptionBarView) -> Self {
        let AdoptionBarView {
            moves_text,
            unresolved_count,
            adoption_state,
            adoption_handler,
        } = view.clone();
        Self {
            moves_text,
            unresolved_count,
            adoption_state,
            adoption_handler,
        }
    }
}

impl Layer for AdoptionBarModel {
    type Layer = PresentationLayer;
}

impl Model for AdoptionBarModel {
    type View = AdoptionBarView;
}
