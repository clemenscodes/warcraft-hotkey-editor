use super::view::HeroLevelOptionView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelOptionModel {
    pub level_index: u32,
    pub on_close: EventHandler<()>,
}

impl From<&HeroLevelOptionView> for HeroLevelOptionModel {
    fn from(view: &HeroLevelOptionView) -> Self {
        let HeroLevelOptionView {
            level_index,
            on_close,
        } = view.clone();
        Self {
            level_index,
            on_close,
        }
    }
}

impl Layer for HeroLevelOptionModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelOptionModel {
    type View = HeroLevelOptionView;
}
