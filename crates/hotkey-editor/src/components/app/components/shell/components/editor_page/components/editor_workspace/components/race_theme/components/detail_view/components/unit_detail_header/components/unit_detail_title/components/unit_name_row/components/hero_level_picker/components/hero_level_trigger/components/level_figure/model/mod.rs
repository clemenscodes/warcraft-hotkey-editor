use super::view::LevelFigureView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct LevelFigureModel {
    #[props(into)]
    pub text: String,
}

impl From<&LevelFigureView> for LevelFigureModel {
    fn from(view: &LevelFigureView) -> Self {
        let LevelFigureView { text } = view.clone();
        Self { text }
    }
}

impl Layer for LevelFigureModel {
    type Layer = PresentationLayer;
}

impl Model for LevelFigureModel {
    type View = LevelFigureView;
}
