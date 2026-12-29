use super::view::MoveTransitionView;
use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPosition;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MoveTransitionModel {
    pub origin_positions: Vec<MiniGridPosition>,
    pub target_positions: Vec<MiniGridPosition>,
}

impl From<&MoveTransitionView> for MoveTransitionModel {
    fn from(view: &MoveTransitionView) -> Self {
        let MoveTransitionView {
            origin_positions,
            target_positions,
        } = view.clone();
        Self {
            origin_positions,
            target_positions,
        }
    }
}

impl Layer for MoveTransitionModel {
    type Layer = PresentationLayer;
}

impl Model for MoveTransitionModel {
    type View = MoveTransitionView;
}
