use super::view::HelpLegendLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpLegendLabelModel {
    #[props(into)]
    pub label: String,
}

impl From<&HelpLegendLabelView> for HelpLegendLabelModel {
    fn from(view: &HelpLegendLabelView) -> Self {
        let HelpLegendLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for HelpLegendLabelModel {
    type Layer = PresentationLayer;
}

impl Model for HelpLegendLabelModel {
    type View = HelpLegendLabelView;
}
