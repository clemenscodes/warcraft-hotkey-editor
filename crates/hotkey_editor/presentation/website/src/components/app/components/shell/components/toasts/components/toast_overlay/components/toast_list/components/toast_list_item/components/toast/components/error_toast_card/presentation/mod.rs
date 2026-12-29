use super::model::ErrorToastCardModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use toast_application::toast::identifier::Identifier;

pub struct ErrorToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) identity: Identifier,
}

impl From<&ErrorToastCardModel> for ErrorToastCardPresentation {
    fn from(model: &ErrorToastCardModel) -> Self {
        let title = model.record.title().to_string();
        let description = model.record.maybe_description().map(str::to_string);
        let identity = model.record.identifier();
        Self {
            title,
            description,
            identity,
        }
    }
}

impl Layer for ErrorToastCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ErrorToastCardPresentation {
    type Model = ErrorToastCardModel;
}
