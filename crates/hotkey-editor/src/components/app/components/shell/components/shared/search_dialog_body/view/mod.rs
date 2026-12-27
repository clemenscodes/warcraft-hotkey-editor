use super::SearchDialogBody;
use super::model::SearchDialogBodyModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct SearchDialogBodyView {}

impl Layer for SearchDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for SearchDialogBodyView {}

impl Render for SearchDialogBodyView {
    type Model = SearchDialogBodyModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            SearchDialogBody {}
        }
    }
}

impl ddd::Layered for SearchDialogBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for SearchDialogBodyView {}
