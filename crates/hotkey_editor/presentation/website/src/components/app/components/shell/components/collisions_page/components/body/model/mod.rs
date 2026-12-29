use super::view::BodyView;
use super::view::ContentModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct BodyModel {
    pub content: ContentModel,
}

impl From<&BodyView> for BodyModel {
    fn from(view: &BodyView) -> Self {
        let BodyView { content } = view.clone();
        Self { content }
    }
}

impl Layer for BodyModel {
    type Layer = PresentationLayer;
}

impl Model for BodyModel {
    type View = BodyView;
}
