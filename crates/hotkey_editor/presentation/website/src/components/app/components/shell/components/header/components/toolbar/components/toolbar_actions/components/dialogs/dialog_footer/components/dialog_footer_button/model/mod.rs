use super::view::DialogFooterButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DialogFooterButtonModel {
    pub click_handler: EventHandler<MouseEvent>,
    pub label: String,
}

impl From<&DialogFooterButtonView> for DialogFooterButtonModel {
    fn from(view: &DialogFooterButtonView) -> Self {
        let DialogFooterButtonView {
            click_handler,
            label,
        } = view.clone();
        Self {
            click_handler,
            label,
        }
    }
}

impl Layer for DialogFooterButtonModel {
    type Layer = PresentationLayer;
}

impl Model for DialogFooterButtonModel {
    type View = DialogFooterButtonView;
}
