use super::view::HelpLegendDescriptionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpLegendDescriptionModel {
    #[props(into)]
    pub description: String,
}

impl From<&HelpLegendDescriptionView> for HelpLegendDescriptionModel {
    fn from(view: &HelpLegendDescriptionView) -> Self {
        let HelpLegendDescriptionView { description } = view.clone();
        Self { description }
    }
}

impl Layer for HelpLegendDescriptionModel {
    type Layer = PresentationLayer;
}

impl Model for HelpLegendDescriptionModel {
    type View = HelpLegendDescriptionView;
}
