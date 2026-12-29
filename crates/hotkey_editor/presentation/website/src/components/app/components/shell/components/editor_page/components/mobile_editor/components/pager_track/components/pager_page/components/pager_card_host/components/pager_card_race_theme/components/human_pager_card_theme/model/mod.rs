use super::view::HumanPagerCardThemeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HumanPagerCardThemeModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&HumanPagerCardThemeView> for HumanPagerCardThemeModel {
    fn from(view: &HumanPagerCardThemeView) -> Self {
        let HumanPagerCardThemeView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for HumanPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for HumanPagerCardThemeModel {
    type View = HumanPagerCardThemeView;
}
