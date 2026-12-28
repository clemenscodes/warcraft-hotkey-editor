use super::view::PlainIconView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct PlainIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&PlainIconView> for PlainIconModel {
    fn from(view: &PlainIconView) -> Self {
        let PlainIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for PlainIconModel {
    type Layer = PresentationLayer;
}

impl Model for PlainIconModel {
    type View = PlainIconView;
}
