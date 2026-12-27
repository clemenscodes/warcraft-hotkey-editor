use super::DialogFooter;
use super::model::DialogFooterModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct DialogFooterView {
    pub label: &'static str,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for DialogFooterView {
    type Layer = PresentationLayer;
}

impl View for DialogFooterView {}

impl Render for DialogFooterView {
    type Model = DialogFooterModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        let label = self.label;
        let onclick = self.onclick;
        rsx! {
            DialogFooter {
                label,
                onclick,
            }
        }
    }
}

impl ddd::Layered for DialogFooterView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for DialogFooterView {}
