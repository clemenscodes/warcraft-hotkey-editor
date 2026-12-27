use super::view::CollisionsButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_collision::CollisionSummary;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionsButtonModel {
    pub summary: CollisionSummary,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&CollisionsButtonView> for CollisionsButtonModel {
    fn from(view: &CollisionsButtonView) -> Self {
        let CollisionsButtonView { summary, onclick } = view.clone();
        Self { summary, onclick }
    }
}

impl Layer for CollisionsButtonModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionsButtonModel {
    type View = CollisionsButtonView;
}
