use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct IslandConflictCardView {
    pub conflict: ConflictView,
}

impl Layer for IslandConflictCardView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictCardView {}
