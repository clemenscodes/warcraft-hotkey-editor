use super::view::UnitDetailDialogIntroView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailDialogIntroModel {
    pub portrait_url: Option<String>,
    #[props(into)]
    pub description_text: String,
}

impl From<&UnitDetailDialogIntroView> for UnitDetailDialogIntroModel {
    fn from(view: &UnitDetailDialogIntroView) -> Self {
        let UnitDetailDialogIntroView {
            portrait_url,
            description_text,
        } = view.clone();
        Self {
            portrait_url,
            description_text,
        }
    }
}

impl Layer for UnitDetailDialogIntroModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailDialogIntroModel {
    type View = UnitDetailDialogIntroView;
}
