use super::view::RestingCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct RestingCategoryTabModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&RestingCategoryTabView> for RestingCategoryTabModel {
    fn from(view: &RestingCategoryTabView) -> Self {
        let RestingCategoryTabView {
            label,
            click_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
        }
    }
}

impl Layer for RestingCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for RestingCategoryTabModel {
    type View = RestingCategoryTabView;
}
