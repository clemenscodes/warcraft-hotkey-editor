use super::view::TemplatePagerTrackView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::components::templates_dialog_body::components::template_card::TemplateCardView;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct TemplatePagerTrackModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&TemplatePagerTrackView> for TemplatePagerTrackModel {
    fn from(view: &TemplatePagerTrackView) -> Self {
        let TemplatePagerTrackView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for TemplatePagerTrackModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatePagerTrackModel {
    type View = TemplatePagerTrackView;
}
