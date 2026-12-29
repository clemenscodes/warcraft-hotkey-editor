use super::components::template_card::TemplateCardView;
use super::view::TemplatesDialogBodyView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TemplatesDialogBodyModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&TemplatesDialogBodyView> for TemplatesDialogBodyModel {
    fn from(view: &TemplatesDialogBodyView) -> Self {
        let TemplatesDialogBodyView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for TemplatesDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatesDialogBodyModel {
    type View = TemplatesDialogBodyView;
}
