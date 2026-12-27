use super::view::PagerCardRaceThemeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardRaceThemeModel {
    pub unit_id: ObjectIdentity,
}

impl From<&PagerCardRaceThemeView> for PagerCardRaceThemeModel {
    fn from(view: &PagerCardRaceThemeView) -> Self {
        let PagerCardRaceThemeView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for PagerCardRaceThemeModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardRaceThemeModel {
    type View = PagerCardRaceThemeView;
}
