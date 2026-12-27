use super::super::stat_figure::StatFigure;
use super::view::StatGainView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatGainModel<Figure: StatFigure> {
    pub value: Figure,
}

impl<Figure: StatFigure + Clone> From<&StatGainView<Figure>> for StatGainModel<Figure> {
    fn from(view: &StatGainView<Figure>) -> Self {
        let StatGainView { value } = view.clone();
        Self { value }
    }
}

impl<Figure: StatFigure + Clone> Layer for StatGainModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure + Clone> Model for StatGainModel<Figure> {
    type View = StatGainView<Figure>;
}
