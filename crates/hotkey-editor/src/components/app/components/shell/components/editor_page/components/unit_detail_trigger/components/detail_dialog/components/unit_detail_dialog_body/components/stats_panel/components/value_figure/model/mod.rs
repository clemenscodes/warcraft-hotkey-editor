use super::super::stat_figure::StatFigure;
use super::view::ValueFigureView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ValueFigureModel<Figure: StatFigure> {
    pub value: Figure,
}

impl<Figure: StatFigure + Clone> From<&ValueFigureView<Figure>> for ValueFigureModel<Figure> {
    fn from(view: &ValueFigureView<Figure>) -> Self {
        let ValueFigureView { value } = view.clone();
        Self { value }
    }
}

impl<Figure: StatFigure + Clone> Layer for ValueFigureModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: StatFigure + Clone> Model for ValueFigureModel<Figure> {
    type View = ValueFigureView<Figure>;
}
