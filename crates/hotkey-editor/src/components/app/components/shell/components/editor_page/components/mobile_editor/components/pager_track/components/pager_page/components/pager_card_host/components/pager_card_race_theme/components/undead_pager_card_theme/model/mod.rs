use super::view::UndeadPagerCardThemeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UndeadPagerCardThemeModel {
    pub unit_id: ObjectIdentity,
}

impl From<&UndeadPagerCardThemeView> for UndeadPagerCardThemeModel {
    fn from(view: &UndeadPagerCardThemeView) -> Self {
        let UndeadPagerCardThemeView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for UndeadPagerCardThemeModel {
    type Layer = PresentationLayer;
}

impl Model for UndeadPagerCardThemeModel {
    type View = UndeadPagerCardThemeView;
}
