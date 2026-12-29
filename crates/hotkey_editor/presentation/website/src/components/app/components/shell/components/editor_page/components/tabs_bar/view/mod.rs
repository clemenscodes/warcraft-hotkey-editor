use super::TabsBar;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct TabsBarView;

impl Layer for TabsBarView {
    type Layer = PresentationLayer;
}

impl View for TabsBarView {}

impl Region for TabsBarView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            TabsBar {}
        }
    }
}
