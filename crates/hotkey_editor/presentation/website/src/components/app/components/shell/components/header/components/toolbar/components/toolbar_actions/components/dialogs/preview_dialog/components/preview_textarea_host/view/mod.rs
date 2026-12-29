use super::PreviewTextareaHost;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct PreviewTextareaHostView;

impl Layer for PreviewTextareaHostView {
    type Layer = PresentationLayer;
}

impl View for PreviewTextareaHostView {}

impl Region for PreviewTextareaHostView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            PreviewTextareaHost {}
        }
    }
}
