use super::view::MiniGridView;
use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPosition;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MiniGridModel {
    pub tooltip_positions: Vec<MiniGridPosition>,
}

impl From<&MiniGridView> for MiniGridModel {
    fn from(view: &MiniGridView) -> Self {
        let MiniGridView { tooltip_positions } = view.clone();
        Self { tooltip_positions }
    }
}

impl Layer for MiniGridModel {
    type Layer = PresentationLayer;
}

impl Model for MiniGridModel {
    type View = MiniGridView;
}
