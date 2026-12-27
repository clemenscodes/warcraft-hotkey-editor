use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MovePagerCardHostView {
    pub move_view: MoveView,
}

impl Layer for MovePagerCardHostView {
    type Layer = PresentationLayer;
}

impl View for MovePagerCardHostView {}
