use super::view::KindLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct KindLabelModel {
    pub text: String,
}

impl From<&KindLabelView> for KindLabelModel {
    fn from(view: &KindLabelView) -> Self {
        let KindLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for KindLabelModel {
    type Layer = PresentationLayer;
}

impl Model for KindLabelModel {
    type View = KindLabelView;
}
