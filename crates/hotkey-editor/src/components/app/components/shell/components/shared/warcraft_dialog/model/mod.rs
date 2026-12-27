use super::view::WarcraftDialogView;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct WarcraftDialogModel<Body: Render<Output = Element>, Footer: Render<Output = Element>> {
    pub body: Body,
    #[props(default)]
    pub footer: Footer,
    #[props(into)]
    pub title: String,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl<Body: Render<Output = Element>, Footer: Render<Output = Element>>
    From<&WarcraftDialogView<Body, Footer>> for WarcraftDialogModel<Body, Footer>
{
    fn from(view: &WarcraftDialogView<Body, Footer>) -> Self {
        let WarcraftDialogView {
            body,
            footer,
            title,
            open,
            on_open_change,
        } = view.clone();
        Self {
            body,
            footer,
            title,
            open,
            on_open_change,
        }
    }
}

impl<Body: Render<Output = Element>, Footer: Render<Output = Element>> Layer
    for WarcraftDialogModel<Body, Footer>
{
    type Layer = PresentationLayer;
}

impl<Body: Render<Output = Element>, Footer: Render<Output = Element>> Model
    for WarcraftDialogModel<Body, Footer>
{
    type View = WarcraftDialogView<Body, Footer>;
}
