use dioxus::prelude::Props;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::outline::ConflictCardModel;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct FramePanelView {
    pub(crate) model: ConflictCardModel,
}

impl Layer for FramePanelView {
    type Layer = PresentationLayer;
}

impl View for FramePanelView {}
