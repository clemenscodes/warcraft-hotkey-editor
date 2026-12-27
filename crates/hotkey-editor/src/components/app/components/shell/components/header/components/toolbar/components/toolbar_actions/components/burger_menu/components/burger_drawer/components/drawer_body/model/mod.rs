use super::view::DrawerBodyView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DrawerBodyModel {
    pub on_close: EventHandler<()>,
}

impl From<&DrawerBodyView> for DrawerBodyModel {
    fn from(view: &DrawerBodyView) -> Self {
        let DrawerBodyView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for DrawerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for DrawerBodyModel {
    type View = DrawerBodyView;
}
