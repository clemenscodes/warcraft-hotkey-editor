use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ResolveApplyBarView {
    pub moves_text: String,
    pub unresolved_count: usize,
    pub run_state: bool,
    pub on_apply: EventHandler<MouseEvent>,
}

impl Layer for ResolveApplyBarView {
    type Layer = PresentationLayer;
}

impl View for ResolveApplyBarView {}
