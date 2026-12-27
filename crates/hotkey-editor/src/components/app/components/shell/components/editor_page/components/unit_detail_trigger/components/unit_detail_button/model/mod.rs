use super::view::UnitDetailButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailButtonModel {
    pub src: Option<String>,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&UnitDetailButtonView> for UnitDetailButtonModel {
    fn from(view: &UnitDetailButtonView) -> Self {
        let UnitDetailButtonView { src, onclick } = view.clone();
        Self { src, onclick }
    }
}

impl Layer for UnitDetailButtonModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailButtonModel {
    type View = UnitDetailButtonView;
}
