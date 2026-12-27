use super::DialogFooter;
use browser_application::frame::Region;
use dioxus::prelude::{Element, EventHandler, MouseEvent, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct DialogFooterView {
    pub label: &'static str,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for DialogFooterView {
    type Layer = PresentationLayer;
}

impl View for DialogFooterView {}

impl Region for DialogFooterView {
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
