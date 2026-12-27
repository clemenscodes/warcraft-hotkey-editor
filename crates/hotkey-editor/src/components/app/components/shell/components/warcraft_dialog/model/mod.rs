use super::view::WarcraftDialogView;
use browser_application::frame::Region;
use dioxus::prelude::{Callback, Element, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct WarcraftDialogModel<Body: Region<Output = Element>, Footer: Region<Output = Element>> {
    pub body: Body,
    #[props(default)]
    pub footer: Footer,
    #[props(into)]
    pub title: String,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl<Body: Region<Output = Element>, Footer: Region<Output = Element>>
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

impl<Body: Region<Output = Element>, Footer: Region<Output = Element>> Layer
    for WarcraftDialogModel<Body, Footer>
{
    type Layer = PresentationLayer;
}

impl<Body: Region<Output = Element>, Footer: Region<Output = Element>> Model
    for WarcraftDialogModel<Body, Footer>
{
    type View = WarcraftDialogView<Body, Footer>;
}
