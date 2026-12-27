use super::view::MenuPanelView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MenuPanelModel {
    pub on_close: EventHandler<()>,
}

impl From<&MenuPanelView> for MenuPanelModel {
    fn from(view: &MenuPanelView) -> Self {
        let MenuPanelView { on_close } = view.clone();
        Self { on_close }
    }
}

impl Layer for MenuPanelModel {
    type Layer = PresentationLayer;
}

impl Model for MenuPanelModel {
    type View = MenuPanelView;
}
