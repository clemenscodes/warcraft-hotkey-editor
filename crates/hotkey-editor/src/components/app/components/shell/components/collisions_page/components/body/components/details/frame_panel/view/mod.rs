use crate::components::app::components::shell::components::collisions_page::components::body::components::details::conflict_card_model::ConflictCardModel;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct FramePanelView {
    pub(crate) model: ConflictCardModel,
}

impl Layer for FramePanelView {
    type Layer = PresentationLayer;
}

impl View for FramePanelView {}
