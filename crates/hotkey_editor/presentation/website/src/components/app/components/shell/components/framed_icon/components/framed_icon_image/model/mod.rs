use super::view::FramedIconImageView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FramedIconImageModel {
    pub source: String,
    pub alternative: String,
}

impl From<&FramedIconImageView> for FramedIconImageModel {
    fn from(view: &FramedIconImageView) -> Self {
        let FramedIconImageView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for FramedIconImageModel {
    type Layer = PresentationLayer;
}

impl Model for FramedIconImageModel {
    type View = FramedIconImageView;
}
