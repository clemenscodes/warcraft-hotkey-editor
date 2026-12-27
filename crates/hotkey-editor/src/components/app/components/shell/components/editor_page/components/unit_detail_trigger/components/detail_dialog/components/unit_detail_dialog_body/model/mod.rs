use super::view::UnitDetailDialogBodyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::Evasion;
use warcraft_core_unit::HeroAttributes;
use warcraft_core_unit::UnitCombat;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailDialogBodyModel {
    pub portrait_url: Option<String>,
    #[props(into)]
    pub description_text: String,
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub evasion: Evasion,
}

impl From<&UnitDetailDialogBodyView> for UnitDetailDialogBodyModel {
    fn from(view: &UnitDetailDialogBodyView) -> Self {
        let UnitDetailDialogBodyView {
            portrait_url,
            description_text,
            combat,
            hero_attributes,
            evasion,
        } = view.clone();
        Self {
            portrait_url,
            description_text,
            combat,
            hero_attributes,
            evasion,
        }
    }
}

impl Layer for UnitDetailDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailDialogBodyModel {
    type View = UnitDetailDialogBodyView;
}
