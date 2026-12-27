use super::model::SuccessToastCardModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub struct SuccessToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) id: usize,
}

impl From<&SuccessToastCardModel> for SuccessToastCardPresentation {
    fn from(model: &SuccessToastCardModel) -> Self {
        let title = model.record.title().to_string();
        let description = model.record.description();
        let id = model.record.id();
        Self {
            title,
            description,
            id,
        }
    }
}

impl Layer for SuccessToastCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for SuccessToastCardPresentation {
    type Model = SuccessToastCardModel;
}
