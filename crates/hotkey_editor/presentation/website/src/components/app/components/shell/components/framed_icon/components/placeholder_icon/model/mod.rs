use super::view::PlaceholderIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PlaceholderIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&PlaceholderIconView> for PlaceholderIconModel {
    fn from(view: &PlaceholderIconView) -> Self {
        let PlaceholderIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for PlaceholderIconModel {
    type Layer = PresentationLayer;
}

impl Model for PlaceholderIconModel {
    type View = PlaceholderIconView;
}
