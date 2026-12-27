use super::view::InactiveCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InactiveCategoryTabModel {
    pub label: String,
    pub on_click: EventHandler<MouseEvent>,
}

impl From<&InactiveCategoryTabView> for InactiveCategoryTabModel {
    fn from(view: &InactiveCategoryTabView) -> Self {
        let InactiveCategoryTabView { label, on_click } = view.clone();
        Self { label, on_click }
    }
}

impl Layer for InactiveCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for InactiveCategoryTabModel {
    type View = InactiveCategoryTabView;
}
