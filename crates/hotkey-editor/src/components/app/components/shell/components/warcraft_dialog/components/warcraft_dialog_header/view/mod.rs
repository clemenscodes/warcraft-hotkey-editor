use super::WarcraftDialogHeader;
use browser_application::frame::Region;
use dioxus::prelude::{Callback, Element, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct WarcraftDialogHeaderView {
    pub title: String,
    pub on_close: Callback<()>,
}

impl Layer for WarcraftDialogHeaderView {
    type Layer = PresentationLayer;
}

impl View for WarcraftDialogHeaderView {}

impl Region for WarcraftDialogHeaderView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let title = self.title.clone();
        let on_close = self.on_close;
        rsx! {
            WarcraftDialogHeader {
                title,
                on_close,
            }
        }
    }
}
