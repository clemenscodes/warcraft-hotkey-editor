use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictCardView {
    pub conflict: ConflictView,
}

impl Layer for IslandConflictCardView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictCardView {}
