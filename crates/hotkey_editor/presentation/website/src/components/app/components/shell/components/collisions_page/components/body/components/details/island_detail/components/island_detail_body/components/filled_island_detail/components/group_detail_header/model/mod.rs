use super::view::GroupDetailHeaderView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct GroupDetailHeaderModel {
    pub coordinate: Coordinate,
    pub count: usize,
}

impl From<&GroupDetailHeaderView> for GroupDetailHeaderModel {
    fn from(view: &GroupDetailHeaderView) -> Self {
        let GroupDetailHeaderView { coordinate, count } = view.clone();
        Self { coordinate, count }
    }
}

impl Layer for GroupDetailHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for GroupDetailHeaderModel {
    type View = GroupDetailHeaderView;
}
