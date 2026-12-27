use super::view::ConflictPanelView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::shared::conflict_card_model::ConflictCardModel;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictPanelModel {
    pub(crate) model: ConflictCardModel,
}

impl From<&ConflictPanelView> for ConflictPanelModel {
    fn from(view: &ConflictPanelView) -> Self {
        let ConflictPanelView { model } = view.clone();
        Self { model }
    }
}

impl Layer for ConflictPanelModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictPanelModel {
    type View = ConflictPanelView;
}
