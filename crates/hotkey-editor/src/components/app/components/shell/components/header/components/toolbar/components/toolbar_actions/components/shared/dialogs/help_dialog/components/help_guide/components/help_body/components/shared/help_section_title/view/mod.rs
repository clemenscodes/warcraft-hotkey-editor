use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HelpSectionTitleView {
    pub title: String,
}

impl Layer for HelpSectionTitleView {
    type Layer = PresentationLayer;
}

impl View for HelpSectionTitleView {}
