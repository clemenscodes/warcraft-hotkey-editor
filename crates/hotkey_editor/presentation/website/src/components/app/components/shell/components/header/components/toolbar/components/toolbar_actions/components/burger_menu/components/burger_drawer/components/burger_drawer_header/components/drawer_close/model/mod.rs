use super::view::DrawerCloseView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DrawerCloseModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&DrawerCloseView> for DrawerCloseModel {
    fn from(view: &DrawerCloseView) -> Self {
        let DrawerCloseView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for DrawerCloseModel {
    type Layer = PresentationLayer;
}

impl Model for DrawerCloseModel {
    type View = DrawerCloseView;
}
