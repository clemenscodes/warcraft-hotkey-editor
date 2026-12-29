use super::view::FollowerIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FollowerIconModel {
    pub source: String,
    pub alternative: String,
}

impl From<&FollowerIconView> for FollowerIconModel {
    fn from(view: &FollowerIconView) -> Self {
        let FollowerIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for FollowerIconModel {
    type Layer = PresentationLayer;
}

impl Model for FollowerIconModel {
    type View = FollowerIconView;
}
