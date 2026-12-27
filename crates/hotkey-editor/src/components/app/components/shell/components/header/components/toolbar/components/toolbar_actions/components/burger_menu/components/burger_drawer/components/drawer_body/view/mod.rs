use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DrawerBodyView {
    pub on_close: EventHandler<()>,
}

impl Layer for DrawerBodyView {
    type Layer = PresentationLayer;
}

impl View for DrawerBodyView {}
