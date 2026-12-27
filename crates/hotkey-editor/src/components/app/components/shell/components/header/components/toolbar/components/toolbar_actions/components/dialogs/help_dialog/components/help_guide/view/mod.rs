use super::HelpGuide;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct HelpGuideView;

impl Layer for HelpGuideView {
    type Layer = PresentationLayer;
}

impl View for HelpGuideView {}

impl Region for HelpGuideView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            HelpGuide {}
        }
    }
}
