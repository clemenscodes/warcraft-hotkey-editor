use super::super::super::statistic::figure::NeutralFigure;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct GainFigureView<Figure: NeutralFigure> {
    pub value: Figure,
}

impl<Figure: NeutralFigure> Layer for GainFigureView<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: NeutralFigure> View for GainFigureView<Figure> {}
