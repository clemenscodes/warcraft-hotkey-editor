use super::view::ClearStateView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClearStateModel {
    pub text: &'static str,
}

impl From<&ClearStateView> for ClearStateModel {
    fn from(view: &ClearStateView) -> Self {
        let ClearStateView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ClearStateModel {
    type Layer = PresentationLayer;
}

impl Model for ClearStateModel {
    type View = ClearStateView;
}
