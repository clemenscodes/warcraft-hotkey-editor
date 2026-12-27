use super::view::NeutralPagerCardThemeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct NeutralPagerCardThemeModel {
    pub unit_id: ObjectIdentity,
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
