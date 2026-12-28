use super::UnitDetailDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::Evasion;
use warcraft_core_unit::HeroAttributes;
use warcraft_core_unit::UnitCombat;

#[derive(Props, Clone, PartialEq, Default)]
pub struct UnitDetailDialogBodyView {
    pub portrait_address: Option<String>,
    #[props(into)]
    pub description_text: String,
    pub combat: UnitCombat,
    pub hero_attributes: Option<HeroAttributes>,
    pub evasion: Evasion,
}

impl Layer for UnitDetailDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailDialogBodyView {}

impl Region for UnitDetailDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let portrait_address = self.portrait_address.clone();
        let description_text = self.description_text.clone();
        let combat = self.combat;
        let hero_attributes = self.hero_attributes;
        let evasion = self.evasion;
        rsx! {
            UnitDetailDialogBody {
                portrait_address,
                description_text,
                combat,
                hero_attributes,
                evasion,
            }
        }
    }
}
