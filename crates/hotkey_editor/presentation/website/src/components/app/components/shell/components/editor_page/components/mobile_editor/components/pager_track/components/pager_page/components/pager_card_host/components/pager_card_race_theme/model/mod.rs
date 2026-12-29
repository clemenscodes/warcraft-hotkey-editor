use super::view::PagerCardRaceThemeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerCardRaceThemeModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&PagerCardRaceThemeView> for PagerCardRaceThemeModel {
    fn from(view: &PagerCardRaceThemeView) -> Self {
        let PagerCardRaceThemeView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for PagerCardRaceThemeModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardRaceThemeModel {
    type View = PagerCardRaceThemeView;
}
