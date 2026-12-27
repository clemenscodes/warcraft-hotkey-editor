use super::view::FightSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FightSectionTabModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&FightSectionTabView> for FightSectionTabModel {
    fn from(view: &FightSectionTabView) -> Self {
        let FightSectionTabView {
            label,
            count,
            active,
            onclick,
        } = view.clone();
        Self {
            label,
            count,
            active,
            onclick,
        }
    }
}

impl Layer for FightSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for FightSectionTabModel {
    type View = FightSectionTabView;
}
