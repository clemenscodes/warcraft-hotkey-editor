use super::model::CollisionKindTabModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct CollisionKindTabPresentation {
    pub(super) label: String,
    pub(super) current_value: &'static str,
}

impl Layer for CollisionKindTabPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for CollisionKindTabPresentation {
    type Model = CollisionKindTabModel;
}

impl From<&CollisionKindTabModel> for CollisionKindTabPresentation {
    fn from(model: &CollisionKindTabModel) -> Self {
        let full_label = model.label.as_str();
        let kind_word = full_label.split_whitespace().next().unwrap_or(full_label);
        let label = kind_word.to_string();
        let current_value = match model.activity {
            true => "true",
            false => "false",
        };
        Self {
            label,
            current_value,
        }
    }
}
