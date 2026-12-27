use super::view::ScopeBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ScopeBackdropModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ScopeBackdropView> for ScopeBackdropModel {
    fn from(view: &ScopeBackdropView) -> Self {
        let ScopeBackdropView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for ScopeBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for ScopeBackdropModel {
    type View = ScopeBackdropView;
}
