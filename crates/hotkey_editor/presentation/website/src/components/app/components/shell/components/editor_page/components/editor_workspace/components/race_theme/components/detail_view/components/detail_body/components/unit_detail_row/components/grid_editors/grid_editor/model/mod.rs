use super::view::GridEditorView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::GridBehavior;

#[derive(Clone, PartialEq)]
pub struct GridEditorModel {
    pub(crate) behavior: GridBehavior,
    pub(crate) configuration: GridEditorView,
}

impl From<&GridEditorView> for GridEditorModel {
    fn from(view: &GridEditorView) -> Self {
        let behavior = view.behavior;
        let configuration = view.clone();
        Self {
            behavior,
            configuration,
        }
    }
}

impl Layer for GridEditorModel {
    type Layer = PresentationLayer;
}

impl Model for GridEditorModel {
    type View = GridEditorView;
}
