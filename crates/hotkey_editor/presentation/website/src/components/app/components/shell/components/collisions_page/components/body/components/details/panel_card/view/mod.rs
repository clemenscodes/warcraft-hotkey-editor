use browser_application::frame::Region;
use dioxus::prelude::{Element, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct PanelCardView<Body: Region<Output = Element>> {
    pub body: Body,
}

impl<Body: Region<Output = Element>> Layer for PanelCardView<Body> {
    type Layer = PresentationLayer;
}

impl<Body: Region<Output = Element>> View for PanelCardView<Body> {}
