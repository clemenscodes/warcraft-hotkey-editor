use super::view::HumanPagerCardThemeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct HumanPagerCardThemeModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&HumanPagerCardThemeView> for HumanPagerCardThemeModel {
    fn from(view: &HumanPagerCardThemeView) -> Self {
        let HumanPagerCardThemeView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for HumanPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for HumanPagerCardThemeModel {
    type View = HumanPagerCardThemeView;
}
