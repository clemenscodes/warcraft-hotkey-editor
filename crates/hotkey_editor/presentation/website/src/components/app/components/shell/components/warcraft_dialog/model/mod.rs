use super::view::WarcraftDialogView;
use browser_application::frame::Region;
use dioxus::prelude::{Callback, Element};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct WarcraftDialogModel<Body: Region<Output = Element>, Footer: Region<Output = Element>> {
    pub body: Body,
    pub footer: Footer,
    pub title: String,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl<Body: Region<Output = Element>, Footer: Region<Output = Element>>
    From<&WarcraftDialogView<Body, Footer>> for WarcraftDialogModel<Body, Footer>
{
    fn from(view: &WarcraftDialogView<Body, Footer>) -> Self {
        let WarcraftDialogView {
            body,
            footer,
            title,
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            body,
            footer,
            title,
            open_state,
            open_change_handler,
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
