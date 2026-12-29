use super::view::CardGlowIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CardGlowIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&CardGlowIconView> for CardGlowIconModel {
    fn from(view: &CardGlowIconView) -> Self {
        let CardGlowIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for CardGlowIconModel {
    type Layer = PresentationLayer;
}

impl Model for CardGlowIconModel {
    type View = CardGlowIconView;
}
