use crate::components::app::components::shell::components::collisions_page::components::body::components::details::shared::conflict_card_model::ConflictCardModel;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct ConflictPanelView {
    pub(crate) model: ConflictCardModel,
}

impl Layer for ConflictPanelView {
    type Layer = PresentationLayer;
}

impl View for ConflictPanelView {}
