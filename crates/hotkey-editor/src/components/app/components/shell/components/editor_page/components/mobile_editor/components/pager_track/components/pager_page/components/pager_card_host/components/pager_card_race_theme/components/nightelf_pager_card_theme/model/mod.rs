use super::view::NightelfPagerCardThemeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct NightelfPagerCardThemeModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&NightelfPagerCardThemeView> for NightelfPagerCardThemeModel {
    fn from(view: &NightelfPagerCardThemeView) -> Self {
        let NightelfPagerCardThemeView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for NightelfPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for NightelfPagerCardThemeModel {
    type View = NightelfPagerCardThemeView;
}
