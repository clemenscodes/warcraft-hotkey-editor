use super::view::HeroLevelOptionView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HeroLevelOptionModel {
    pub level_index: u32,
    pub close_handler: EventHandler<()>,
}

impl From<&HeroLevelOptionView> for HeroLevelOptionModel {
    fn from(view: &HeroLevelOptionView) -> Self {
        let HeroLevelOptionView {
            level_index,
            close_handler,
        } = view.clone();
        Self {
            level_index,
            close_handler,
        }
    }
}

impl Layer for HeroLevelOptionModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelOptionModel {
    type View = HeroLevelOptionView;
}
