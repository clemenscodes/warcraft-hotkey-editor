use super::view::DialogTitleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DialogTitleModel {
    pub title: String,
}

impl From<&DialogTitleView> for DialogTitleModel {
    fn from(view: &DialogTitleView) -> Self {
        let DialogTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for DialogTitleModel {
    type Layer = PresentationLayer;
}

impl Model for DialogTitleModel {
    type View = DialogTitleView;
}
