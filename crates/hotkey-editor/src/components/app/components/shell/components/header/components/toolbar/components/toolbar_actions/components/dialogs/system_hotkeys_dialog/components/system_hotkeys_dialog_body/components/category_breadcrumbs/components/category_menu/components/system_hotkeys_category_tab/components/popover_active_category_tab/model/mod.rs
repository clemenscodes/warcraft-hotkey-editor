use super::view::PopoverActiveCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PopoverActiveCategoryTabModel {
    pub label: String,
    pub on_click: EventHandler<MouseEvent>,
}

impl From<&PopoverActiveCategoryTabView> for PopoverActiveCategoryTabModel {
    fn from(view: &PopoverActiveCategoryTabView) -> Self {
        let PopoverActiveCategoryTabView { label, on_click } = view.clone();
        Self { label, on_click }
    }
}

impl Layer for PopoverActiveCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for PopoverActiveCategoryTabModel {
    type View = PopoverActiveCategoryTabView;
}
