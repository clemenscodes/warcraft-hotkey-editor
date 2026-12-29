use super::UnitDetailDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq, Default)]
pub struct UnitDetailDialogBodyView {
    pub portrait_address: Option<String>,
    #[props(into)]
    pub description_text: String,
    pub unit_identity: ObjectIdentity,
    pub has_hero_attributes: bool,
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
        let unit_identity = self.unit_identity;
        let has_hero_attributes = self.has_hero_attributes;
        rsx! {
            UnitDetailDialogBody {
                portrait_address,
                description_text,
                unit_identity,
                has_hero_attributes,
            }
        }
    }
}
