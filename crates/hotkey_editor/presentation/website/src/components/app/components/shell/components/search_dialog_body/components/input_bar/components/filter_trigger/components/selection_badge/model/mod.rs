use super::view::SelectionBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SelectionBadgeModel {
    pub count: usize,
}

impl From<&SelectionBadgeView> for SelectionBadgeModel {
    fn from(view: &SelectionBadgeView) -> Self {
        let SelectionBadgeView { count } = view.clone();
        Self { count }
    }
}

impl Layer for SelectionBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for SelectionBadgeModel {
    type View = SelectionBadgeView;
}
