use super::view::FramedTileIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FramedTileIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&FramedTileIconView> for FramedTileIconModel {
    fn from(view: &FramedTileIconView) -> Self {
        let FramedTileIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for FramedTileIconModel {
    type Layer = PresentationLayer;
}

impl Model for FramedTileIconModel {
    type View = FramedTileIconView;
}
