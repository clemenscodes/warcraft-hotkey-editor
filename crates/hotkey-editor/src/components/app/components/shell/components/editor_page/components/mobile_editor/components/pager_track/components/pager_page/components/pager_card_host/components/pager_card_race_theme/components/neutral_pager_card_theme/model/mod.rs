use super::view::NeutralPagerCardThemeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct NeutralPagerCardThemeModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&NeutralPagerCardThemeView> for NeutralPagerCardThemeModel {
    fn from(view: &NeutralPagerCardThemeView) -> Self {
        let NeutralPagerCardThemeView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for NeutralPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for NeutralPagerCardThemeModel {
    type View = NeutralPagerCardThemeView;
}
