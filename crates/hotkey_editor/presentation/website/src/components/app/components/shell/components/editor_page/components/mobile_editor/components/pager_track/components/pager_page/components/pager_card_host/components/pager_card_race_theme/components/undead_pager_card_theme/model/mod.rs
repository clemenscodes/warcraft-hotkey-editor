use super::view::UndeadPagerCardThemeView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UndeadPagerCardThemeModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&UndeadPagerCardThemeView> for UndeadPagerCardThemeModel {
    fn from(view: &UndeadPagerCardThemeView) -> Self {
        let UndeadPagerCardThemeView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for UndeadPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for UndeadPagerCardThemeModel {
    type View = UndeadPagerCardThemeView;
}
