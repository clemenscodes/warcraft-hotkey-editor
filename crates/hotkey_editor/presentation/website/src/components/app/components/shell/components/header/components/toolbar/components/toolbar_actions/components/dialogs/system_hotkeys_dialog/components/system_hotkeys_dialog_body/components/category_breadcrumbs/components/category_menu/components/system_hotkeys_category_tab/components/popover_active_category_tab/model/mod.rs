use super::view::PopoverActiveCategoryTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PopoverActiveCategoryTabModel {
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&PopoverActiveCategoryTabView> for PopoverActiveCategoryTabModel {
    fn from(view: &PopoverActiveCategoryTabView) -> Self {
        let PopoverActiveCategoryTabView {
            label,
            click_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
        }
    }
}

impl Layer for PopoverActiveCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for PopoverActiveCategoryTabModel {
    type View = PopoverActiveCategoryTabView;
}
