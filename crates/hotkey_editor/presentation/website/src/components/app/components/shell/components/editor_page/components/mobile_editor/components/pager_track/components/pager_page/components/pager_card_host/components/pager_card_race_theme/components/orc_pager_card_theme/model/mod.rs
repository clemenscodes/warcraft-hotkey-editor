use super::view::OrcPagerCardThemeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct OrcPagerCardThemeModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&OrcPagerCardThemeView> for OrcPagerCardThemeModel {
    fn from(view: &OrcPagerCardThemeView) -> Self {
        let OrcPagerCardThemeView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for OrcPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for OrcPagerCardThemeModel {
    type View = OrcPagerCardThemeView;
}
