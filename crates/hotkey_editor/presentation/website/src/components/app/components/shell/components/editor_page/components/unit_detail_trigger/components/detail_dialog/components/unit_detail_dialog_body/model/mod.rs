use super::view::UnitDetailDialogBodyView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::Evasion;
use warcraft_core_unit::HeroAttributes;
use warcraft_core_unit::UnitCombat;

#[derive(Clone, PartialEq)]
pub struct UnitDetailDialogBodyModel {
    pub portrait_address: Option<String>,
    pub description_text: String,
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub evasion: Evasion,
}

impl From<&UnitDetailDialogBodyView> for UnitDetailDialogBodyModel {
    fn from(view: &UnitDetailDialogBodyView) -> Self {
        let UnitDetailDialogBodyView {
            portrait_address,
            description_text,
            combat,
            hero_attributes,
            evasion,
        } = view.clone();
        Self {
            portrait_address,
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
