use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HelpLegendDescriptionView {
    pub description: String,
}

impl Layer for HelpLegendDescriptionView {
    type Layer = PresentationLayer;
}

impl View for HelpLegendDescriptionView {}
