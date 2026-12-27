use super::view::MoveTransitionView;
use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPlacement;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MoveTransitionModel {
    pub tooltip_positions: Vec<MiniGridPlacement>,
}

impl From<&MoveTransitionView> for MoveTransitionModel {
    fn from(view: &MoveTransitionView) -> Self {
        let MoveTransitionView { tooltip_positions } = view.clone();
        Self { tooltip_positions }
    }
}

impl Layer for MoveTransitionModel {
    type Layer = PresentationLayer;
}

impl Model for MoveTransitionModel {
    type View = MoveTransitionView;
}
