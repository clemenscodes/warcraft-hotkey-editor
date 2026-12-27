use browser_application::frame::Region;
use dioxus::prelude::{Callback, Element};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct WarcraftDialogView<Body: Region<Output = Element>, Footer: Region<Output = Element>> {
    pub body: Body,
    pub footer: Footer,
    pub title: String,
    pub open: bool,
    pub on_open_change: Callback<bool>,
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
