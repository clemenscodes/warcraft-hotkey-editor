use super::view::FightSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FightSectionTabModel {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&FightSectionTabView> for FightSectionTabModel {
    fn from(view: &FightSectionTabView) -> Self {
        let FightSectionTabView {
            label,
            count,
            activity,
            click_handler,
        } = view.clone();
        Self {
            label,
            count,
            activity,
            click_handler,
        }
    }
}

impl Layer for FightSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for FightSectionTabModel {
    type View = FightSectionTabView;
}
