use super::super::stat_figure::StatFigure;
use super::view::GainFigureView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GainFigureModel<Figure: StatFigure> {
    pub value: Figure,
}

impl<Figure: StatFigure + Clone> From<&GainFigureView<Figure>> for GainFigureModel<Figure> {
    fn from(view: &GainFigureView<Figure>) -> Self {
        let GainFigureView { value } = view.clone();
        Self { value }
    }
}

impl<Figure: StatFigure + Clone> Layer for GainFigureModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure + Clone> Model for GainFigureModel<Figure> {
    type View = GainFigureView<Figure>;
}
