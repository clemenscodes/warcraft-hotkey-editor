use super::view::NightelfPagerCardThemeView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct NightelfPagerCardThemeModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&NightelfPagerCardThemeView> for NightelfPagerCardThemeModel {
    fn from(view: &NightelfPagerCardThemeView) -> Self {
        let NightelfPagerCardThemeView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for NightelfPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for NightelfPagerCardThemeModel {
    type View = NightelfPagerCardThemeView;
}
