use super::view::AnchorColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AnchorColumnModel {
    pub move_view: MoveView,
}

impl From<&AnchorColumnView> for AnchorColumnModel {
    fn from(view: &AnchorColumnView) -> Self {
        let AnchorColumnView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for AnchorColumnModel {
    type Layer = PresentationLayer;
}

impl Model for AnchorColumnModel {
    type View = AnchorColumnView;
}
