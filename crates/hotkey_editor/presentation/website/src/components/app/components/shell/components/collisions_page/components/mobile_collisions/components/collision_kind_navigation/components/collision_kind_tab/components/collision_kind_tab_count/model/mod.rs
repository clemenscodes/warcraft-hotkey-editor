use super::view::CollisionKindTabCountView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionKindTabCountModel {
    pub count: usize,
}

impl From<&CollisionKindTabCountView> for CollisionKindTabCountModel {
    fn from(view: &CollisionKindTabCountView) -> Self {
        let CollisionKindTabCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for CollisionKindTabCountModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionKindTabCountModel {
    type View = CollisionKindTabCountView;
}
