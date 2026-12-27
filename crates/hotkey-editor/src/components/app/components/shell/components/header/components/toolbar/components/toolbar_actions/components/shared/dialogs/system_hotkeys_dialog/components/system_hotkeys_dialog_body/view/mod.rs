use super::SystemHotkeysDialogBody;
use super::model::SystemHotkeysDialogBodyModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct SystemHotkeysDialogBodyView;

impl Layer for SystemHotkeysDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysDialogBodyView {}

impl Render for SystemHotkeysDialogBodyView {
    type Model = SystemHotkeysDialogBodyModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            SystemHotkeysDialogBody {}
        }
    }
}

impl ddd::Layered for SystemHotkeysDialogBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for SystemHotkeysDialogBodyView {}
