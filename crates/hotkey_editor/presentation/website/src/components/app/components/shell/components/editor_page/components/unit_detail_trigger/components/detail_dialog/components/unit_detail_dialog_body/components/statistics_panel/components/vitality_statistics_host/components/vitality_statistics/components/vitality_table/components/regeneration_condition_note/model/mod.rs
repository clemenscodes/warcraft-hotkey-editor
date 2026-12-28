use super::view::RegenerationConditionNoteView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;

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
