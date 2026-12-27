use super::view::HeroLevelMenuView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelMenuModel {
    pub on_close: EventHandler<()>,
}

impl From<&HeroLevelMenuView> for HeroLevelMenuModel {
    fn from(view: &HeroLevelMenuView) -> Self {
        let HeroLevelMenuView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for HeroLevelMenuModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelMenuModel {
    type View = HeroLevelMenuView;
}
