use super::model::WarningToastCardModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use toast_application::toast::identifier::Identifier;

pub struct WarningToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) identity: Identifier,
}

impl From<&WarningToastCardModel> for WarningToastCardPresentation {
    fn from(model: &WarningToastCardModel) -> Self {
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

impl Layer for WarningToastCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for WarningToastCardPresentation {
    type Model = WarningToastCardModel;
}
