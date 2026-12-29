use super::ConflictPanelBody;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::outline::ConflictCardModel;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx, Props};
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq, Default)]
pub struct ConflictPanelBodyView {
    pub(crate) models: Vec<ConflictCardModel>,
}

impl Layer for ConflictPanelBodyView {
    type Layer = PresentationLayer;
}

impl View for ConflictPanelBodyView {}

impl Region for ConflictPanelBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let models = self.models.clone();
        rsx! {
            ConflictPanelBody {
                models,
            }
        }
    }
}
