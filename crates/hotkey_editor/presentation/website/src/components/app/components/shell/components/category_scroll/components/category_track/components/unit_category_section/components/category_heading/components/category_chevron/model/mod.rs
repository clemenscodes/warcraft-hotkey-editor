use super::view::CategoryChevronView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CategoryChevronModel {
    pub collapse_state: bool,
}

impl From<&CategoryChevronView> for CategoryChevronModel {
    fn from(view: &CategoryChevronView) -> Self {
        let CategoryChevronView { collapse_state } = view.clone();
        Self { collapse_state }
    }
}

impl Layer for CategoryChevronModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryChevronModel {
    type View = CategoryChevronView;
}
