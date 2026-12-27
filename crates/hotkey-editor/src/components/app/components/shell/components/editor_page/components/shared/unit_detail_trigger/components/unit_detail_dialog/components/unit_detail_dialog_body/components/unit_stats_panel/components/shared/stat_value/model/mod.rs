use super::super::stat_figure::StatFigure;
use super::view::StatValueView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatValueModel<Figure: StatFigure> {
    pub value: Figure,
}

impl<Figure: StatFigure + Clone> From<&StatValueView<Figure>> for StatValueModel<Figure> {
    fn from(view: &StatValueView<Figure>) -> Self {
        let StatValueView { value } = view.clone();
        Self { value }
    }
}

impl<Figure: StatFigure + Clone> Layer for StatValueModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure + Clone> Model for StatValueModel<Figure> {
    type View = StatValueView<Figure>;
}
