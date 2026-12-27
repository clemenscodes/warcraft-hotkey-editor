use super::super::stat_figure::StatFigure;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ValueFigureView<Figure: StatFigure> {
    pub value: Figure,
}

impl<Figure: StatFigure> Layer for ValueFigureView<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure> View for ValueFigureView<Figure> {}
