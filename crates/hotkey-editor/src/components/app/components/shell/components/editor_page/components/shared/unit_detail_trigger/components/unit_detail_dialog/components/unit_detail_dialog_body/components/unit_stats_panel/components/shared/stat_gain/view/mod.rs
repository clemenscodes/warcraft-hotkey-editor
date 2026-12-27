use super::super::stat_figure::StatFigure;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct StatGainView<Figure: StatFigure> {
    pub value: Figure,
}

impl<Figure: StatFigure> Layer for StatGainView<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure> View for StatGainView<Figure> {}
