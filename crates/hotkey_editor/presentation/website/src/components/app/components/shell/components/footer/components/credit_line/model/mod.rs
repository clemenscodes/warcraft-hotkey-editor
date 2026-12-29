use super::view::CreditLineView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CreditLineModel {
    pub leading_text: &'static str,
    pub tail: &'static str,
    pub heart: &'static str,
}

impl From<&CreditLineView> for CreditLineModel {
    fn from(view: &CreditLineView) -> Self {
        let CreditLineView {
            leading_text,
            tail,
            heart,
        } = view.clone();
        Self {
            leading_text,
            tail,
            heart,
        }
    }
}

impl Layer for CreditLineModel {
    type Layer = PresentationLayer;
}

impl Model for CreditLineModel {
    type View = CreditLineView;
}
