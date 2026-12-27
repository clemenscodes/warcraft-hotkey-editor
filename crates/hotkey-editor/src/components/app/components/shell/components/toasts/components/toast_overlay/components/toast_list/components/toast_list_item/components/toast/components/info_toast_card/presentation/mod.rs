use super::model::InfoToastCardModel;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use toast_application::toast::identifier::Identifier;

pub struct InfoToastCardPresentation {
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) id: Identifier,
}

impl From<&InfoToastCardModel> for InfoToastCardPresentation {
    fn from(model: &InfoToastCardModel) -> Self {
        let title = model.record.title().to_string();
        let description = model.record.maybe_description().map(str::to_string);
        let id = model.record.identifier();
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
