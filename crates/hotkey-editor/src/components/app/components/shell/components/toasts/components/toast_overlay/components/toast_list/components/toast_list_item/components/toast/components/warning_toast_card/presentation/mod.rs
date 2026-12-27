use super::model::WarningToastCardModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub struct WarningToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) id: usize,
}

impl From<&WarningToastCardModel> for WarningToastCardPresentation {
    fn from(model: &WarningToastCardModel) -> Self {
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

impl Layer for WarningToastCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for WarningToastCardPresentation {
    type Model = WarningToastCardModel;
}
