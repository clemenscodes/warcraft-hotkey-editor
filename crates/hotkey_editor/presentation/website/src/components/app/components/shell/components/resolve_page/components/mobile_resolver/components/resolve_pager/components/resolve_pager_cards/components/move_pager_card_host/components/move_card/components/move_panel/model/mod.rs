use super::view::MovePanelView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MovePanelModel {
    pub move_view: MoveView,
}

impl From<&MovePanelView> for MovePanelModel {
    fn from(view: &MovePanelView) -> Self {
        let MovePanelView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for MovePanelModel {
    type Layer = PresentationLayer;
}

impl Model for MovePanelModel {
    type View = MovePanelView;
}
