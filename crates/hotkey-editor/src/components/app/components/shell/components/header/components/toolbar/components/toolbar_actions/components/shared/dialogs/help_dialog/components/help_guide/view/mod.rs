use super::HelpGuide;
use super::model::HelpGuideModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct HelpGuideView;

impl Layer for HelpGuideView {
    type Layer = PresentationLayer;
}

impl View for HelpGuideView {}

impl Render for HelpGuideView {
    type Model = HelpGuideModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            HelpGuide {}
        }
    }
}

impl ddd::Layered for HelpGuideView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for HelpGuideView {}
