use super::view::HelpTermView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HelpTermModel {
    pub term: String,
}

impl From<&HelpTermView> for HelpTermModel {
    fn from(view: &HelpTermView) -> Self {
        let HelpTermView { term } = view.clone();
        Self { term }
    }
}

impl Layer for HelpTermModel {
    type Layer = PresentationLayer;
}

impl Model for HelpTermModel {
    type View = HelpTermView;
}
