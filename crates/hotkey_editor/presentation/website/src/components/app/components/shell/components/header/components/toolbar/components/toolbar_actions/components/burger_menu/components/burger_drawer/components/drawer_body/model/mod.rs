use super::view::DrawerBodyView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct DrawerBodyModel {
    pub close_handler: EventHandler<()>,
}

impl From<&DrawerBodyView> for DrawerBodyModel {
    fn from(view: &DrawerBodyView) -> Self {
        let DrawerBodyView { close_handler } = view.clone();
        Self { close_handler }
    }
}

impl Layer for DrawerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for DrawerBodyModel {
    type View = DrawerBodyView;
}
