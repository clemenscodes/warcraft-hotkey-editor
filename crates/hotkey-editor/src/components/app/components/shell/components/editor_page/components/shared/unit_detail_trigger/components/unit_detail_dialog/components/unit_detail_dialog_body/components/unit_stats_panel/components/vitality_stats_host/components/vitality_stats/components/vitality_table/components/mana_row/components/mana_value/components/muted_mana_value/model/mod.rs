use super::view::MutedManaValueView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MutedManaValueModel {
    #[props(into)]
    pub text: String,
}

impl From<&MutedManaValueView> for MutedManaValueModel {
    fn from(view: &MutedManaValueView) -> Self {
        let MutedManaValueView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MutedManaValueModel {
    type Layer = PresentationLayer;
}

impl Model for MutedManaValueModel {
    type View = MutedManaValueView;
}
