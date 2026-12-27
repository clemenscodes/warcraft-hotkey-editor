use super::view::UnitDetailHeaderView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailHeaderModel {
    pub unit_name: &'static str,
    pub unit_id: WarcraftObjectId,
    pub portrait_url: Option<String>,
    pub has_hero_attributes: bool,
}

impl From<&UnitDetailHeaderView> for UnitDetailHeaderModel {
    fn from(view: &UnitDetailHeaderView) -> Self {
        let UnitDetailHeaderView {
            unit_name,
            unit_id,
            portrait_url,
            has_hero_attributes,
        } = view.clone();
        Self {
            unit_name,
            unit_id,
            portrait_url,
            has_hero_attributes,
        }
    }
}

impl Layer for UnitDetailHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailHeaderModel {
    type View = UnitDetailHeaderView;
}
