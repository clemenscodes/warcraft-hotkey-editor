use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictGridView {
    pub conflicts: Vec<ConflictView>,
}

impl Layer for IslandConflictGridView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictGridView {}
