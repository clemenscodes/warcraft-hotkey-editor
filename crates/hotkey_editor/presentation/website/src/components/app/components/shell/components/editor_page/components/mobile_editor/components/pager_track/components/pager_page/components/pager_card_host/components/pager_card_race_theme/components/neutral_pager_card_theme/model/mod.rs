use super::view::NeutralPagerCardThemeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct NeutralPagerCardThemeModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&NeutralPagerCardThemeView> for NeutralPagerCardThemeModel {
    fn from(view: &NeutralPagerCardThemeView) -> Self {
        let NeutralPagerCardThemeView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for NeutralPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for NeutralPagerCardThemeModel {
    type View = NeutralPagerCardThemeView;
}
