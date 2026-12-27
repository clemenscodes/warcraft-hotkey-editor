use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct WarcraftDialogView<Body: Render<Output = Element>, Footer: Render<Output = Element>> {
    pub body: Body,
    pub footer: Footer,
    pub title: String,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl<Body: Render<Output = Element>, Footer: Render<Output = Element>> Layer
    for WarcraftDialogView<Body, Footer>
{
    type Layer = PresentationLayer;
}

impl<Body: Render<Output = Element>, Footer: Render<Output = Element>> View
    for WarcraftDialogView<Body, Footer>
{
}
