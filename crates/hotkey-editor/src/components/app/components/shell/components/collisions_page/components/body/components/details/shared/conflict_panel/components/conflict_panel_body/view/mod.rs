use super::ConflictPanelBody;
use super::model::ConflictPanelBodyModel;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::shared::conflict_card_model::ConflictCardModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq, Default)]
pub struct ConflictPanelBodyView {
    pub(crate) models: Vec<ConflictCardModel>,
}

impl Layer for ConflictPanelBodyView {
    type Layer = PresentationLayer;
}

impl View for ConflictPanelBodyView {}

impl Render for ConflictPanelBodyView {
    type Model = ConflictPanelBodyModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        let models = self.models.clone();
        rsx! {
            ConflictPanelBody {
                models,
            }
        }
    }
}

impl ddd::Layered for ConflictPanelBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for ConflictPanelBodyView {}
