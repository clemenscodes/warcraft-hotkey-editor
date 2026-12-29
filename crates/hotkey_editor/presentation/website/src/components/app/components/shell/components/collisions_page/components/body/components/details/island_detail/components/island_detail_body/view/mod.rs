use super::IslandDetailBody;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct IslandDetailBodyView {
    pub islands: Vec<IslandView>,
}

impl Layer for IslandDetailBodyView {
    type Layer = PresentationLayer;
}

impl View for IslandDetailBodyView {}

impl Region for IslandDetailBodyView {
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
