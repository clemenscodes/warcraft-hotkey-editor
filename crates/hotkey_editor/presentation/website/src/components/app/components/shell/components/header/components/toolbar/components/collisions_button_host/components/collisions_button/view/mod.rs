use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::collision::CollisionSummary;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionsButtonView {
    pub summary: CollisionSummary,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for CollisionsButtonView {
    type Layer = PresentationLayer;
}

impl View for CollisionsButtonView {}
