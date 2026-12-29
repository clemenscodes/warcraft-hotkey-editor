use super::view::TransitionColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPosition;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TransitionColumnModel {
    pub tooltip_positions: Vec<MiniGridPosition>,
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
