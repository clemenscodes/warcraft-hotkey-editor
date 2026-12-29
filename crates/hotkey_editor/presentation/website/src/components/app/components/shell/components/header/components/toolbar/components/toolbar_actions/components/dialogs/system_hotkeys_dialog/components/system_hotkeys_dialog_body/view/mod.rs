use super::SystemHotkeysDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct SystemHotkeysDialogBodyView;

impl Layer for SystemHotkeysDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysDialogBodyView {}

impl Region for SystemHotkeysDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            SystemHotkeysDialogBody {}
        }
    }
}
