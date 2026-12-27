use super::view::FramePanelView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::conflict_card_model::ConflictCardModel;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct FramePanelModel {
    pub(crate) model: ConflictCardModel,
}

impl From<&FramePanelView> for FramePanelModel {
    fn from(view: &FramePanelView) -> Self {
        let FramePanelView { model } = view.clone();
        Self { model }
    }
}

impl Layer for FramePanelModel {
    type Layer = PresentationLayer;
}

impl Model for FramePanelModel {
    type View = FramePanelView;
}
