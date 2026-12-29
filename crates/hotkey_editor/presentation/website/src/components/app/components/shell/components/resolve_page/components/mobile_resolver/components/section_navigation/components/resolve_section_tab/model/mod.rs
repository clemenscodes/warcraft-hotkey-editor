use super::view::ResolveSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ResolveSectionTabModel {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ResolveSectionTabView> for ResolveSectionTabModel {
    fn from(view: &ResolveSectionTabView) -> Self {
        let ResolveSectionTabView {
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

impl Layer for ResolveSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveSectionTabModel {
    type View = ResolveSectionTabView;
}
