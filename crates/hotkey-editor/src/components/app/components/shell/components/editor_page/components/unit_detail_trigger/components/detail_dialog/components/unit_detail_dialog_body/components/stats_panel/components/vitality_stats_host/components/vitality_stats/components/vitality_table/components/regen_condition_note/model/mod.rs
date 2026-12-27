use super::view::RegenConditionNoteView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct RegenConditionNoteModel {
    pub regen: HitPointRegeneration,
}

impl From<&RegenConditionNoteView> for RegenConditionNoteModel {
    fn from(view: &RegenConditionNoteView) -> Self {
        let RegenConditionNoteView { regen } = view.clone();
        Self { regen }
    }
}

impl Layer for RegenConditionNoteModel {
    type Layer = PresentationLayer;
}

impl Model for RegenConditionNoteModel {
    type View = RegenConditionNoteView;
}
