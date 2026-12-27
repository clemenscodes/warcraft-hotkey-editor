use super::super::stat_figure::StatFigure;
use super::view::StatRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatRowModel<Figure: StatFigure> {
    pub label: &'static str,
    pub value: Figure,
}

impl<Figure: StatFigure + Clone> From<&StatRowView<Figure>> for StatRowModel<Figure> {
    fn from(view: &StatRowView<Figure>) -> Self {
        let StatRowView { label, value } = view.clone();
        Self { label, value }
    }
}

impl<Figure: StatFigure + Clone> Layer for StatRowModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure + Clone> Model for StatRowModel<Figure> {
    type View = StatRowView<Figure>;
}
