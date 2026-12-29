use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct EditorPageView {
    pub race: Option<String>,
    pub mode: Option<String>,
    pub unit: Option<String>,
    pub search_query: Option<String>,
}

impl Layer for EditorPageView {
    type Layer = PresentationLayer;
}

impl View for EditorPageView {}
