use super::view::UnitDetailTitleView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailTitleModel {
    pub unit_name: &'static str,
    pub unit_id: WarcraftObjectId,
    pub has_hero_attributes: bool,
}

impl From<&UnitDetailTitleView> for UnitDetailTitleModel {
    fn from(view: &UnitDetailTitleView) -> Self {
        let UnitDetailTitleView {
            unit_name,
            unit_id,
            has_hero_attributes,
        } = view.clone();
        Self {
            unit_name,
            unit_id,
            has_hero_attributes,
        }
    }
}

impl Layer for UnitDetailTitleModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailTitleModel {
    type View = UnitDetailTitleView;
}
