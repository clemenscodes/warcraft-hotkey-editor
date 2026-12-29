use super::view::ActiveCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveCategoryTabModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ActiveCategoryTabView> for ActiveCategoryTabModel {
    fn from(view: &ActiveCategoryTabView) -> Self {
        let ActiveCategoryTabView {
            label,
            click_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
        }
    }
}

impl Layer for ActiveCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveCategoryTabModel {
    type View = ActiveCategoryTabView;
}
