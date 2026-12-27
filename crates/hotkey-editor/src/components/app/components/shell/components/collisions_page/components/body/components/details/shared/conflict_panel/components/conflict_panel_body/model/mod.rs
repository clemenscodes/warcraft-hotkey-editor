use super::view::ConflictPanelBodyView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::shared::conflict_card_model::ConflictCardModel;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictPanelBodyModel {
    pub(crate) models: Vec<ConflictCardModel>,
}

impl From<&ConflictPanelBodyView> for ConflictPanelBodyModel {
    fn from(view: &ConflictPanelBodyView) -> Self {
        let ConflictPanelBodyView { models } = view.clone();
        Self { models }
    }
}

impl Layer for ConflictPanelBodyModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictPanelBodyModel {
    type View = ConflictPanelBodyView;
}

impl ddd::Layered for ConflictPanelBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for ConflictPanelBodyModel {
    type View = ConflictPanelBodyView;
}
