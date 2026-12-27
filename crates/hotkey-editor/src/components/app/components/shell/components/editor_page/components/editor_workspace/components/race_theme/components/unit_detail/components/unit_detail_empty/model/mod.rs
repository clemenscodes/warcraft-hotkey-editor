use super::view::UnitDetailEmptyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailEmptyModel {
    #[props(into)]
    pub message: String,
}

impl From<&UnitDetailEmptyView> for UnitDetailEmptyModel {
    fn from(view: &UnitDetailEmptyView) -> Self {
        let UnitDetailEmptyView { message } = view.clone();
        Self { message }
    }
}

impl Layer for UnitDetailEmptyModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailEmptyModel {
    type View = UnitDetailEmptyView;
}
