use super::view::ActiveHeroLevelOptionView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveHeroLevelOptionModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ActiveHeroLevelOptionView> for ActiveHeroLevelOptionModel {
    fn from(view: &ActiveHeroLevelOptionView) -> Self {
        let ActiveHeroLevelOptionView {
            label,
            click_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
        }
    }
}

impl Layer for ActiveHeroLevelOptionModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveHeroLevelOptionModel {
    type View = ActiveHeroLevelOptionView;
}
