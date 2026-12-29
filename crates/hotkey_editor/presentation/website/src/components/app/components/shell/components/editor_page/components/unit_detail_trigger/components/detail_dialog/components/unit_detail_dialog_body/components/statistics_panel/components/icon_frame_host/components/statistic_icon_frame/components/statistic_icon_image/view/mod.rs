use dioxus::prelude::{Asset, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct StatisticIconImageView {
    pub source: Asset,
    #[props(into)]
    pub alternative: String,
}

impl Layer for StatisticIconImageView {
    type Layer = PresentationLayer;
}

impl View for StatisticIconImageView {}
