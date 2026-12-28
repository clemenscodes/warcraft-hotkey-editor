use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ActiveAccentView {
    pub concealment: bool,
}

impl Layer for ActiveAccentView {
    type Layer = PresentationLayer;
}

impl View for ActiveAccentView {}
