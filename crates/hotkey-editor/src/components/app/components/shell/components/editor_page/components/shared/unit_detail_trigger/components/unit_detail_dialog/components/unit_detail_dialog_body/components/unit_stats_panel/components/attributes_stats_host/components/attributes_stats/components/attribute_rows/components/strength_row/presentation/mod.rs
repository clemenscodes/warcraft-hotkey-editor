use super::model::StrengthRowModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;
use warcraft_api::PrimaryAttribute;
use warcraft_api::{AttributeStatistic, Gain};

pub(super) struct StrengthRowPresentation {
    pub(super) statistic: AttributeStatistic,
    pub(super) growth: Gain,
    pub(super) label: String,
}

pub(super) fn use_strength_row(props: &StrengthRowModel) -> StrengthRowPresentation {
    let statistic = props.statistic;
    let growth = statistic.growth();
    let attribute = PrimaryAttribute::Strength;
    let label = attribute.to_string();
    StrengthRowPresentation {
        statistic,
        growth,
        label,
    }
}

impl Layer for StrengthRowPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for StrengthRowPresentation {
    type Model = StrengthRowModel;
}
