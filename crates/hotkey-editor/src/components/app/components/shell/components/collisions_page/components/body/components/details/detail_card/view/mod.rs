use browser_application::frame::Region;
use dioxus::prelude::Element;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DetailCardView<Body: Region<Output = Element>> {
    pub body: Body,
}

impl<Body: Region<Output = Element>> Layer for DetailCardView<Body> {
    type Layer = PresentationLayer;
}

impl<Body: Region<Output = Element>> View for DetailCardView<Body> {}
