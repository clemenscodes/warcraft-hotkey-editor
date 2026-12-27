use super::EditorWorkspace;
use super::model::EditorWorkspaceModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct EditorWorkspaceView;

impl Layer for EditorWorkspaceView {
    type Layer = PresentationLayer;
}

impl View for EditorWorkspaceView {}

impl Render for EditorWorkspaceView {
    type Model = EditorWorkspaceModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {
            EditorWorkspace {}
        }
    }
}

impl ddd::Layered for EditorWorkspaceView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for EditorWorkspaceView {}
