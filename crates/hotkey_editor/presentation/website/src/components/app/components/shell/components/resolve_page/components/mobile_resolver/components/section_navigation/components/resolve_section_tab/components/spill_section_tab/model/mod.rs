use super::view::SpillSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SpillSectionTabModel {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&SpillSectionTabView> for SpillSectionTabModel {
    fn from(view: &SpillSectionTabView) -> Self {
        let SpillSectionTabView {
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

impl Layer for SpillSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for SpillSectionTabModel {
    type View = SpillSectionTabView;
}
