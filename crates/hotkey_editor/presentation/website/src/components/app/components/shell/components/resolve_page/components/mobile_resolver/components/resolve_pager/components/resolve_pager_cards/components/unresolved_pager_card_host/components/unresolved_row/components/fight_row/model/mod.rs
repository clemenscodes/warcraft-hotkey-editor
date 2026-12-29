use super::view::FightRowView;
use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FightRowModel {
    pub unresolved_view: UnresolvedView,
}

impl From<&FightRowView> for FightRowModel {
    fn from(view: &FightRowView) -> Self {
        let FightRowView { unresolved_view } = view.clone();
        Self { unresolved_view }
    }
}

impl Layer for FightRowModel {
    type Layer = PresentationLayer;
}

impl Model for FightRowModel {
    type View = FightRowView;
}
