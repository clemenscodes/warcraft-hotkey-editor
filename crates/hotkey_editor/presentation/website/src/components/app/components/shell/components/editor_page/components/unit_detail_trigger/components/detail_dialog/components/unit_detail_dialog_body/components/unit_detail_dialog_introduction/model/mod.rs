use super::view::UnitDetailDialogIntroductionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitDetailDialogIntroductionModel {
    pub portrait_address: Option<String>,
    pub description_text: String,
}

impl From<&UnitDetailDialogIntroductionView> for UnitDetailDialogIntroductionModel {
    fn from(view: &UnitDetailDialogIntroductionView) -> Self {
        let UnitDetailDialogIntroductionView {
            portrait_address,
            description_text,
        } = view.clone();
        Self {
            portrait_address,
            description_text,
        }
    }
}

impl Layer for UnitDetailDialogIntroductionModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailDialogIntroductionModel {
    type View = UnitDetailDialogIntroductionView;
}
