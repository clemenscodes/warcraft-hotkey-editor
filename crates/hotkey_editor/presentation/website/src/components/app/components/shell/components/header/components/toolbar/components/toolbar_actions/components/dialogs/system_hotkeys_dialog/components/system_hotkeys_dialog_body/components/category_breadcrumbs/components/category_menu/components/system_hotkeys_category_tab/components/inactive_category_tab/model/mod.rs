use super::view::InactiveCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InactiveCategoryTabModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&InactiveCategoryTabView> for InactiveCategoryTabModel {
    fn from(view: &InactiveCategoryTabView) -> Self {
        let InactiveCategoryTabView {
            label,
            click_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
        }
    }
}

impl Layer for InactiveCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for InactiveCategoryTabModel {
    type View = InactiveCategoryTabView;
}
