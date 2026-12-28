use super::super::super::statistic::figure::StatisticFigure;
use super::view::ValueFigureView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct ValueFigureModel<Figure: StatisticFigure> {
    pub value: Figure,
}

impl<Figure: StatisticFigure + Clone> From<&ValueFigureView<Figure>> for ValueFigureModel<Figure> {
    fn from(view: &ValueFigureView<Figure>) -> Self {
        let ValueFigureView { value } = view.clone();
        Self { value }
    }
}

impl<Figure: StatisticFigure + Clone> Layer for ValueFigureModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatisticFigure + Clone> Model for ValueFigureModel<Figure> {
    type View = ValueFigureView<Figure>;
}
