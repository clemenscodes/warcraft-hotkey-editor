use super::view::NightelfPagerCardThemeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct NightelfPagerCardThemeModel {
    pub unit_id: ObjectIdentity,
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
