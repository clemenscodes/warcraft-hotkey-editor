use super::view::ActiveCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveCategoryTabModel {
    pub label: String,
    pub on_click: EventHandler<MouseEvent>,
}

impl From<&ActiveCategoryTabView> for ActiveCategoryTabModel {
    fn from(view: &ActiveCategoryTabView) -> Self {
        let ActiveCategoryTabView { label, on_click } = view.clone();
        Self { label, on_click }
    }
}

impl Layer for ActiveCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveCategoryTabModel {
    type View = ActiveCategoryTabView;
}
