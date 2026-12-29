use super::view::IdleHeroLevelOptionView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct IdleHeroLevelOptionModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&IdleHeroLevelOptionView> for IdleHeroLevelOptionModel {
    fn from(view: &IdleHeroLevelOptionView) -> Self {
        let IdleHeroLevelOptionView {
            label,
            click_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
        }
    }
}

impl Layer for IdleHeroLevelOptionModel {
    type Layer = PresentationLayer;
}

impl Model for IdleHeroLevelOptionModel {
    type View = IdleHeroLevelOptionView;
}
