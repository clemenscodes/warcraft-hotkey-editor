use super::view::TileGlowIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TileGlowIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&TileGlowIconView> for TileGlowIconModel {
    fn from(view: &TileGlowIconView) -> Self {
        let TileGlowIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for TileGlowIconModel {
    type Layer = PresentationLayer;
}

impl Model for TileGlowIconModel {
    type View = TileGlowIconView;
}
