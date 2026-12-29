use super::model::InformationToastCardModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use toast_application::toast::identifier::Identifier;

pub struct InformationToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) identity: Identifier,
}

impl From<&InformationToastCardModel> for InformationToastCardPresentation {
    fn from(model: &InformationToastCardModel) -> Self {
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

impl Layer for InformationToastCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for InformationToastCardPresentation {
    type Model = InformationToastCardModel;
}
