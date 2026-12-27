use super::super::stat_figure::StatFigure;
use super::view::FigureRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FigureRowModel<Figure: StatFigure> {
    pub label: &'static str,
    pub value: Figure,
}

impl<Figure: StatFigure + Clone> From<&FigureRowView<Figure>> for FigureRowModel<Figure> {
    fn from(view: &FigureRowView<Figure>) -> Self {
        let FigureRowView { label, value } = view.clone();
        Self { label, value }
    }
}

impl<Figure: StatFigure + Clone> Layer for FigureRowModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure + Clone> Model for FigureRowModel<Figure> {
    type View = FigureRowView<Figure>;
}
