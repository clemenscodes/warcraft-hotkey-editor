use super::super::stat_figure::StatFigure;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct StatValueView<Figure: StatFigure> {
    pub value: Figure,
}

impl<Figure: StatFigure> Layer for StatValueView<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure> View for StatValueView<Figure> {}
