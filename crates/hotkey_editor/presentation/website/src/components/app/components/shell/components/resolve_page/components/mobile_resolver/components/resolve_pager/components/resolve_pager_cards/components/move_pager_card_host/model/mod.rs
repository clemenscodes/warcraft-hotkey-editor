use super::view::MovePagerCardHostView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MovePagerCardHostModel {
    pub move_view: MoveView,
}

impl From<&MovePagerCardHostView> for MovePagerCardHostModel {
    fn from(view: &MovePagerCardHostView) -> Self {
        let MovePagerCardHostView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for MovePagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for MovePagerCardHostModel {
    type View = MovePagerCardHostView;
}
