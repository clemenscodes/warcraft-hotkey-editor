use super::PreviewTextareaHost;
use super::model::PreviewTextareaHostModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct PreviewTextareaHostView;

impl Layer for PreviewTextareaHostView {
    type Layer = PresentationLayer;
}

impl View for PreviewTextareaHostView {}

impl Render for PreviewTextareaHostView {
    type Model = PreviewTextareaHostModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            PreviewTextareaHost {}
        }
    }
}

impl ddd::Layered for PreviewTextareaHostView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for PreviewTextareaHostView {}
