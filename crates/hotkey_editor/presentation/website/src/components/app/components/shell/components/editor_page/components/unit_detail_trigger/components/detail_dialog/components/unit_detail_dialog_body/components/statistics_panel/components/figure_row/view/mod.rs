use super::super::super::statistic::figure::StatisticFigure;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FigureRowView<Figure: StatisticFigure> {
    pub label: &'static str,
    pub value: Figure,
}

impl<Figure: StatisticFigure> Layer for FigureRowView<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatisticFigure> View for FigureRowView<Figure> {}
