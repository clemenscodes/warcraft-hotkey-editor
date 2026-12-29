use super::view::CollisionCountView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionCountModel {
    pub count: usize,
}

impl From<&CollisionCountView> for CollisionCountModel {
    fn from(view: &CollisionCountView) -> Self {
        let CollisionCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for CollisionCountModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionCountModel {
    type View = CollisionCountView;
}
