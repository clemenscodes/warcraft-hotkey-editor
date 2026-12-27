use super::view::RegenConditionNoteView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::HitPointsRegen;

#[derive(Props, Clone, PartialEq)]
pub struct RegenConditionNoteModel {
    pub regen: HitPointsRegen,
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
