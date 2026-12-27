use super::view::IdleHeroLevelOptionView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IdleHeroLevelOptionModel {
    #[props(into)]
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&IdleHeroLevelOptionView> for IdleHeroLevelOptionModel {
    fn from(view: &IdleHeroLevelOptionView) -> Self {
        let IdleHeroLevelOptionView { label, onclick } = view.clone();
        Self { label, onclick }
    }
}

impl Layer for IdleHeroLevelOptionModel {
    type Layer = PresentationLayer;
}

impl Model for IdleHeroLevelOptionModel {
    type View = IdleHeroLevelOptionView;
}
