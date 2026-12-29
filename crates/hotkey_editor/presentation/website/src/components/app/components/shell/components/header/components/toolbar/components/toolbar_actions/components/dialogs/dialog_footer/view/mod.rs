use super::DialogFooter;
use browser_application::frame::Region;
use dioxus::prelude::{Element, EventHandler, MouseEvent, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct DialogFooterView {
    pub label: &'static str,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for DialogFooterView {
    type Layer = PresentationLayer;
}

impl View for DialogFooterView {}

impl Region for DialogFooterView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let label = self.label;
        let click_handler = self.click_handler;
        rsx! {
            DialogFooter {
                label,
                click_handler,
            }
        }
    }
}
