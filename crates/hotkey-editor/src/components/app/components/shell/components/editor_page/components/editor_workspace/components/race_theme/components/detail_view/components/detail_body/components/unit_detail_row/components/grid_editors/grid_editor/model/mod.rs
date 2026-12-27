use super::view::GridEditorView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::grid::GridBehavior;

#[derive(Props, Clone, PartialEq)]
pub struct GridEditorModel {
    #[props(default)]
    pub(crate) behavior: GridBehavior,
    pub(crate) config: GridEditorView,
}

impl From<&GridEditorView> for GridEditorModel {
    fn from(config: &GridEditorView) -> Self {
        let behavior = GridBehavior::default();
        let config = config.clone();
        Self { behavior, config }
    }
}

impl Layer for GridEditorModel {
    type Layer = PresentationLayer;
}

impl Model for GridEditorModel {
    type View = GridEditorView;
}
