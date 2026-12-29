use super::view::MatchupRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::DefenseType;

#[derive(Clone, PartialEq)]
pub struct MatchupRowModel {
    pub defense_type: DefenseType,
}

impl From<&MatchupRowView> for MatchupRowModel {
    fn from(view: &MatchupRowView) -> Self {
        let MatchupRowView { defense_type } = view.clone();
        Self { defense_type }
    }
}

impl Layer for MatchupRowModel {
    type Layer = PresentationLayer;
}

impl Model for MatchupRowModel {
    type View = MatchupRowView;
}
