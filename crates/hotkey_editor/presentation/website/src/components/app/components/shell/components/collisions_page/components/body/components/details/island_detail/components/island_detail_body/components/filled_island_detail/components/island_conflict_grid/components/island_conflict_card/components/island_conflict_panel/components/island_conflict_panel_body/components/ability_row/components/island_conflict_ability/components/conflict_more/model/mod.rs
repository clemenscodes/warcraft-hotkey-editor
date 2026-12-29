use super::view::ConflictMoreView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct ConflictMoreModel {
    pub count: usize,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ConflictMoreView> for ConflictMoreModel {
    fn from(view: &ConflictMoreView) -> Self {
        let ConflictMoreView {
            count,
            click_handler,
        } = view.clone();
        Self {
            count,
            click_handler,
        }
    }
}

impl Layer for ConflictMoreModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictMoreModel {
    type View = ConflictMoreView;
}
