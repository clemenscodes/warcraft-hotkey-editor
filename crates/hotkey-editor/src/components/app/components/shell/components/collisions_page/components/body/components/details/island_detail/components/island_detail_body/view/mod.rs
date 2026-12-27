use super::IslandDetailBody;
use super::model::IslandDetailBodyModel;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct IslandDetailBodyView {
    pub islands: Vec<IslandView>,
}

impl Layer for IslandDetailBodyView {
    type Layer = PresentationLayer;
}

impl View for IslandDetailBodyView {}

impl Render for IslandDetailBodyView {
    type Model = IslandDetailBodyModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        let islands = self.islands.clone();
        rsx! {
            IslandDetailBody {
                islands,
            }
        }
    }
}

impl ddd::Layered for IslandDetailBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for IslandDetailBodyView {}
