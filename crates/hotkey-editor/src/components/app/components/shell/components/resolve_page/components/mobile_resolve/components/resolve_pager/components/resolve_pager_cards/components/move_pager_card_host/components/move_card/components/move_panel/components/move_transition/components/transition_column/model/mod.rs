use super::view::TransitionColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPlacement;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TransitionColumnModel {
    pub placements: Vec<MiniGridPlacement>,
}

impl From<&TransitionColumnView> for TransitionColumnModel {
    fn from(view: &TransitionColumnView) -> Self {
        let TransitionColumnView { placements } = view.clone();
        Self { placements }
    }
}

impl Layer for TransitionColumnModel {
    type Layer = PresentationLayer;
}

impl Model for TransitionColumnModel {
    type View = TransitionColumnView;
}
