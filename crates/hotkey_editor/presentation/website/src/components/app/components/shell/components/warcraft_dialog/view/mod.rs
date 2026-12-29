use browser_application::frame::Region;
use dioxus::prelude::{Callback, Element, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct WarcraftDialogView<Body: Region<Output = Element>, Footer: Region<Output = Element>> {
    pub body: Body,
    #[props(default)]
    pub footer: Footer,
    #[props(into)]
    pub title: String,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl<Body: Region<Output = Element>, Footer: Region<Output = Element>> Layer
    for WarcraftDialogView<Body, Footer>
{
    type Layer = PresentationLayer;
}

impl<Body: Region<Output = Element>, Footer: Region<Output = Element>> View
    for WarcraftDialogView<Body, Footer>
{
}
