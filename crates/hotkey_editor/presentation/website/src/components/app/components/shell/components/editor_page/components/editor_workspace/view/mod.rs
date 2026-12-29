use super::EditorWorkspace;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct EditorWorkspaceView;

impl Layer for EditorWorkspaceView {
    type Layer = PresentationLayer;
}

impl View for EditorWorkspaceView {}

impl Region for EditorWorkspaceView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            EditorWorkspace {}
        }
    }
}
