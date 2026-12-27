use super::view::HelpTermView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpTermModel {
    #[props(into)]
    pub term: String,
}

impl From<&HelpTermView> for HelpTermModel {
    fn from(view: &HelpTermView) -> Self {
        let HelpTermView { term } = view.clone();
        Self { term }
    }
}

impl Layer for HelpTermModel {
    type Layer = PresentationLayer;
}

impl Model for HelpTermModel {
    type View = HelpTermView;
}
