use super::view::InformationDialogBodyView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct InformationDialogBodyModel {
    pub introduction: &'static str,
    pub caution: Option<&'static str>,
}

impl From<&InformationDialogBodyView> for InformationDialogBodyModel {
    fn from(view: &InformationDialogBodyView) -> Self {
        let InformationDialogBodyView {
            introduction,
            caution,
        } = view.clone();
        Self {
            introduction,
            caution,
        }
    }
}

impl Layer for InformationDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for InformationDialogBodyModel {
    type View = InformationDialogBodyView;
}
