use super::view::PlainMoveNameView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct PlainMoveNameModel {
    pub text: String,
}

impl From<&PlainMoveNameView> for PlainMoveNameModel {
    fn from(view: &PlainMoveNameView) -> Self {
        let PlainMoveNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for PlainMoveNameModel {
    type Layer = PresentationLayer;
}

impl Model for PlainMoveNameModel {
    type View = PlainMoveNameView;
}
