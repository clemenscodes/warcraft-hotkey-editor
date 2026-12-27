use super::view::UnitDetailPortraitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailPortraitModel {
    pub src: Option<String>,
}

impl From<&UnitDetailPortraitView> for UnitDetailPortraitModel {
    fn from(view: &UnitDetailPortraitView) -> Self {
        let UnitDetailPortraitView { src } = view.clone();
        Self { src }
    }
}

impl Layer for UnitDetailPortraitModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailPortraitModel {
    type View = UnitDetailPortraitView;
}
