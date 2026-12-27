use super::view::EditorTabsBarView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct EditorTabsBarModel;

impl From<&EditorTabsBarView> for EditorTabsBarModel {
    fn from(_view: &EditorTabsBarView) -> Self {
        Self
    }
}

impl Layer for EditorTabsBarModel {
    type Layer = PresentationLayer;
}

impl Model for EditorTabsBarModel {
    type View = EditorTabsBarView;
}

impl ddd::Layered for EditorTabsBarModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for EditorTabsBarModel {
    type View = EditorTabsBarView;
}
