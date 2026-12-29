use super::view::DialogFooterView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DialogFooterModel {
    pub label: &'static str,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&DialogFooterView> for DialogFooterModel {
    fn from(view: &DialogFooterView) -> Self {
        let DialogFooterView {
            label,
            click_handler,
        } = view.clone();
        Self {
            label,
            click_handler,
        }
    }
}

impl Layer for DialogFooterModel {
    type Layer = PresentationLayer;
}

impl Model for DialogFooterModel {
    type View = DialogFooterView;
}
