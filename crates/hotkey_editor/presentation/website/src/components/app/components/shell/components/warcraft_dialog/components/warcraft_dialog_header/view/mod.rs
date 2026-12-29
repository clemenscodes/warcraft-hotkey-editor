use super::WarcraftDialogHeader;
use browser_application::frame::Region;
use dioxus::prelude::{Callback, Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct WarcraftDialogHeaderView {
    #[props(into)]
    pub title: String,
    pub close_handler: Callback<()>,
}

impl Layer for WarcraftDialogHeaderView {
    type Layer = PresentationLayer;
}

impl View for WarcraftDialogHeaderView {}

impl Region for WarcraftDialogHeaderView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let title = self.title.clone();
        let close_handler = self.close_handler;
        rsx! {
            WarcraftDialogHeader {
                title,
                close_handler,
            }
        }
    }
}
