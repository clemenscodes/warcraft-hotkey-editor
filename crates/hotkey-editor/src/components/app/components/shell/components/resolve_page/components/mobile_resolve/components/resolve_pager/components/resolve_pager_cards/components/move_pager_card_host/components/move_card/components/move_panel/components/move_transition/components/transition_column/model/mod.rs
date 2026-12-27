use super::view::TransitionColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPlacement;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TransitionColumnModel {
    pub tooltip_positions: Vec<MiniGridPlacement>,
}

impl From<&TransitionColumnView> for TransitionColumnModel {
    fn from(view: &TransitionColumnView) -> Self {
        let TransitionColumnView { tooltip_positions } = view.clone();
        Self { tooltip_positions }
    }
}

impl Layer for TransitionColumnModel {
    type Layer = PresentationLayer;
}

impl Model for TransitionColumnModel {
    type View = TransitionColumnView;
}
