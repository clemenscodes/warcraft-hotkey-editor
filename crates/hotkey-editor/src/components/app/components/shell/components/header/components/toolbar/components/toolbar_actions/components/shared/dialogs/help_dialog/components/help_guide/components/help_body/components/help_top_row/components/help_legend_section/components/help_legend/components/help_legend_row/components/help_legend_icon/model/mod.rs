use super::view::HelpLegendIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpLegendIconModel {
    pub icon: &'static str,
}

impl From<&HelpLegendIconView> for HelpLegendIconModel {
    fn from(view: &HelpLegendIconView) -> Self {
        let HelpLegendIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for HelpLegendIconModel {
    type Layer = PresentationLayer;
}

impl Model for HelpLegendIconModel {
    type View = HelpLegendIconView;
}
