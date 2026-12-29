use super::view::MoveCardView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MoveCardModel {
    pub move_view: MoveView,
}

impl From<&MoveCardView> for MoveCardModel {
    fn from(view: &MoveCardView) -> Self {
        let MoveCardView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for MoveCardModel {
    type Layer = PresentationLayer;
}

impl Model for MoveCardModel {
    type View = MoveCardView;
}
