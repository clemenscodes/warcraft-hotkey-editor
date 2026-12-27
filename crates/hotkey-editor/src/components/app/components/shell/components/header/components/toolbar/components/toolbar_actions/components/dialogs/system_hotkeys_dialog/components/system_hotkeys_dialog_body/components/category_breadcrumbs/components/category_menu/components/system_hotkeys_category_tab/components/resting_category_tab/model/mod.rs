use super::view::RestingCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RestingCategoryTabModel {
    pub label: String,
    pub on_click: EventHandler<MouseEvent>,
}

impl From<&RestingCategoryTabView> for RestingCategoryTabModel {
    fn from(view: &RestingCategoryTabView) -> Self {
        let RestingCategoryTabView { label, on_click } = view.clone();
        Self { label, on_click }
    }
}

impl Layer for RestingCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for RestingCategoryTabModel {
    type View = RestingCategoryTabView;
}
