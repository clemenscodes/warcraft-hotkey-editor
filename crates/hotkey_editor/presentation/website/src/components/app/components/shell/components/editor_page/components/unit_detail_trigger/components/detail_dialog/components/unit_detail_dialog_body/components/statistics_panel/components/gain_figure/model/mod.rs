use super::super::super::statistic::figure::NeutralFigure;
use super::view::GainFigureView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct GainFigureModel<Figure: NeutralFigure> {
    pub value: Figure,
}

impl<Figure: NeutralFigure + Clone> From<&GainFigureView<Figure>> for GainFigureModel<Figure> {
    fn from(view: &GainFigureView<Figure>) -> Self {
        let GainFigureView { value } = view.clone();
        Self { value }
    }
}

impl<Figure: NeutralFigure + Clone> Layer for GainFigureModel<Figure> {
    type Layer = PresentationLayer;
}

impl<Figure: NeutralFigure + Clone> Model for GainFigureModel<Figure> {
    type View = GainFigureView<Figure>;
}
