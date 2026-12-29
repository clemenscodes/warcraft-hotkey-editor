use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FightRowView {
    pub unresolved_view: UnresolvedView,
}

impl Layer for FightRowView {
    type Layer = PresentationLayer;
}

impl View for FightRowView {}
