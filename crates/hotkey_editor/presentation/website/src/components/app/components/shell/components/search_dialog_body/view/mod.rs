use super::SearchDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct SearchDialogBodyView {}

impl Layer for SearchDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for SearchDialogBodyView {}

impl Region for SearchDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            SearchDialogBody {}
        }
    }
}
