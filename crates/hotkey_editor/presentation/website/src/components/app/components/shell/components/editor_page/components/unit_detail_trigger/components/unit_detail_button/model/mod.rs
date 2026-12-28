use super::view::UnitDetailButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitDetailButtonModel {
    pub source: Option<String>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&UnitDetailButtonView> for UnitDetailButtonModel {
    fn from(view: &UnitDetailButtonView) -> Self {
        let UnitDetailButtonView {
            source,
            click_handler,
        } = view.clone();
        Self {
            source,
            click_handler,
        }
    }
}

impl Layer for UnitDetailButtonModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailButtonModel {
    type View = UnitDetailButtonView;
}
