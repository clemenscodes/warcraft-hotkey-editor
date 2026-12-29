use super::view::RegenerationConditionNoteView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;

#[derive(Clone, PartialEq)]
pub struct RegenerationConditionNoteModel {
    pub regeneration: HitPointRegeneration,
}

impl From<&RegenerationConditionNoteView> for RegenerationConditionNoteModel {
    fn from(view: &RegenerationConditionNoteView) -> Self {
        let RegenerationConditionNoteView { regeneration } = view.clone();
        Self { regeneration }
    }
}

impl Layer for RegenerationConditionNoteModel {
    type Layer = PresentationLayer;
}

impl Model for RegenerationConditionNoteModel {
    type View = RegenerationConditionNoteView;
}
