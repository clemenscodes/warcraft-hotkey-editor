use super::view::FightColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FightColumnModel {
    pub move_view: MoveView,
}

impl From<&FightColumnView> for FightColumnModel {
    fn from(view: &FightColumnView) -> Self {
        let FightColumnView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for FightColumnModel {
    type Layer = PresentationLayer;
}

impl Model for FightColumnModel {
    type View = FightColumnView;
}
