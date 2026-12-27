use super::model::ErrorToastCardModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub struct ErrorToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) id: usize,
}

impl From<&ErrorToastCardModel> for ErrorToastCardPresentation {
    fn from(model: &ErrorToastCardModel) -> Self {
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

impl Layer for ErrorToastCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ErrorToastCardPresentation {
    type Model = ErrorToastCardModel;
}
