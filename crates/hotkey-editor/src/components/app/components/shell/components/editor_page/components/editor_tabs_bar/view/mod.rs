use super::EditorTabsBar;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct EditorTabsBarView;

impl Layer for EditorTabsBarView {
    type Layer = PresentationLayer;
}

impl View for EditorTabsBarView {}

impl Region for EditorTabsBarView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            EditorTabsBar {}
        }
    }
}
