use super::data;
use super::model::CollisionCountModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub(super) struct CollisionCountPresentation {
    pub(super) count: usize,
    pub(super) noun: &'static str,
}

impl From<&CollisionCountModel> for CollisionCountPresentation {
    fn from(props: &CollisionCountModel) -> Self {
        let count = props.count;
        let noun = match count {
            1 => data::SINGULAR,
            _ => data::PLURAL,
        };
        Self { count, noun }
    }
}

impl Layer for CollisionCountPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for CollisionCountPresentation {
    type Model = CollisionCountModel;
}
