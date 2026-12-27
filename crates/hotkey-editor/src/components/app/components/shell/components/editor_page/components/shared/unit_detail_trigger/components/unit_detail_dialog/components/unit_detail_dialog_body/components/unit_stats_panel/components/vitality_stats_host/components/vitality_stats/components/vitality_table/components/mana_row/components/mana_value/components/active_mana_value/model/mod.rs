use super::view::ActiveManaValueView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveManaValueModel {
    #[props(into)]
    pub text: String,
}

impl From<&ActiveManaValueView> for ActiveManaValueModel {
    fn from(view: &ActiveManaValueView) -> Self {
        let ActiveManaValueView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveManaValueModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveManaValueModel {
    type View = ActiveManaValueView;
}
