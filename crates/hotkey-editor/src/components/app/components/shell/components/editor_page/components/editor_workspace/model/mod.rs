use super::view::EditorWorkspaceView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct EditorWorkspaceModel;

impl From<&EditorWorkspaceView> for EditorWorkspaceModel {
    fn from(_view: &EditorWorkspaceView) -> Self {
        Self
    }
}

impl Layer for EditorWorkspaceModel {
    type Layer = PresentationLayer;
}

impl Model for EditorWorkspaceModel {
    type View = EditorWorkspaceView;
}

impl ddd::Layered for EditorWorkspaceModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for EditorWorkspaceModel {
    type View = EditorWorkspaceView;
}
