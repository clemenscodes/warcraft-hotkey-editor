use super::view::DialogCloseView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DialogCloseModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&DialogCloseView> for DialogCloseModel {
    fn from(view: &DialogCloseView) -> Self {
        let DialogCloseView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for DialogCloseModel {
    type Layer = PresentationLayer;
}

impl Model for DialogCloseModel {
    type View = DialogCloseView;
}
