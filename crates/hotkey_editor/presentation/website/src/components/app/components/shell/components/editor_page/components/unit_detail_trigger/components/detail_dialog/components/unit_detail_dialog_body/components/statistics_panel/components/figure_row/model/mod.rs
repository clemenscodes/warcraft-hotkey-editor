use super::super::super::statistic::figure::StatisticFigure;
use super::view::FigureRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FigureRowModel<Figure: StatisticFigure> {
    pub label: &'static str,
    pub value: Figure,
}

impl<Figure: StatisticFigure + Clone> From<&FigureRowView<Figure>> for FigureRowModel<Figure> {
    fn from(view: &FigureRowView<Figure>) -> Self {
        let FigureRowView { label, value } = view.clone();
        Self { label, value }
    }
}

impl<Figure: StatisticFigure + Clone> Layer for FigureRowModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatisticFigure + Clone> Model for FigureRowModel<Figure> {
    type View = FigureRowView<Figure>;
}
