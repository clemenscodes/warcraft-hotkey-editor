use super::view::CollisionsButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_collision::CollisionSummary;

#[derive(Clone, PartialEq)]
pub struct CollisionsButtonModel {
    pub summary: CollisionSummary,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&CollisionsButtonView> for CollisionsButtonModel {
    fn from(view: &CollisionsButtonView) -> Self {
        let CollisionsButtonView {
            summary,
            click_handler,
        } = view.clone();
        Self {
            summary,
            click_handler,
        }
    }
}

impl Layer for CollisionsButtonModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionsButtonModel {
    type View = CollisionsButtonView;
}
