use super::view::ActiveHeroLevelOptionView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveHeroLevelOptionModel {
    #[props(into)]
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ActiveHeroLevelOptionView> for ActiveHeroLevelOptionModel {
    fn from(view: &ActiveHeroLevelOptionView) -> Self {
        let ActiveHeroLevelOptionView { label, onclick } = view.clone();
        Self { label, onclick }
    }
}

impl Layer for ActiveHeroLevelOptionModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveHeroLevelOptionModel {
    type View = ActiveHeroLevelOptionView;
}
