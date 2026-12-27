use super::view::OrcPagerCardThemeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct OrcPagerCardThemeModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&OrcPagerCardThemeView> for OrcPagerCardThemeModel {
    fn from(view: &OrcPagerCardThemeView) -> Self {
        let OrcPagerCardThemeView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for OrcPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for OrcPagerCardThemeModel {
    type View = OrcPagerCardThemeView;
}
