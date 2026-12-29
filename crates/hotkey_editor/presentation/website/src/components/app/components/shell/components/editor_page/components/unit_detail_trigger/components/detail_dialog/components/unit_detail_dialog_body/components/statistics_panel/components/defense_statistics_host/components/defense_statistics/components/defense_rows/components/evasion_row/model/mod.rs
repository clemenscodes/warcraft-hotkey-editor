use super::view::EvasionRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::Evasion;

#[derive(Clone, PartialEq)]
pub struct EvasionRowModel {
    pub value: Evasion,
}

impl From<&EvasionRowView> for EvasionRowModel {
    fn from(view: &EvasionRowView) -> Self {
        let EvasionRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for EvasionRowModel {
    type Layer = PresentationLayer;
}

impl Model for EvasionRowModel {
    type View = EvasionRowView;
}
