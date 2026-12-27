use super::view::PopoverInactiveCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PopoverInactiveCategoryTabModel {
    pub label: String,
    pub on_click: EventHandler<MouseEvent>,
}

impl From<&PopoverInactiveCategoryTabView> for PopoverInactiveCategoryTabModel {
    fn from(view: &PopoverInactiveCategoryTabView) -> Self {
        let PopoverInactiveCategoryTabView { label, on_click } = view.clone();
        Self { label, on_click }
    }
}

impl Layer for PopoverInactiveCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for PopoverInactiveCategoryTabModel {
    type View = PopoverInactiveCategoryTabView;
}
