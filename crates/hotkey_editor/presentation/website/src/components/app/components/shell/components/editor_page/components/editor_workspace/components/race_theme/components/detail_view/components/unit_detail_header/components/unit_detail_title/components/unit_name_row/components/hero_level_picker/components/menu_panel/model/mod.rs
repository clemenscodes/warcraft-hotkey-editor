use super::view::MenuPanelView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MenuPanelModel {
    pub close_handler: EventHandler<()>,
}

impl From<&MenuPanelView> for MenuPanelModel {
    fn from(view: &MenuPanelView) -> Self {
        let MenuPanelView { close_handler } = view.clone();
        Self { close_handler }
    }
}

impl Layer for MenuPanelModel {
    type Layer = PresentationLayer;
}

impl Model for MenuPanelModel {
    type View = MenuPanelView;
}
