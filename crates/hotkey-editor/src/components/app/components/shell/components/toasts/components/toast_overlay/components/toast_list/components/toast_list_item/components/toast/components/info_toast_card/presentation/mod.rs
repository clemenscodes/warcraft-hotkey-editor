use super::model::InfoToastCardModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub struct InfoToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) id: usize,
}

impl From<&InfoToastCardModel> for InfoToastCardPresentation {
    fn from(model: &InfoToastCardModel) -> Self {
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

impl Layer for InfoToastCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for InfoToastCardPresentation {
    type Model = InfoToastCardModel;
}
