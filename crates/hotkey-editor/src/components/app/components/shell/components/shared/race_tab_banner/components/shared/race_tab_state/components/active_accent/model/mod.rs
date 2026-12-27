use super::view::ActiveAccentView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveAccentModel {
    pub hidden: bool,
}

impl From<&ActiveAccentView> for ActiveAccentModel {
    fn from(view: &ActiveAccentView) -> Self {
        let ActiveAccentView { hidden } = *view;
        Self { hidden }
    }
}

impl Layer for ActiveAccentModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveAccentModel {
    type View = ActiveAccentView;
}
