use super::EditorTabsBar;
use super::model::EditorTabsBarModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct EditorTabsBarView;

impl Layer for EditorTabsBarView {
    type Layer = PresentationLayer;
}

impl View for EditorTabsBarView {}

impl Render for EditorTabsBarView {
    type Model = EditorTabsBarModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            EditorTabsBar {}
        }
    }
}

impl ddd::Layered for EditorTabsBarView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for EditorTabsBarView {}
