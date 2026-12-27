use super::view::ConflictDetailUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictDetailUnitModel {
    pub unit_id: WarcraftObjectId,
    pub icon_url: Option<String>,
    #[props(into)]
    pub name: String,
}

impl From<&ConflictDetailUnitView> for ConflictDetailUnitModel {
    fn from(view: &ConflictDetailUnitView) -> Self {
        let ConflictDetailUnitView {
            unit_id,
            icon_url,
            name,
        } = view.clone();
        Self {
            unit_id,
            icon_url,
            name,
        }
    }
}

impl Layer for ConflictDetailUnitModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictDetailUnitModel {
    type View = ConflictDetailUnitView;
}
